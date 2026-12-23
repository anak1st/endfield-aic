/**
 * 真实浏览器蓝图逐件搭建驱动：
 *
 * 从空白存档出发，完全通过真实鼠标移动/点击、长按拖拽、设备栏选型、侧边栏配置、
 * 快捷键旋转/铺带以及仓库与设备缓存弹窗，将内置蓝图一步步搭成可运行的完整地区工厂。
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, type Page } from '@playwright/test';
import {
  BUILDING_MAP,
  BUILDINGS,
  ITEM_MAP,
  REGION_MAP,
} from '@/domain/catalog/data';
import {
  type ResolvedBaseLayout,
  type ResolvedPathCell,
  directionDelta,
  expandPathCells,
  resolveBaseLayout,
  rotateFootprint,
} from '@/domain/layout/geometry';
import {
  type PathBendMode,
  planOrthogonalPath,
} from '@/domain/layout/pathPlanner';
import type { Direction, PortKind, RegionDef } from '@/domain/model/catalog';
import type { BaseFactory, BuildingPlacement, PathSegment } from '@/domain/model/factory';

type BaseDef = RegionDef['bases'][number];
import { getDockBuildingGroups } from '@/domain/view/buildCatalog';
import { outputSlotLabel } from '@/domain/view/deviceConfig';
import type { ViewportProbe } from '@/engine/TopDownViewport';
import { waitViewportReady } from './helpers';

const CURRENT_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(CURRENT_DIR, '../..');

/** 蓝图文件 JSON 结构（仅涵盖逐件搭建所需字段）。 */
export interface BuiltinBlueprintFile {
  info: {
    name: string;
  };
  placement: {
    buildings: Array<BuildingPlacement & { id?: string }>;
    belts?: PathSegment[];
    pipes?: PathSegment[];
    conduits?: Array<{ from: [number, number]; to: [number, number] }>;
  };
  requirements?: {
    initial_stock?: Record<string, number>;
    stash?: Array<{ building: string; items: Record<string, number> }>;
    core?: {
      kind: string;
      pos: [number, number];
      rot?: number;
      outputs?: Record<string, string>;
    };
    intended?: {
      region: string;
      zone: string;
    };
  };
}

/** 单笔两步铺带点击指令。 */
export interface PlannedPathStroke {
  start: [number, number];
  end: [number, number];
  bend: PathBendMode;
  needsBendSwitch: boolean;
}

/** 实时搭建节奏与视角选项。 */
export interface BuildDriverOptions {
  /** 每步可见动作之间的节奏停顿（毫秒）；0 表示高速回归，200 表示适合人眼实时观看。 */
  stepDelayMs: number;
  /** 侧边栏保留宽度（像素），用于全图适配时把基地完整让出在侧边栏左侧。 */
  sidebarReservePx?: number;
}

type ViewportHostElement = HTMLDivElement & {
  aicViewportProbe?: ViewportProbe;
};

/** 从 `data/blueprints/builtin/` 读取指定内置蓝图文件。 */
export function loadBuiltinBlueprint(filename: string): BuiltinBlueprintFile {
  const fullPath = path.join(REPO_ROOT, 'data', 'blueprints', 'builtin', filename);
  return JSON.parse(fs.readFileSync(fullPath, 'utf8')) as BuiltinBlueprintFile;
}

/** 节奏停顿：0ms 时直接跳过，避免拖慢常规无头测试。 */
async function pauseStep(page: Page, ms: number): Promise<void> {
  if (ms > 0) {
    await page.waitForTimeout(ms);
  }
}

/** 将基地网格中心换算为浏览器视口坐标。 */
async function gridToClient(
  page: Page,
  gx: number,
  gy: number,
): Promise<{ x: number; y: number }> {
  const pt = await page.evaluate(
    ([x, y]) => {
      const host = document.querySelector<ViewportHostElement>(
        '[data-viewport="topdown"]',
      );
      return host?.aicViewportProbe?.gridToClient(x, y) ?? null;
    },
    [gx, gy] as const,
  );
  expect(pt, `网格 (${gx}, ${gy}) 应能换算到有效画布视口坐标`).not.toBeNull();
  return pt!;
}

/** 读取当前画布探针内的建筑数量。 */
async function getCanvasBuildingCount(page: Page): Promise<number> {
  return page.evaluate(() => {
    const host = document.querySelector<ViewportHostElement>(
      '[data-viewport="topdown"]',
    );
    return host?.aicViewportProbe?.listBuildings().length ?? 0;
  });
}

