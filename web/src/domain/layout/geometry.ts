/**
 * 纯 2D 基地网格几何展开模块（严格对齐 `aic-sim::factory::geometry` 规则）。
 *
 * 产出与渲染引擎无关的逻辑空间布局 `ResolvedBaseLayout`，
 * 可同时驱动 2D 俯视图（PixiJS 8）与未来 3D 场景渲染器。
 */

import type {
  BaseAreaDef,
  BuildingDef,
  BuildingMode,
  Direction,
  FormationKind,
  FormationPolarity,
  LocalRect,
  LogisticsKind,
  PortFlow,
  PortKind,
  RangeMatch,
} from '@/domain/model/catalog';
import type {
  BaseFactory,
  BuildingPlacement,
  PathSegment,
} from '@/domain/model/factory';
import { BUILDING_MAP } from '@/domain/catalog/data';

export interface WorldRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface ResolvedPort {
  portIndex: number;
  x: number;
  y: number;
  dir: Direction;
  kind: PortKind;
  flow: PortFlow;
  slot: string | null;
}

export interface ResolvedBuilding {
  index: number;
  placement: BuildingPlacement;
  def: BuildingDef;
  x: number;
  y: number;
  width: number;
  height: number;
  rot: number;
  mode: BuildingMode;
  disabled: boolean;
  isPipeLayer: boolean;
  hasPipePort: boolean;
  unpowered: boolean;
  logisticsKind: LogisticsKind | null;
  logisticsChannel: PortKind | null;
  ports: ResolvedPort[];
}

export interface ResolvedPathCell {
  x: number;
  y: number;
  dirIn: Direction;
  dirOut: Direction;
}

export interface ResolvedPath {
  index: number;
  channel: PortKind;
  segment: PathSegment;
  cells: ResolvedPathCell[];
  /** 路径拐点非法时的错误说明；合法路径省略。 */
  error?: string;
}

/** 路径展开失败的结构化诊断，与后端正交路径校验保持一致。 */
export interface PathExpandError {
  channel: PortKind;
  index: number;
  reason: string;
  /** 违规线段两端坐标；空点集时为空数组。 */
  cells: [number, number][];
}

/** 正交路径展开结果：空点集与斜线段均显式报错，不静默截断。 */
export type ExpandPathResult =
  | { ok: true; cells: ResolvedPathCell[] }
  | { ok: false; reason: string; cells: [number, number][] };

export interface ResolvedRange {
  buildingIndex: number;
  rect: WorldRect;
  matchRule: RangeMatch;
  kind: 'power' | 'gas' | 'formation';
  formationPolarity?: FormationPolarity;
}

export interface ResolvedFormationContributor {
  buildingIndex: number;
  polarity: FormationPolarity;
}

export interface ResolvedFormation {
  index: number;
  rect: WorldRect;
  contributors: ResolvedFormationContributor[];
  theoreticalKind: FormationKind;
  theoreticalLayers: number;
}

/** 按明、晦来源层数得到阵列理论类型与有效阶数。 */
function resolveFormationTheory(contributors: ResolvedFormationContributor[]): {
  kind: FormationKind;
  layers: number;
} {
  let light = 0;
  let dark = 0;
  for (const contributor of contributors) {
    if (contributor.polarity === 'light') light += 1;
    else dark += 1;
  }
  if (light > 0 && dark > 0) {
    return { kind: 'equilibrium', layers: Math.min(light, dark) };
  }
  if (dark > 0) return { kind: 'dark', layers: dark };
  return { kind: 'light', layers: light };
}

export interface ResolvedConduitPair {
  index: number;
  from: [number, number];
  to: [number, number];
}

export interface ResolvedBaseLayout {
  baseDef: BaseAreaDef;
  width: number;
  height: number;
  buildings: ResolvedBuilding[];
  belts: ResolvedPath[];
  pipes: ResolvedPath[];
  conduits: ResolvedConduitPair[];
  powerRanges: ResolvedRange[];
  environmentRanges: ResolvedRange[];
  formationRanges: ResolvedRange[];
  /** 由 5×5 阵列区派生的虚拟阵列设备，独立于 1×1 的 array_* 配方占位定义。 */
  formations: ResolvedFormation[];
  /** 地面格到阵列虚拟设备下标的反查表。 */
  formationAt: Int32Array;
  /** 存在碰撞、跨层违规、断电或非法路径端点的网格坐标键 `"x,y"`。 */
  errorCells: Set<string>;
  /** 传送带或管道展开阶段拦截到的非法路径诊断。 */
  pathErrors: PathExpandError[];
  /** 地面层格到建筑/传送带的快速反查表。 */
  groundBuildingAt: Int32Array;
  groundBeltAt: Int32Array;
  /** 高架管道层格到物流件/管道的快速反查表。 */
  pipeFittingAt: Int32Array;
  pipeSegmentAt: Int32Array;
}

