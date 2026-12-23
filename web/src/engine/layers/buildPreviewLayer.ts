/**
 * 画布建筑建造与移动幽灵预览图层：
 *
 * - 复用正式建筑/物流件矢量精灵渲染半透明本体，并叠加端口朝向标记与供电/气体/阵列覆盖预览；
 * - 实时绘制合法（天蓝/替换琥珀）与非法（红框与冲突格高亮）视觉反馈；
 * - 移动已有建筑时在原位置绘制淡出占位框，方便对照原位与新位置。
 */

import { Container, Graphics } from 'pixi.js';
import { BUILDING_MAP } from '@/domain/catalog/data';
import {
  type ResolvedBaseLayout,
  type ResolvedBuilding,
  type ResolvedPath,
  getLogisticsInfo,
  isConduitBuilding,
  isPipeLayerBuilding,
  rotateDirection,
  rotateFootprint,
  rotatePoint,
  rotateRect,
} from '@/domain/layout/geometry';
import {
  type PathCellCheckResult,
  type PlannedPathResult,
  checkPathCell,
  planOrthogonalPath,
} from '@/domain/layout/pathPlanner';
import {
  type PlacementCheckResult,
  centeredPlacementPos,
  checkBuildingPlacement,
} from '@/domain/layout/placementCheck';
import { CANVAS_PALETTE } from '@/domain/view/palette';
import type { BuildingGhostSpec, PathGhostSpec } from '@/engine/types';
import {
  createBuildingSprite,
  createLogisticsFittingSprite,
} from '../sprites';
import { CELL_SIZE, dirEdgeCenter, drawPathSegment } from './primitives';

export interface GhostPreviewResult {
  container: Container;
  pos: [number, number] | null;
  check: PlacementCheckResult | null;
}

/** 根据待摆放建筑原型与当前坐标/旋转角构造临时 `ResolvedBuilding` 供精灵复用。 */
function makeGhostResolvedBuilding(
  ghost: BuildingGhostSpec,
  pos: [number, number],
): ResolvedBuilding {
  const { def, rot } = ghost;
  const mode = ghost.mode ?? def.modes[0] ?? 'normal';
  const [fw, fh] = rotateFootprint(def.width, def.height, rot);
  const logistics = getLogisticsInfo(def);
  const ports = def.ports
    .filter((p) => p.mode === null || p.mode === mode)
    .map((p, portIndex) => {
      const [rx, ry] = rotatePoint(p.x, p.y, def.width, def.height, rot);
      return {
        portIndex,
        x: pos[0] + rx,
        y: pos[1] + ry,
        dir: rotateDirection(p.dir, rot),
        kind: p.kind,
        flow: p.flow,
        slot: p.slot,
      };
    });

  return {
    index: -1,
    placement: {
      kind: def.id,
      pos,
      rot,
      mode,
      formations: ghost.formations,
    },
    def,
    x: pos[0],
    y: pos[1],
    width: fw,
    height: fh,
    rot,
    mode,
    disabled: false,
    isPipeLayer: isPipeLayerBuilding(def),
    hasPipePort:
      isConduitBuilding(def) || ports.some((p) => p.kind === 'pipe'),
    unpowered: false,
    logisticsKind: logistics?.kind ?? null,
    logisticsChannel: logistics?.channel ?? null,
    ports,
  };
}