/** 等待画布内建筑数量达到预期值（确保后端 WS ack 并完成前端增量同步）。 */
async function waitBuildingCount(
  page: Page,
  expectedCount: number,
): Promise<void> {
  await page.waitForFunction(
    (expected) => {
      const host = document.querySelector<ViewportHostElement>(
        '[data-viewport="topdown"]',
      );
      return (host?.aicViewportProbe?.listBuildings().length ?? -1) === expected;
    },
    expectedCount,
    { timeout: 10_000 },
  );
}

/**
 * 将当前基地整张地图缩放到合适大小并平移到安全可视区：
 * 实时读取当前浏览器视口与侧栏宽度，左侧避开竖排按钮、底部避开快捷条、右侧完整让出侧边栏，
 * 确保全程全图可见且任意格可点。
 */
export async function frameWholeBaseForBuild(
  page: Page,
  baseDef: BaseDef,
  options: BuildDriverOptions,
): Promise<void> {
  await waitViewportReady(page);
  const { width: viewportWidth, height: viewportHeight, inspectorWidth } =
    await page.evaluate(() => {
      const raw = getComputedStyle(document.documentElement)
        .getPropertyValue('--layout-inspector')
        .trim();
      const parsed = Number.parseFloat(raw);
      return {
        width: window.innerWidth,
        height: window.innerHeight,
        inspectorWidth: Number.isFinite(parsed) && parsed > 0 ? parsed : 320,
      };
    });
  const sidebarReserve = options.sidebarReservePx ?? inspectorWidth + 24;

  const safeLeft = 88;
  const safeRight = viewportWidth - sidebarReserve;
  const safeTop = 84;
  const safeBottom = viewportHeight - 58;
  const safeWidth = safeRight - safeLeft;
  const safeHeight = safeBottom - safeTop;
  const targetCenterX = safeLeft + safeWidth / 2;
  const targetCenterY = safeTop + safeHeight / 2;

  const measureBounds = async () => {
    const tl = await gridToClient(page, 0, 0);
    const br = await gridToClient(page, baseDef.width - 1, baseDef.height - 1);
    const minX = Math.min(tl.x, br.x);
    const maxX = Math.max(tl.x, br.x);
    const minY = Math.min(tl.y, br.y);
    const maxY = Math.max(tl.y, br.y);
    return {
      minX,
      maxX,
      minY,
      maxY,
      width: maxX - minX,
      height: maxY - minY,
      centerX: (minX + maxX) / 2,
      centerY: (minY + maxY) / 2,
    };
  };

  // 1. 先按需轻滚滚轮缩小，确保整张地图宽高都小于安全可视区
  for (let i = 0; i < 12; i++) {
    const b = await measureBounds();
    if (b.width <= safeWidth - 24 && b.height <= safeHeight - 24) break;
    await page.mouse.move(viewportWidth / 2, viewportHeight / 2);
    await page.mouse.wheel(0, 140);
    await page.waitForTimeout(40);
  }

  // 2. 在普通浏览态下轻拖画布，把地图中心对齐到安全可视区中心（右侧留足侧边栏空间）
  for (let attempt = 0; attempt < 3; attempt++) {
    const b = await measureBounds();
    const dx = targetCenterX - b.centerX;
    const dy = targetCenterY - b.centerY;
    if (Math.abs(dx) <= 12 && Math.abs(dy) <= 12) break;
    const startX = Math.max(safeLeft + 40, Math.min(safeRight - 40, b.centerX));
    const startY = Math.max(safeTop + 40, Math.min(safeBottom - 40, b.centerY));
    await page.mouse.move(startX, startY);
    await page.mouse.down();
    await page.mouse.move(startX + dx, startY + dy, { steps: 6 });
    await page.mouse.up();
    await page.waitForTimeout(50);
  }

  // 断言四个角均已落在安全可点击区域内
  const finalBounds = await measureBounds();
  expect(finalBounds.minX, '地图左缘不应被左侧按钮遮挡').toBeGreaterThanOrEqual(
    safeLeft - 12,
  );
  expect(finalBounds.maxX, '地图右缘不应被右侧侧栏遮挡').toBeLessThanOrEqual(
    safeRight + 12,
  );
  expect(finalBounds.minY, '地图上缘不应被顶栏遮挡').toBeGreaterThanOrEqual(
    safeTop - 12,
  );
  expect(finalBounds.maxY, '地图下缘不应被底栏遮挡').toBeLessThanOrEqual(
    safeBottom + 12,
  );

  await pauseStep(page, options.stepDelayMs);
}