const DIR_ORDER: Direction[] = ['north', 'east', 'south', 'west'];

export function cellKey(x: number, y: number): string {
  return `${x},${y}`;
}

export function rotateDirection(dir: Direction, rot: number): Direction {
  const idx = DIR_ORDER.indexOf(dir);
  const steps = (((rot / 90) % 4) + 4) % 4;
  return DIR_ORDER[(idx + steps) % 4];
}

export function oppositeDirection(dir: Direction): Direction {
  const idx = DIR_ORDER.indexOf(dir);
  return DIR_ORDER[(idx + 2) % 4];
}

export function directionDelta(dir: Direction): [number, number] {
  switch (dir) {
    case 'north':
      return [0, -1];
    case 'east':
      return [1, 0];
    case 'south':
      return [0, 1];
    case 'west':
      return [-1, 0];
  }
}

export function deltaToDirection(dx: number, dy: number): Direction {
  if (dx > 0) return 'east';
  if (dx < 0) return 'west';
  if (dy > 0) return 'south';
  return 'north';
}

export function rotateFootprint(
  w: number,
  h: number,
  rot: number,
): [number, number] {
  const r = ((rot % 360) + 360) % 360;
  return r === 90 || r === 270 ? [h, w] : [w, h];
}

export function rotatePoint(
  lx: number,
  ly: number,
  w: number,
  h: number,
  rot: number,
): [number, number] {
  switch (((rot % 360) + 360) % 360) {
    case 90:
      return [h - 1 - ly, lx];
    case 180:
      return [w - 1 - lx, h - 1 - ly];
    case 270:
      return [ly, w - 1 - lx];
    default:
      return [lx, ly];
  }
}

export function rotateRect(
  rect: LocalRect,
  bw: number,
  bh: number,
  rot: number,
): WorldRect {
  const corners: [number, number][] = [
    [rect.x, rect.y],
    [rect.x + rect.width - 1, rect.y],
    [rect.x, rect.y + rect.height - 1],
    [rect.x + rect.width - 1, rect.y + rect.height - 1],
  ];
  let minX = Number.POSITIVE_INFINITY;
  let maxX = Number.NEGATIVE_INFINITY;
  let minY = Number.POSITIVE_INFINITY;
  let maxY = Number.NEGATIVE_INFINITY;
  const r = ((rot % 360) + 360) % 360;

  for (const [x, y] of corners) {
    let rx = x;
    let ry = y;
    if (r === 90) {
      rx = bh - 1 - y;
      ry = x;
    } else if (r === 180) {
      rx = bw - 1 - x;
      ry = bh - 1 - y;
    } else if (r === 270) {
      rx = y;
      ry = bw - 1 - x;
    }
    if (rx < minX) minX = rx;
    if (rx > maxX) maxX = rx;
    if (ry < minY) minY = ry;
    if (ry > maxY) maxY = ry;
  }

  return {
    x: minX,
    y: minY,
    width: maxX - minX + 1,
    height: maxY - minY + 1,
  };
}

export function rangeMatchesFootprint(
  rect: WorldRect,
  rule: RangeMatch,
  bx: number,
  by: number,
  fw: number,
  fh: number,
): boolean {
  const rx0 = rect.x;
  const ry0 = rect.y;
  const rx1 = rect.x + rect.width - 1;
  const ry1 = rect.y + rect.height - 1;
  const bx0 = bx;
  const by0 = by;
  const bx1 = bx + fw - 1;
  const by1 = by + fh - 1;
  if (rule === 'contains') {
    return bx0 >= rx0 && by0 >= ry0 && bx1 <= rx1 && by1 <= ry1;
  }
  return bx0 <= rx1 && bx1 >= rx0 && by0 <= ry1 && by1 >= ry0;
}