/** 绘制幽灵建筑的供电/气体/阵列覆盖范围预览（裁切到基地边界内）。 */
function drawGhostRanges(
  g: Graphics,
  layout: ResolvedBaseLayout,
  ghost: BuildingGhostSpec,
  pos: [number, number],
): void {
  const { def, rot } = ghost;
  for (const range of def.ranges) {
    const local = rotateRect(range.rect, def.width, def.height, rot);
    const rect = {
      x: pos[0] + local.x,
      y: pos[1] + local.y,
      width: local.width,
      height: local.height,
    };
    const x0 = Math.max(0, rect.x);
    const y0 = Math.max(0, rect.y);
    const x1 = Math.min(layout.width, rect.x + rect.width);
    const y1 = Math.min(layout.height, rect.y + rect.height);
    if (x1 <= x0 || y1 <= y0) continue;

    let fill: number = CANVAS_PALETTE.powerFill;
    let border: number = CANVAS_PALETTE.powerBorder;
    let fillAlpha = 0.1;

    if (range.effect === 'gas_field') {
      fill = CANVAS_PALETTE.gasFill;
      border = CANVAS_PALETTE.gasBorder;
      fillAlpha = 0.14;
    } else if (
      typeof range.effect === 'object' &&
      'formation_zone' in range.effect
    ) {
      const polarity =
        ghost.formations?.[range.effect.formation_zone.slot] ?? 'light';
      fill =
        polarity === 'dark'
          ? CANVAS_PALETTE.projectionDarkFill
          : CANVAS_PALETTE.projectionLightFill;
      border =
        polarity === 'dark'
          ? CANVAS_PALETTE.projectionDarkBorder
          : CANVAS_PALETTE.projectionLightBorder;
      fillAlpha = 0.22;
    }

    g.rect(
      x0 * CELL_SIZE,
      y0 * CELL_SIZE,
      (x1 - x0) * CELL_SIZE,
      (y1 - y0) * CELL_SIZE,
    )
      .fill({ color: fill, alpha: fillAlpha })
      .stroke({ width: 1.4, color: border, alpha: 0.7 });
  }
}

/** 绘制幽灵建筑端口朝向标记，便于旋转时确认进出料方向。 */
function drawGhostPorts(g: Graphics, ghostBuilding: ResolvedBuilding): void {
  for (const p of ghostBuilding.ports) {
    const cx = p.x * CELL_SIZE + CELL_SIZE / 2;
    const cy = p.y * CELL_SIZE + CELL_SIZE / 2;
    const [ex, ey] = dirEdgeCenter(cx, cy, p.dir, CELL_SIZE / 2 - 2);
    const color =
      p.flow === 'input'
        ? CANVAS_PALETTE.portInput
        : p.flow === 'activation_input'
          ? CANVAS_PALETTE.portActivation
          : CANVAS_PALETTE.portOutput;

    if (p.kind === 'pipe') {
      g.circle(ex, ey, 4.2)
        .fill({ color, alpha: 0.95 })
        .stroke({ width: 1.2, color: 0xffffff, alpha: 0.95 });
    } else {
      g.rect(ex - 3.6, ey - 3.6, 7.2, 7.2)
        .fill({ color, alpha: 0.95 })
        .stroke({ width: 1.1, color: 0xffffff, alpha: 0.95 });
    }
  }
}