/** 按指定建筑类型在基地中的视觉建造优先级排序：存取 → 电力 → 生产 → 仓储 → 物流功能件。 */
function buildingPlacementStage(kind: string): number {
  const def = BUILDING_MAP.get(kind);
  if (!def) return 99;
  if (typeof def.role === 'object' && 'warehouse' in def.role) {
    const w = def.role.warehouse;
    if (w === 'bus_source') return 0;
    if (w === 'bus_segment') return 1;
    if (w === 'loader' || w === 'unloader') return 2;
    return 5;
  }
  if (def.category === 'power') return 3;
  if (
    def.category === 'basic_production' ||
    def.category === 'advanced_manufacturing'
  ) {
    return 4;
  }
  if (def.category === 'functional') return 5;
  if (def.category === 'logistics') return 6;
  return 7;
}

/** 选中底部设备栏中的某个建筑并收起面板（保留该建筑的连续放置态）。 */
async function selectBuildingFromDock(
  page: Page,
  regionId: string,
  baseDef: BaseDef,
  buildingId: string,
  stepDelayMs: number,
): Promise<void> {
  const regionDef = REGION_MAP.get(regionId);
  const groups = getDockBuildingGroups(regionDef, baseDef, BUILDINGS);
  const group = groups.find((g) =>
    g.buildings.some((b) => b.id === buildingId),
  );
  const def = BUILDING_MAP.get(buildingId);
  expect(group, `设备栏中应包含建筑 ${buildingId}`).toBeDefined();
  expect(def, `静态目录中应包含建筑 ${buildingId}`).toBeDefined();

  // 若面板未展开，点击底部快捷条展开按钮
  const panel = page.getByRole('region', { name: '设备建造面板' });
  if (!(await panel.isVisible().catch(() => false))) {
    const openBtn = page.getByRole('button', { name: /设备栏|展开设备栏/ }).last();
    await openBtn.click();
    await expect(panel).toBeVisible();
  }

  // 切换到该建筑所属官方分类标签页
  const tab = panel.getByRole('tab', { name: group!.label, exact: true });
  if ((await tab.getAttribute('aria-selected')) !== 'true') {
    await tab.click();
  }

  // 点选建筑卡片（若原本恰好已选中则不重复切换取消）
  const card = panel.locator(
    `button[title="${def!.name} · ${def!.width}×${def!.height}"]`,
  );
  await expect(card).toBeVisible();
  if ((await card.getAttribute('aria-pressed')) !== 'true') {
    await card.click();
  }
  await pauseStep(page, Math.min(stepDelayMs, 120));

  // 收起设备建造面板，保持画布完整视野与当前建筑连续放置态
  await panel.getByRole('button', { name: '收起设备栏' }).click();
  await expect(panel).toBeHidden();
}