/** 是否属于纯高架管道层（碰撞高度下界不低于管道高度，悬空不占地面）。 */
export function isPipeLayerBuilding(
  def: BuildingDef,
  pipeHeight: number = pipeCollisionHeight(),
): boolean {
  return pipeHeightBand(def, pipeHeight) === 'pipe';
}

/** 是否归管道图层开关控制显隐：纯高架设备、带地面支架的管道物流件与暗管端点。 */
export function isPipeControlledBuilding(
  def: BuildingDef,
  pipeHeight: number = pipeCollisionHeight(),
): boolean {
  if (isPipeLayerBuilding(def, pipeHeight)) return true;
  if (isConduitBuilding(def)) return true;
  return getLogisticsInfo(def)?.channel === 'pipe';
}

/** 两台设备同格时是否碰撞：碰撞高度范围有交集即冲突。 */
export function buildingHeightCollides(
  a: BuildingDef,
  b: BuildingDef,
): boolean {
  return (
    a.height_range.min <= b.height_range.max &&
    b.height_range.min <= a.height_range.max
  );
}

/** 管道所在碰撞高度（取静态目录中管道定义的高度范围下界）。 */
export function pipeCollisionHeight(): number {
  return BUILDING_MAP.get('pipe')?.height_range.min ?? 3;
}

/** 设备相对管道高度的绘制归属：低于管道、与管道同层、跨越管道高度。 */
export type PipeHeightBand = 'below' | 'pipe' | 'above';

/** 按碰撞高度范围判断设备应画在管道之下、与管道同层，还是管道之上。 */
export function pipeHeightBand(
  def: BuildingDef,
  pipeHeight: number,
): PipeHeightBand {
  if (def.height_range.max < pipeHeight) return 'below';
  if (def.height_range.min >= pipeHeight) return 'pipe';
  return 'above';
}

export function requiresPowerGrid(def: BuildingDef): boolean {
  return typeof def.power === 'object' && 'consumer' in def.power;
}

export function isStashBuilding(def: BuildingDef): boolean {
  return (
    typeof def.role === 'object' &&
    'warehouse' in def.role &&
    typeof def.role.warehouse === 'object' &&
    'stash' in def.role.warehouse
  );
}

export function getLogisticsInfo(
  def: BuildingDef,
): { channel: PortKind; kind: LogisticsKind } | null {
  if (typeof def.role === 'object' && 'logistics' in def.role) {
    return def.role.logistics;
  }
  return null;
}

export function isConduitBuilding(def: BuildingDef): boolean {
  return typeof def.role === 'object' && 'conduit' in def.role;
}

/**
 * 判断准入口是否贴边且由外向内：输入口朝基地外、输出口朝基地内。
 * 暗管出口是另一种外部供料入口，不要求贴边。
 */
export function admissionFacesInward(
  layout: ResolvedBaseLayout,
  building: ResolvedBuilding,
): boolean {
  const role = building.def.role;
  if (
    typeof role !== 'object' ||
    !('logistics' in role) ||
    role.logistics.kind !== 'admission'
  ) {
    return false;
  }
  const outward: Direction[] = [];
  if (building.y === 0) outward.push('north');
  if (building.x + building.width === layout.width) outward.push('east');
  if (building.y + building.height === layout.height) outward.push('south');
  if (building.x === 0) outward.push('west');
  return outward.some(
    (dir) =>
      building.ports.some(
        (port) => port.flow === 'input' && port.dir === dir,
      ) &&
      building.ports.some(
        (port) =>
          port.flow === 'output' && port.dir === oppositeDirection(dir),
      ),
  );
}

/**
 * 当前摆放是否可配置外部供料：暗管出口任意位置；准入口须已选择过滤物品，
 * 并贴边、由外向内接入。
 */
export function canConfigureExternalSupply(
  layout: ResolvedBaseLayout,
  building: ResolvedBuilding,
): boolean {
  const role = building.def.role;
  if (
    typeof role === 'object' &&
    'conduit' in role &&
    role.conduit.flow === 'outlet'
  ) {
    return true;
  }
  return (
    Boolean(building.placement.item) && admissionFacesInward(layout, building)
  );
}