/** 构造建筑建造或移动幽灵预览图层及其对应的实时校验结果。 */
export function buildGhostPreviewLayer(
  layout: ResolvedBaseLayout,
  ghost: BuildingGhostSpec,
  hoverCell: [number, number] | null,
): GhostPreviewResult {
  const container = new Container();

  // 1. 移动态时在原建筑位置叠加淡出占位标记
  if (ghost.movingIndex !== undefined) {
    const orig = layout.buildings[ghost.movingIndex];
    if (orig) {
      const originMark = new Graphics();
      originMark
        .roundRect(
          orig.x * CELL_SIZE + 1,
          orig.y * CELL_SIZE + 1,
          orig.width * CELL_SIZE - 2,
          orig.height * CELL_SIZE - 2,
          3,
        )
        .fill({ color: 0xffffff, alpha: 0.62 })
        .stroke({ width: 1.6, color: 0x0284c7, alpha: 0.65 });
      container.addChild(originMark);
    }
  }

  if (!hoverCell) {
    return { container, pos: null, check: null };
  }

  const pos = centeredPlacementPos(ghost.def, ghost.rot, hoverCell);
  const check = checkBuildingPlacement({
    layout,
    region: ghost.region,
    regionFactories: ghost.regionFactories,
    def: ghost.def,
    pos,
    rot: ghost.rot,
    ignoreBuildingIndex: ghost.movingIndex,
  });

  // 2. 覆盖范围预览（供电 / 气体 / 明晦阵列）
  const rangeGraphics = new Graphics();
  drawGhostRanges(rangeGraphics, layout, ghost, pos);
  container.addChild(rangeGraphics);

  // 3. 建筑本体半透明矢量精灵
  const ghostBuilding = makeGhostResolvedBuilding(ghost, pos);
  const spriteAlpha = check.ok ? 0.8 : 0.45;
  const sprite =
    ghostBuilding.logisticsKind !== null
      ? createLogisticsFittingSprite(
          ghostBuilding,
          ghostBuilding.logisticsChannel === 'pipe',
          spriteAlpha,
        )
      : createBuildingSprite(ghostBuilding, spriteAlpha);
  container.addChild(sprite);

  // 4. 端口标记、合法/非法外框与冲突格高亮
  const frameGraphics = new Graphics();
  drawGhostPorts(frameGraphics, ghostBuilding);

  const [fw, fh] = rotateFootprint(ghost.def.width, ghost.def.height, ghost.rot);
  const rx = pos[0] * CELL_SIZE;
  const ry = pos[1] * CELL_SIZE;
  const rw = fw * CELL_SIZE;
  const rh = fh * CELL_SIZE;

  const accentColor = !check.ok
    ? CANVAS_PALETTE.errorRed
    : check.replacePath
      ? 0xd97706
      : 0x0284c7;

  frameGraphics
    .roundRect(rx + 0.5, ry + 0.5, rw - 1, rh - 1, 2.5)
    .fill({ color: accentColor, alpha: check.ok ? 0.08 : 0.14 })
    .stroke({ width: 2, color: accentColor, alpha: 0.92 });

  if (!check.ok) {
    for (const [cx, cy] of check.conflictCells) {
      frameGraphics
        .rect(cx * CELL_SIZE + 1, cy * CELL_SIZE + 1, CELL_SIZE - 2, CELL_SIZE - 2)
        .fill({ color: CANVAS_PALETTE.errorRed, alpha: 0.28 })
        .stroke({ width: 1.5, color: CANVAS_PALETTE.errorRed, alpha: 0.95 });
    }
  }

  container.addChild(frameGraphics);

  return { container, pos, check };
}

export interface PathPreviewResult {
  container: Container;
  startCheck?: PathCellCheckResult;
  planned?: PlannedPathResult;
}