/** 长按协议核心将其移至蓝图目标位置，并按需在右侧侧栏配置其出货口。 */
async function moveAndConfigureProtocolCore(
  page: Page,
  coreSpec: NonNullable<NonNullable<BuiltinBlueprintFile['requirements']>['core']>,
  stepDelayMs: number,
): Promise<void> {
  const currentCore = await page.evaluate((coreKind) => {
    const host = document.querySelector<ViewportHostElement>(
      '[data-viewport="topdown"]',
    );
    const list = host?.aicViewportProbe?.listBuildings() ?? [];
    return (
      list.find((b) => b.id === coreKind) ??
      list.find((b) => b.id.startsWith('protocol_core')) ??
      null
    );
  }, coreSpec.kind);
  expect(currentCore, '空白基地应包含初始协议核心').not.toBeNull();

  const targetPos = coreSpec.pos;
  const targetRot = coreSpec.rot ?? 0;
  const coreDef = BUILDING_MAP.get(currentCore!.id)!;
  const [fw, fh] = rotateFootprint(coreDef.width, coreDef.height, targetRot);

  if (currentCore!.x !== targetPos[0] || currentCore!.y !== targetPos[1]) {
    const startCellX = currentCore!.x + Math.floor(currentCore!.w / 2);
    const startCellY = currentCore!.y + Math.floor(currentCore!.h / 2);
    const startPt = await gridToClient(page, startCellX, startCellY);

    // 长按 450ms 进入协议核心移动/旋转编辑态
    await page.mouse.move(startPt.x, startPt.y);
    await page.mouse.down();
    await page.waitForTimeout(450);
    await page.mouse.up();
    await expect(page.getByText('左键落位 · Esc 取消')).toBeVisible();

    const rotSteps = ((targetRot % 360) + 360) % 360 / 90;
    for (let i = 0; i < rotSteps; i++) {
      await page.keyboard.press('r');
      await pauseStep(page, Math.min(stepDelayMs, 100));
    }

    const destCellX = targetPos[0] + Math.floor(fw / 2);
    const destCellY = targetPos[1] + Math.floor(fh / 2);
    const destPt = await gridToClient(page, destCellX, destCellY);
    await page.mouse.move(destPt.x, destPt.y, { steps: stepDelayMs > 0 ? 10 : 2 });
    await pauseStep(page, stepDelayMs);
    await page.mouse.click(destPt.x, destPt.y);

    // 等待协议核心坐标已实际落位到目标位置
    await page.waitForFunction(
      ([tx, ty]) => {
        const host = document.querySelector<ViewportHostElement>(
          '[data-viewport="topdown"]',
        );
        const list = host?.aicViewportProbe?.listBuildings() ?? [];
        return list.some(
          (b) => b.id.startsWith('protocol_core') && b.x === tx && b.y === ty,
        );
      },
      targetPos,
      { timeout: 10_000 },
    );
    await pauseStep(page, stepDelayMs);
  }

  // 若蓝图要求配置协议核心出货口（如枢纽区 e1 = 紫晶零件），直接在右侧侧栏设置
  if (coreSpec.outputs && Object.keys(coreSpec.outputs).length > 0) {
    const closeBtn = page.getByRole('button', { name: '关闭侧栏' });
    if (!(await closeBtn.isVisible().catch(() => false))) {
      const pt = await gridToClient(
        page,
        targetPos[0] + Math.floor(fw / 2),
        targetPos[1] + Math.floor(fh / 2),
      );
      await page.mouse.click(pt.x, pt.y);
      await expect(closeBtn).toBeVisible();
    }
    for (const [slot, itemId] of Object.entries(coreSpec.outputs)) {
      const label = outputSlotLabel(slot);
      const itemName = ITEM_MAP.get(itemId)?.name ?? itemId;
      await selectSidebarCombobox(page, label, itemName, stepDelayMs);
    }
  }
}

/** 在右侧设备侧栏内操作指定的 Radix Select 下拉项。 */
async function selectSidebarCombobox(
  page: Page,
  ariaLabel: string,
  optionLabel: string,
  stepDelayMs: number,
): Promise<void> {
  const trigger = page.getByRole('combobox', { name: ariaLabel, exact: true });
  await expect(trigger).toBeVisible();
  await trigger.click();
  const option = page.getByRole('option', { name: optionLabel, exact: true });
  await expect(option).toBeVisible();
  await option.click();
  await expect(trigger).toContainText(optionLabel);
  await pauseStep(page, stepDelayMs);
}

/** 比较两个展开后的路径格序列是否坐标与进出方向完全一致。 */
function cellsMatchExactly(
  actual: readonly ResolvedPathCell[],
  expected: readonly ResolvedPathCell[],
): boolean {
  if (actual.length !== expected.length) return false;
  for (let i = 0; i < actual.length; i++) {
    const a = actual[i];
    const e = expected[i];
    if (
      a.x !== e.x ||
      a.y !== e.y ||
      a.dirIn !== e.dirIn ||
      a.dirOut !== e.dirOut
    ) {
      return false;
    }
  }
  return true;
}

/** 比较中间路径段：除尾格出口方向（将在下一笔续接时转向）外，其余格须与蓝图完全一致。 */
function cellsMatchPrefix(
  actual: readonly ResolvedPathCell[],
  expected: readonly ResolvedPathCell[],
): boolean {
  if (actual.length !== expected.length || actual.length === 0) return false;
  for (let i = 0; i < actual.length - 1; i++) {
    const a = actual[i];
    const e = expected[i];
    if (
      a.x !== e.x ||
      a.y !== e.y ||
      a.dirIn !== e.dirIn ||
      a.dirOut !== e.dirOut
    ) {
      return false;
    }
  }
  const lastA = actual[actual.length - 1];
  const lastE = expected[expected.length - 1];
  return (
    lastA.x === lastE.x &&
    lastA.y === lastE.y &&
    lastA.dirIn === lastE.dirIn
  );
}

function stepCell(
  cell: readonly [number, number],
  dir: Direction,
): [number, number] {
  const [dx, dy] = directionDelta(dir);
  return [cell[0] + dx, cell[1] + dy];
}

/**
 * 利用前端真实的 `planOrthogonalPath`，将蓝图中的任意路径段（含多弯折、U 型弯与多口桥接器接驳）
 * 分解为 1~N 笔合法的真实两步点击，并同步推进内存镜像工厂布局。
 */