/** 将正交折线拐点展开为带逐格进出方向的格序列；空点集或斜线段显式返回错误。 */
export function expandPathCells(seg: PathSegment): ExpandPathResult {
  const pts = seg.pts;
  if (pts.length === 0) {
    return {
      ok: false,
      reason: '拐点列表不能为空',
      cells: [],
    };
  }

  const coords: [number, number][] = [pts[0]];
  for (let i = 0; i < pts.length - 1; i++) {
    const [x0, y0] = pts[i];
    const [x1, y1] = pts[i + 1];
    if (x0 === x1 && y0 === y1) continue;
    if (x0 !== x1 && y0 !== y1) {
      return {
        ok: false,
        reason: `线段 (${x0},${y0})→(${x1},${y1}) 不是水平或垂直正交段`,
        cells: [
          [x0, y0],
          [x1, y1],
        ],
      };
    }
    const dx = Math.sign(x1 - x0);
    const dy = Math.sign(y1 - y0);
    let cx = x0;
    let cy = y0;
    while (cx !== x1 || cy !== y1) {
      cx += dx;
      cy += dy;
      coords.push([cx, cy]);
    }
  }

  const cells = coords.map(([x, y], idx) => {
    let dirIn: Direction = seg.in;
    if (idx > 0) {
      const [px, py] = coords[idx - 1];
      dirIn = deltaToDirection(px - x, py - y);
    }
    let dirOut: Direction = seg.out;
    if (idx < coords.length - 1) {
      const [nx, ny] = coords[idx + 1];
      dirOut = deltaToDirection(nx - x, ny - y);
    }
    return { x, y, dirIn, dirOut };
  });

  return { ok: true, cells };
}