/** 构造传送带或高架管道两步铺设态的幽灵预览图层（端口/端点吸附 + 折线箭头 + 自动桥接器幽灵 + 冲突红框）。 */
export function buildPathPreviewLayer(
  layout: ResolvedBaseLayout,
  ghost: PathGhostSpec,
  hoverCell: [number, number] | null,
): PathPreviewResult {
  const container = new Container();
  const g = new Graphics();
  const channelColor =
    ghost.channel === 'pipe'
      ? CANVAS_PALETTE.pipeArrow
      : CANVAS_PALETTE.beltBorder;

  // 第一步：尚未锚定起点，仅在悬停格绘制起点预选框（支持设备端口与路径开放尾格高亮）
  if (!ghost.start) {
    if (!hoverCell) {
      return { container };
    }
    const startCheck = checkPathCell(layout, ghost.channel, hoverCell);
    const [hx, hy] = hoverCell;
    const color = startCheck.ok ? channelColor : CANVAS_PALETTE.errorRed;
    g.roundRect(
      hx * CELL_SIZE + 1,
      hy * CELL_SIZE + 1,
      CELL_SIZE - 2,
      CELL_SIZE - 2,
      2.5,
    )
      .fill({ color, alpha: startCheck.ok ? 0.16 : 0.28 })
      .stroke({ width: 2, color, alpha: 0.92 });

    container.addChild(g);
    return { container, startCheck };
  }

  // 第二步：已锚定起点，绘制正交路径幽灵、接口吸附环与自动桥接器
  const endCell = hoverCell ?? ghost.start;
  const planned = planOrthogonalPath({
    layout,
    channel: ghost.channel,
    start: ghost.start,
    end: endCell,
    bend: ghost.bend,
    singleCellOut: ghost.singleCellOut,
  });

  if (planned.cells.length > 0) {
    // 确定前将旧路径端点的新弯折形态与新路径拼成一条连续折线叠加预览，
    // 保留底层原路径作自然残影对照，避免遮断跨层叠放的高架管道或地面传送带。
    const previewCells = [
      ...(planned.startSnap?.previewCell ? [planned.startSnap.previewCell] : []),
      ...planned.cells,
      ...(planned.endSnap?.previewCell ? [planned.endSnap.previewCell] : []),
    ];
    const firstCell = previewCells[0];
    const lastCell = previewCells[previewCells.length - 1];
    const syntheticPath: ResolvedPath = {
      index: -1,
      channel: ghost.channel,
      segment: {
        in: firstCell.dirIn,
        out: lastCell.dirOut,
        pts: previewCells.map((c) => [c.x, c.y]),
      },
      cells: previewCells,
    };
    drawPathSegment(g, syntheticPath, ghost.channel, planned.ok ? 0.9 : 0.48);
  }

  container.addChild(g);

  // 十字交叉自动生成桥接器幽灵
  if (planned.bridgeCells.length > 0) {
    const connectorDef = BUILDING_MAP.get(
      ghost.channel === 'pipe' ? 'pipe_connector' : 'belt_connector',
    );
    if (connectorDef) {
      for (const [bx, by] of planned.bridgeCells) {
        const syntheticBridge = makeGhostResolvedBuilding(
          { def: connectorDef, rot: 0, region: undefined },
          [bx, by],
        );
        container.addChild(
          createLogisticsFittingSprite(
            syntheticBridge,
            ghost.channel === 'pipe',
            planned.ok ? 0.92 : 0.5,
          ),
        );
      }
    }
  }

  const markers = new Graphics();

  // 起点框（落在设备端口/路径尾格或起铺格上，不遮挡带面与转角箭头）
  const [sx, sy] = ghost.start;
  markers
    .roundRect(
      sx * CELL_SIZE + 1,
      sy * CELL_SIZE + 1,
      CELL_SIZE - 2,
      CELL_SIZE - 2,
      2.5,
    )
    .stroke({ width: 1.8, color: channelColor, alpha: 0.9 });

  // 终点接口/落点框
  const [ex, ey] = endCell;
  const endColor =
    planned.ok || planned.awaitingDirection
      ? channelColor
      : CANVAS_PALETTE.errorRed;
  markers
    .roundRect(
      ex * CELL_SIZE + 1,
      ey * CELL_SIZE + 1,
      CELL_SIZE - 2,
      CELL_SIZE - 2,
      2.5,
    )
    .stroke({ width: 2, color: endColor, alpha: 0.92 });

  // 自动桥接格描边标识
  for (const [bx, by] of planned.bridgeCells) {
    markers
      .roundRect(
        bx * CELL_SIZE + 0.5,
        by * CELL_SIZE + 0.5,
        CELL_SIZE - 1,
        CELL_SIZE - 1,
        2,
      )
      .stroke({ width: 1.8, color: 0x0284c7, alpha: 0.95 });
  }

  // 冲突格标红拦截
  if (!planned.ok && !planned.awaitingDirection) {
    for (const [cx, cy] of planned.conflictCells) {
      markers
        .rect(
          cx * CELL_SIZE + 1,
          cy * CELL_SIZE + 1,
          CELL_SIZE - 2,
          CELL_SIZE - 2,
        )
        .fill({ color: CANVAS_PALETTE.errorRed, alpha: 0.3 })
        .stroke({ width: 1.6, color: CANVAS_PALETTE.errorRed, alpha: 0.95 });
    }
  }

  container.addChild(markers);
  return { container, planned };
}