export function decomposeSegmentToStrokes(
  mirrorFactory: BaseFactory,
  baseDef: BaseDef,
  channel: PortKind,
  seg: PathSegment,
  initialBend: PathBendMode,
): { strokes: PlannedPathStroke[]; finalBend: PathBendMode } {
  const expanded = expandPathCells(seg);
  if (!expanded.ok || expanded.cells.length === 0) {
    throw new Error(`蓝图路径段非法：${JSON.stringify(seg)}`);
  }
  const targetCells = expanded.cells;
  const first = targetCells[0];
  const last = targetCells[targetCells.length - 1];
  const upstreamCell = stepCell([first.x, first.y], first.dirIn);
  const downstreamCell = stepCell([last.x, last.y], last.dirOut);

  const strokes: PlannedPathStroke[] = [];
  let currentBend = initialBend;
  let idx = 0;

  while (idx < targetCells.length) {
    const layout: ResolvedBaseLayout = resolveBaseLayout(
      baseDef,
      mirrorFactory,
      BUILDING_MAP,
    );
    const startClick: [number, number] =
      idx === 0
        ? upstreamCell
        : [targetCells[idx - 1].x, targetCells[idx - 1].y];
    const expectedPrevOut: Direction | null =
      idx > 0 ? targetCells[idx - 1].dirOut : null;

    let matched: {
      endClick: [number, number];
      bend: PathBendMode;
      planned: ReturnType<typeof planOrthogonalPath>;
      nextIdx: number;
    } | null = null;

    const bendOrder: PathBendMode[] =
      currentBend === 'horizontal_first'
        ? ['horizontal_first', 'vertical_first']
        : ['vertical_first', 'horizontal_first'];

    // 从最远终点往回尝试：优先一步直达下游输入口，其次铺到当前段尾格再由下一笔原地弯折接驳
    for (let endIdx = targetCells.length - 1; endIdx >= idx && !matched; endIdx--) {
      const isFinalPiece = endIdx === targetCells.length - 1;
      const candidateEnds: Array<{ cell: [number, number]; exact: boolean }> =
        isFinalPiece
          ? [
              { cell: downstreamCell, exact: true },
              {
                cell: [targetCells[endIdx].x, targetCells[endIdx].y],
                exact: true,
              },
              {
                cell: [targetCells[endIdx].x, targetCells[endIdx].y],
                exact: false,
              },
            ]
          : [
              {
                cell: [targetCells[endIdx].x, targetCells[endIdx].y],
                exact: false,
              },
            ];

      const slice = targetCells.slice(idx, endIdx + 1);

      for (const candidate of candidateEnds) {
        for (const bend of bendOrder) {
          const planned = planOrthogonalPath({
            layout,
            channel,
            start: startClick,
            end: candidate.cell,
            bend,
          });
          if (!planned.ok || planned.bridgeCells.length > 0) continue;
          if (
            expectedPrevOut &&
            planned.startSnap?.previewCell?.dirOut !== expectedPrevOut
          ) {
            continue;
          }
          const okCells = candidate.exact
            ? cellsMatchExactly(planned.cells, slice)
            : cellsMatchPrefix(planned.cells, slice);
          if (okCells) {
            // 若该笔保留了待续接的开放尾格（非精确收口），校验该尾格不会误插进其他建筑/路径输入口导致锁定
            if (!candidate.exact) {
              const tail = planned.cells[planned.cells.length - 1];
              const tmpFactory: BaseFactory = {
                ...mirrorFactory,
                belts: [...(mirrorFactory.belts ?? [])],
                pipes: [...(mirrorFactory.pipes ?? [])],
              };
              const tmpList =
                channel === 'pipe' ? tmpFactory.pipes! : tmpFactory.belts!;
              if (idx > 0 && expectedPrevOut && tmpList.length > 0) {
                tmpList[tmpList.length - 1] = {
                  ...tmpList[tmpList.length - 1],
                  out: expectedPrevOut,
                };
              }
              tmpList.push({
                in: planned.dirIn,
                out: planned.dirOut,
                pts: planned.pts,
              });
              const tmpLayout = resolveBaseLayout(baseDef, tmpFactory, BUILDING_MAP);
              const nextEnd: [number, number] = isFinalPiece
                ? downstreamCell
                : [targetCells[endIdx + 1].x, targetCells[endIdx + 1].y];
              const probeNext = planOrthogonalPath({
                layout: tmpLayout,
                channel,
                start: [tail.x, tail.y],
                end: nextEnd,
                bend,
              });
              if (
                !probeNext.ok ||
                probeNext.startSnap?.kind !== 'path_endpoint'
              ) {
                continue;
              }
            }
            matched = {
              endClick: candidate.cell,
              bend,
              planned,
              nextIdx: endIdx + 1,
            };
            break;
          }
        }
        if (matched) break;
      }
    }

    if (!matched) {
      throw new Error(
        `无法把蓝图路径分解为合法两步点击：idx=${idx}/${targetCells.length} seg=${JSON.stringify(seg)}`,
      );
    }

    const needsBendSwitch =
      matched.planned.cells.length > 1 && matched.bend !== currentBend;
    if (needsBendSwitch) {
      currentBend = matched.bend;
    }

    strokes.push({
      start: startClick,
      end: matched.endClick,
      bend: matched.bend,
      needsBendSwitch,
    });

    // 同步更新镜像工厂：若续接了上一段的开放尾格，更新其出口方向，再追加新铺路径段
    const list =
      channel === 'pipe'
        ? (mirrorFactory.pipes ??= [])
        : (mirrorFactory.belts ??= []);
    if (idx > 0 && expectedPrevOut) {
      const prevSeg = list[list.length - 1];
      if (prevSeg) {
        prevSeg.out = expectedPrevOut;
      }
    }
    list.push({
      in: matched.planned.dirIn,
      out: matched.planned.dirOut,
      pts: matched.planned.pts,
    });
    idx = matched.nextIdx;

    // 若已铺到最后一格但出口方向尚未指向下游端口，补一笔开放尾格 → 下游端口的原地弯折收口
    if (
      idx === targetCells.length &&
      matched.planned.dirOut !== last.dirOut
    ) {
      const bendLayout = resolveBaseLayout(baseDef, mirrorFactory, BUILDING_MAP);
      const tailTurn = planOrthogonalPath({
        layout: bendLayout,
        channel,
        start: [last.x, last.y],
        end: downstreamCell,
        bend: currentBend,
      });
      if (!tailTurn.ok || tailTurn.dirOut !== last.dirOut) {
        throw new Error(
          `尾格原地弯折接驳下游端口失败：seg=${JSON.stringify(seg)}`,
        );
      }
      strokes.push({
        start: [last.x, last.y],
        end: downstreamCell,
        bend: currentBend,
        needsBendSwitch: false,
      });
      list[list.length - 1].out = last.dirOut;
    }
  }

  return { strokes, finalBend: currentBend };
}