/** 将基地实景与建筑目录展开为完整的双层空间几何结构。 */
export function resolveBaseLayout(
  baseDef: BaseAreaDef,
  factory: BaseFactory,
  buildingMap: Map<string, BuildingDef>,
): ResolvedBaseLayout {
  const { width, height } = baseDef;
  const total = width * height;
  const pipeDef = buildingMap.get('pipe');
  const beltDef = buildingMap.get('belt');

  const groundBuildingAt = new Int32Array(total).fill(-1);
  const groundBeltAt = new Int32Array(total).fill(-1);
  const pipeFittingAt = new Int32Array(total).fill(-1);
  const pipeSegmentAt = new Int32Array(total).fill(-1);
  const errorCells = new Set<string>();
  const pathErrors: PathExpandError[] = [];

  const powerRanges: ResolvedRange[] = [];
  const environmentRanges: ResolvedRange[] = [];
  const formationRanges: ResolvedRange[] = [];

  // 先为有效建筑分配连续序号，避免存档中混入未知类型时下标与网格反查表错位
  const validPlacements: {
    index: number;
    placement: BuildingPlacement;
    def: BuildingDef;
  }[] = [];
  for (const placement of factory.buildings) {
    const def = buildingMap.get(placement.kind);
    if (!def) continue;
    validPlacements.push({ index: validPlacements.length, placement, def });
  }

  // 1. 收集供电、气体环境范围与阵列区；已关闭设备不提供供电或气体环境，
  // 但明晦炉配置的阵列区始终存在，不随炉体关闭而消失。
  for (const { index, placement, def } of validPlacements) {
    const rot = placement.rot ?? 0;
    const disabled = Boolean(placement.disabled);

    for (const range of def.ranges) {
      const isFormationRange =
        typeof range.effect === 'object' && 'formation_zone' in range.effect;
      if (disabled && !isFormationRange) continue;
      const localRotated = rotateRect(range.rect, def.width, def.height, rot);
      const worldRect: WorldRect = {
        x: placement.pos[0] + localRotated.x,
        y: placement.pos[1] + localRotated.y,
        width: localRotated.width,
        height: localRotated.height,
      };
      if (range.effect === 'power_grid') {
        powerRanges.push({
          buildingIndex: index,
          rect: worldRect,
          matchRule: range.match_rule,
          kind: 'power',
        });
      } else if (range.effect === 'gas_field') {
        environmentRanges.push({
          buildingIndex: index,
          rect: worldRect,
          matchRule: range.match_rule,
          kind: 'gas',
        });
      } else if (
        typeof range.effect === 'object' &&
        'formation_zone' in range.effect
      ) {
        const slot = range.effect.formation_zone.slot;
        const polarity = placement.formations?.[slot] ?? 'light';
        formationRanges.push({
          buildingIndex: index,
          rect: worldRect,
          matchRule: range.match_rule,
          kind: 'formation',
          formationPolarity: polarity,
        });
      }
    }
  }

  // 1.1 以完全重合的 5×5 矩形合并来源，派生阵列虚拟设备。
  const formationGroups = new Map<
    string,
    { rect: WorldRect; contributors: ResolvedFormationContributor[] }
  >();
  for (const range of formationRanges) {
    const key = `${range.rect.x},${range.rect.y},${range.rect.width},${range.rect.height}`;
    const group = formationGroups.get(key) ?? {
      rect: range.rect,
      contributors: [],
    };
    group.contributors.push({
      buildingIndex: range.buildingIndex,
      polarity: range.formationPolarity ?? 'light',
    });
    formationGroups.set(key, group);
  }
  const formations: ResolvedFormation[] = Array.from(formationGroups.values())
    .sort(
      (a, b) =>
        a.rect.x - b.rect.x ||
        a.rect.y - b.rect.y ||
        a.rect.width - b.rect.width ||
        a.rect.height - b.rect.height,
    )
    .map((group, index) => {
      const theory = resolveFormationTheory(group.contributors);
      return {
        index,
        rect: group.rect,
        contributors: group.contributors,
        theoreticalKind: theory.kind,
        theoreticalLayers: theory.layers,
      };
    });
  const formationAt = new Int32Array(total).fill(-1);
  for (const formation of formations) {
    const x0 = Math.max(0, formation.rect.x);
    const y0 = Math.max(0, formation.rect.y);
    const x1 = Math.min(width, formation.rect.x + formation.rect.width);
    const y1 = Math.min(height, formation.rect.y + formation.rect.height);
    for (let y = y0; y < y1; y += 1) {
      for (let x = x0; x < x1; x += 1) {
        formationAt[y * width + x] = formation.index;
      }
    }
  }

  // 2. 展开全部建筑占位、旋转端口与供电状态
  const buildings: ResolvedBuilding[] = [];
  for (const { index, placement, def } of validPlacements) {
    const rot = placement.rot ?? 0;
    const mode = placement.mode ?? def.modes[0] ?? 'normal';
    const disabled = Boolean(placement.disabled);
    const [fw, fh] = rotateFootprint(def.width, def.height, rot);
    const [bx, by] = placement.pos;

    const powered =
      powerRanges.length === 0 ||
      powerRanges.some((r) =>
        rangeMatchesFootprint(r.rect, r.matchRule, bx, by, fw, fh),
      );
    const unpowered =
      !disabled &&
      powerRanges.length > 0 &&
      requiresPowerGrid(def) &&
      !isStashBuilding(def) &&
      !powered;

    const activePorts: ResolvedPort[] = [];
    def.ports.forEach((p, portIndex) => {
      if (p.mode !== null && p.mode !== mode) return;
      const [rx, ry] = rotatePoint(p.x, p.y, def.width, def.height, rot);
      activePorts.push({
        portIndex,
        x: bx + rx,
        y: by + ry,
        dir: rotateDirection(p.dir, rot),
        kind: p.kind,
        flow: p.flow,
        slot: p.slot,
      });
    });

    const pipeHeight = pipeDef?.height_range.min ?? pipeCollisionHeight();
    const isPipeLayer = isPipeLayerBuilding(def, pipeHeight);
    const hasPipePort =
      isConduitBuilding(def) || activePorts.some((p) => p.kind === 'pipe');
    const logistics = getLogisticsInfo(def);

    buildings.push({
      index,
      placement,
      def,
      x: bx,
      y: by,
      width: fw,
      height: fh,
      rot,
      mode,
      disabled,
      isPipeLayer,
      hasPipePort,
      unpowered,
      logisticsKind: logistics?.kind ?? null,
      logisticsChannel: logistics?.channel ?? null,
      ports: activePorts,
    });

    for (let dy = 0; dy < fh; dy++) {
      for (let dx = 0; dx < fw; dx++) {
        const cx = bx + dx;
        const cy = by + dy;
        if (cx < 0 || cy < 0 || cx >= width || cy >= height) continue;
        const flat = cy * width + cx;
        if (isPipeLayer) {
          if (pipeFittingAt[flat] !== -1) errorCells.add(cellKey(cx, cy));
          pipeFittingAt[flat] = index;
        } else {
          if (groundBuildingAt[flat] !== -1) errorCells.add(cellKey(cx, cy));
          groundBuildingAt[flat] = index;
          if (unpowered) errorCells.add(cellKey(cx, cy));
        }
      }
    }
  }

  // 3. 展开地面传送带
  const belts: ResolvedPath[] = (factory.belts ?? []).map((segment, index) => {
    const expanded = expandPathCells(segment);
    if (!expanded.ok) {
      pathErrors.push({
        channel: 'belt',
        index,
        reason: expanded.reason,
        cells: expanded.cells,
      });
      for (const [ex, ey] of expanded.cells) {
        if (ex >= 0 && ey >= 0 && ex < width && ey < height) {
          errorCells.add(cellKey(ex, ey));
        }
      }
      return { index, channel: 'belt', segment, cells: [], error: expanded.reason };
    }
    const { cells } = expanded;
    for (const c of cells) {
      if (c.x < 0 || c.y < 0 || c.x >= width || c.y >= height) continue;
      const flat = c.y * width + c.x;
      if (groundBuildingAt[flat] !== -1 || groundBeltAt[flat] !== -1) {
        errorCells.add(cellKey(c.x, c.y));
      }
      groundBeltAt[flat] = index;
    }
    return { index, channel: 'belt', segment, cells };
  });

  // 4. 展开高架管道并检查跨层禁越碰撞
  const pipes: ResolvedPath[] = (factory.pipes ?? []).map((segment, index) => {
    const expanded = expandPathCells(segment);
    if (!expanded.ok) {
      pathErrors.push({
        channel: 'pipe',
        index,
        reason: expanded.reason,
        cells: expanded.cells,
      });
      for (const [ex, ey] of expanded.cells) {
        if (ex >= 0 && ey >= 0 && ex < width && ey < height) {
          errorCells.add(cellKey(ex, ey));
        }
      }
      return { index, channel: 'pipe', segment, cells: [], error: expanded.reason };
    }
    const { cells } = expanded;
    for (const c of cells) {
      if (c.x < 0 || c.y < 0 || c.x >= width || c.y >= height) continue;
      const flat = c.y * width + c.x;
      if (pipeFittingAt[flat] !== -1 || pipeSegmentAt[flat] !== -1) {
        errorCells.add(cellKey(c.x, c.y));
      }
      pipeSegmentAt[flat] = index;

      const groundBIdx = groundBuildingAt[flat];
      if (groundBIdx !== -1 && pipeDef) {
        const b = buildings[groundBIdx];
        if (b && buildingHeightCollides(pipeDef, b.def)) {
          errorCells.add(cellKey(c.x, c.y));
        }
      }
    }
    return { index, channel: 'pipe', segment, cells };
  });

  // 高架管道层设备与地面占用按碰撞高度范围判断是否冲突
  for (const b of buildings) {
    if (!b.isPipeLayer) continue;
    for (let dy = 0; dy < b.height; dy += 1) {
      for (let dx = 0; dx < b.width; dx += 1) {
        const cx = b.x + dx;
        const cy = b.y + dy;
        if (cx < 0 || cy < 0 || cx >= width || cy >= height) continue;
        const flat = cy * width + cx;
        const groundBIdx = groundBuildingAt[flat];
        if (
          groundBIdx !== -1 &&
          buildingHeightCollides(b.def, buildings[groundBIdx].def)
        ) {
          errorCells.add(cellKey(cx, cy));
        } else if (
          groundBeltAt[flat] !== -1 &&
          beltDef &&
          buildingHeightCollides(b.def, beltDef)
        ) {
          errorCells.add(cellKey(cx, cy));
        }
      }
    }
  }

  const conduits: ResolvedConduitPair[] = (factory.conduits ?? []).map(
    ([from, to], index) => ({ index, from, to }),
  );

  return {
    baseDef,
    width,
    height,
    buildings,
    belts,
    pipes,
    conduits,
    powerRanges,
    environmentRanges,
    formationRanges,
    formations,
    formationAt,
    errorCells,
    pathErrors,
    groundBuildingAt,
    groundBeltAt,
    pipeFittingAt,
    pipeSegmentAt,
  };
}