/** 通过左侧「仓库」大弹窗为当前地区写入所需启动库存。 */
export async function seedWarehouseViaDialog(
  page: Page,
  stocks: Record<string, number>,
  stepDelayMs: number,
): Promise<void> {
  const entries = Object.entries(stocks).filter(([, qty]) => qty > 0);
  if (entries.length === 0) return;

  await page.getByRole('button', { name: '仓库', exact: true }).click();
  const dialog = page.getByRole('dialog', { name: /仓库/ });
  await expect(dialog).toBeVisible();
  await pauseStep(page, stepDelayMs);

  const searchInput = dialog.getByPlaceholder('搜索物品…');

  for (const [itemId, qty] of entries) {
    const itemName = ITEM_MAP.get(itemId)?.name ?? itemId;
    await searchInput.fill(itemName);
    await expect(dialog.getByText(itemName, { exact: true }).first()).toBeVisible();

    const countBtn = dialog.getByTitle('点击输入精确数量').first();
    await countBtn.click();
    const numInput = dialog.locator('input[type="number"]').first();
    await expect(numInput).toBeVisible();
    await numInput.fill(String(qty));
    await numInput.press('Enter');
    await expect(numInput).toBeHidden();
    await pauseStep(page, stepDelayMs);
  }

  await searchInput.fill('');
  await dialog.getByRole('button', { name: '关闭仓库' }).click();
  await expect(dialog).toBeHidden();
  await pauseStep(page, stepDelayMs);
}

/**
 * 完整执行单座基地的真实浏览器逐件搭建：
 * 1. 全图缩放与居中让出右侧侧栏；
 * 2. 长按移动协议核心并配置核心出货口；
 * 3. 打开底部设备栏按类别分批放置全部建筑；
 * 4. 在右侧侧栏逐台配置取货口与准入口过滤物品（侧栏全程自然展开）；
 * 5. 按 `1` 逐段两步点击铺设全部传送带；
 * 6. 在右侧侧栏点击空缓存槽为种植机与热能池手动塞入启动料。
 */
export async function buildBaseBlueprintInBrowser(
  page: Page,
  regionId: string,
  baseDef: BaseDef,
  blueprint: BuiltinBlueprintFile,
  options: BuildDriverOptions,
): Promise<void> {
  const { stepDelayMs } = options;

  // 1. 缩放并居中全图，右侧为侧边栏留足视野
  await frameWholeBaseForBuild(page, baseDef, options);

  // 维护内存镜像工厂用于精确计算两步铺带序列
  const mirrorFactory: BaseFactory = {
    buildings: [],
    belts: [],
    pipes: [],
    conduits: [],
  };

  // 2. 移动并配置协议核心
  const coreSpec = blueprint.requirements?.core;
  if (coreSpec) {
    await moveAndConfigureProtocolCore(page, coreSpec, stepDelayMs);
    mirrorFactory.buildings.push({
      kind: coreSpec.kind,
      pos: coreSpec.pos,
      rot: coreSpec.rot ?? 0,
      outputs: coreSpec.outputs,
    });
  }

  // 3. 按类别阶段排序并分组，通过底部设备栏逐台摆放全部普通建筑
  const buildingsToPlace = [...blueprint.placement.buildings].sort((a, b) => {
    const stageDiff =
      buildingPlacementStage(a.kind) - buildingPlacementStage(b.kind);
    if (stageDiff !== 0) return stageDiff;
    if (a.kind !== b.kind) return a.kind.localeCompare(b.kind);
    const rotDiff = (a.rot ?? 0) - (b.rot ?? 0);
    if (rotDiff !== 0) return rotDiff;
    if (a.pos[1] !== b.pos[1]) return a.pos[1] - b.pos[1];
    return a.pos[0] - b.pos[0];
  });

  // 按建筑 kind 分组批量放置，兼顾真实连续放置体验与视野连贯性
  const grouped = new Map<string, Array<BuildingPlacement & { id?: string }>>();
  for (const b of buildingsToPlace) {
    const list = grouped.get(b.kind) ?? [];
    list.push(b);
    grouped.set(b.kind, list);
  }

  let expectedBuildingCount = await getCanvasBuildingCount(page);

  for (const [kind, items] of grouped.entries()) {
    const def = BUILDING_MAP.get(kind);
    expect(def, `建筑目录中应存在 ${kind}`).toBeDefined();
    await selectBuildingFromDock(page, regionId, baseDef, kind, stepDelayMs);

    let currentRot = 0;
    for (const placement of items) {
      const targetRot = (((placement.rot ?? 0) % 360) + 360) % 360;
      const rotSteps = (((targetRot - currentRot) % 360) + 360) % 360 / 90;
      for (let i = 0; i < rotSteps; i++) {
        await page.keyboard.press('r');
        currentRot = (currentRot + 90) % 360;
        await pauseStep(page, Math.min(stepDelayMs, 80));
      }

      const [fw, fh] = rotateFootprint(def!.width, def!.height, targetRot);
      const clickGx = placement.pos[0] + Math.floor(fw / 2);
      const clickGy = placement.pos[1] + Math.floor(fh / 2);
      const pt = await gridToClient(page, clickGx, clickGy);

      await page.mouse.move(pt.x, pt.y);
      await pauseStep(page, stepDelayMs);
      await page.mouse.click(pt.x, pt.y);

      expectedBuildingCount += 1;
      await waitBuildingCount(page, expectedBuildingCount);

      mirrorFactory.buildings.push({
        kind: placement.kind,
        pos: placement.pos,
        rot: targetRot,
        mode: placement.mode,
        item: placement.item,
        rate: placement.rate,
        limit: placement.limit,
        storage_mode: placement.storage_mode,
        auto_clear: placement.auto_clear,
        outputs: placement.outputs,
        source: placement.source,
        sink: placement.sink,
        formations: placement.formations,
      });
    }
  }

  // 退出建筑放置模式
  await page.keyboard.press('Escape');
  await pauseStep(page, stepDelayMs);

  // 4. 在右侧侧边栏逐台配置需要选品的设备（取货口出货物品 / 准入口过滤物品）
  const configurable = buildingsToPlace
    .filter((b) => Boolean(b.item))
    .sort((a, b) => a.pos[1] - b.pos[1] || a.pos[0] - b.pos[0]);

  for (const placement of configurable) {
    const def = BUILDING_MAP.get(placement.kind)!;
    const rot = placement.rot ?? 0;
    const [fw, fh] = rotateFootprint(def.width, def.height, rot);
    const pt = await gridToClient(
      page,
      placement.pos[0] + Math.floor(fw / 2),
      placement.pos[1] + Math.floor(fh / 2),
    );
    await page.mouse.move(pt.x, pt.y);
    await page.mouse.click(pt.x, pt.y);

    const fieldLabel =
      placement.kind === 'warehouse_unloader' ? '出货物品' : '过滤物品';
    const itemName = ITEM_MAP.get(placement.item!)?.name ?? placement.item!;
    await selectSidebarCombobox(page, fieldLabel, itemName, stepDelayMs);
  }

  // 5. 按 `1` 进入传送带两步铺设模式，按坐标顺序逐条铺出全部传送带
  const belts = [...(blueprint.placement.belts ?? [])].sort((a, b) => {
    const ay = a.pts[0]?.[1] ?? 0;
    const by = b.pts[0]?.[1] ?? 0;
    if (ay !== by) return ay - by;
    return (a.pts[0]?.[0] ?? 0) - (b.pts[0]?.[0] ?? 0);
  });

  if (belts.length > 0) {
    // 若刚才配置建筑时侧栏还开着，按 `1` 进入铺带模式会自动进入铺带态并保留干净画布
    await page.keyboard.press('1');
    const idleBanner = page.getByText('左键选起点 · Esc 退出');
    await expect(idleBanner).toBeVisible();

    let currentBend: PathBendMode = 'horizontal_first';

    for (const seg of belts) {
      const { strokes, finalBend } = decomposeSegmentToStrokes(
        mirrorFactory,
        baseDef,
        'belt',
        seg,
        currentBend,
      );

      for (const stroke of strokes) {
        const startPt = await gridToClient(page, stroke.start[0], stroke.start[1]);
        const endPt = await gridToClient(page, stroke.end[0], stroke.end[1]);

        // 第一下点击：锚定起点
        await page.mouse.move(startPt.x, startPt.y);
        await page.mouse.click(startPt.x, startPt.y);
        await expect(idleBanner).toBeHidden();

        // 移动到终点：显示正交折线幽灵预览；需要时按 R 切换弯折方向
        await page.mouse.move(endPt.x, endPt.y);
        if (stroke.needsBendSwitch) {
          await page.keyboard.press('r');
        }
        await pauseStep(page, stepDelayMs);

        // 第二下点击：确认落位，等待提示条回到「左键选起点」确认后端已完成写入
        await page.mouse.click(endPt.x, endPt.y);
        await expect(idleBanner).toBeVisible();
      }
      currentBend = finalBend;
    }

    // 退出传送带铺设模式
    await page.keyboard.press('Escape');
    await expect(idleBanner).toBeHidden();
    await pauseStep(page, stepDelayMs);
  }

  // 6. 为蓝图要求的种植机/热能池通过右侧侧栏缓存浮层手动塞入启动料
  const stashes = blueprint.requirements?.stash ?? [];
  if (stashes.length > 0) {
    const byId = new Map(
      blueprint.placement.buildings
        .filter((b) => Boolean(b.id))
        .map((b) => [b.id!, b]),
    );

    for (const entry of stashes) {
      const target = byId.get(entry.building);
      if (!target) continue;
      const def = BUILDING_MAP.get(target.kind)!;
      const [fw, fh] = rotateFootprint(def.width, def.height, target.rot ?? 0);
      const pt = await gridToClient(
        page,
        target.pos[0] + Math.floor(fw / 2),
        target.pos[1] + Math.floor(fh / 2),
      );
      await page.mouse.move(pt.x, pt.y);
      await page.mouse.click(pt.x, pt.y);
      await expect(page.getByRole('button', { name: '关闭侧栏' })).toBeVisible();

      for (const [itemId, count] of Object.entries(entry.items)) {
        const itemName = ITEM_MAP.get(itemId)?.name ?? itemId;
        const emptySlot = page
          .getByRole('button', { name: '空缓存槽，点击从共享总仓塞入物品' })
          .first();
        await expect(emptySlot).toBeVisible();
        await emptySlot.click();

        const searchInput = page.getByRole('textbox', { name: '搜索可塞入物品' });
        await expect(searchInput).toBeVisible();
        await searchInput.fill(itemName);

        // 根据蓝图所需数量选择快捷按钮（10 件用 +10，整槽 50 件用 填满）
        if (count === 10) {
          await page.getByRole('button', { name: '+10', exact: true }).click();
        } else {
          await page.getByRole('button', { name: '填满', exact: true }).click();
        }
        await expect(searchInput).toBeHidden();
        await pauseStep(page, stepDelayMs);
      }
    }
  }
}
