/**
 * 纯 2D 基地网格几何展开模块（严格对齐 `aic-sim::factory::geometry` 规则）。
 *
 * 产出与渲染引擎无关的逻辑空间布局 `ResolvedBaseLayout`，
 * 可同时驱动 2D 俯视图（PixiJS 8）与未来 3D 场景渲染器。
 */

import type {
  BaseAreaDef,
  BaseFactory,
  BuildingDef,
  BuildingMode,
  BuildingPlacement,
  Direction,
  LocalRect,
  LogisticsKind,
  PathSegment,
  PortFlow,
  PortKind,
  ProjectionKind,
  RangeMatch,
} from './types';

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
}

export interface ResolvedRange {
  buildingIndex: number;
  rect: WorldRect;
  matchRule: RangeMatch;
  kind: 'power' | 'gas' | 'projection';
  projectionPhase?: ProjectionKind;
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
  /** 逐格供电覆盖标记（行优先 `y * width + x`）。 */
  powerCovered: Uint8Array;
  /** 存在碰撞、跨层违规、越界或断电异常的网格坐标键 `"x,y"`。 */
  errorCells: Set<string>;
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

export function isPipeLayerBuilding(def: BuildingDef): boolean {
  return def.layer === 'overhead_pipe';
}

export function allowsPipeOverhead(def: BuildingDef): boolean {
  return (
    typeof def.layer === 'object' &&
    'ground' in def.layer &&
    def.layer.ground.allows_pipe_overhead
  );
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

/** 将正交折线拐点展开为带逐格进出方向的格序列。 */
export function expandPathCells(seg: PathSegment): ResolvedPathCell[] {
  const pts = seg.pts;
  if (pts.length === 0) return [];

  const coords: [number, number][] = [pts[0]];
  for (let i = 0; i < pts.length - 1; i++) {
    const [x0, y0] = pts[i];
    const [x1, y1] = pts[i + 1];
    if (x0 === x1 && y0 === y1) continue;
    if (x0 !== x1 && y0 !== y1) continue;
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

  return coords.map(([x, y], idx) => {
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
}

/** 将基地实景与建筑目录展开为完整的双层空间几何结构。 */
export function resolveBaseLayout(
  baseDef: BaseAreaDef,
  factory: BaseFactory,
  buildingMap: Map<string, BuildingDef>,
): ResolvedBaseLayout {
  const { width, height } = baseDef;
  const total = width * height;

  const powerCovered = new Uint8Array(total);
  const groundBuildingAt = new Int32Array(total).fill(-1);
  const groundBeltAt = new Int32Array(total).fill(-1);
  const pipeFittingAt = new Int32Array(total).fill(-1);
  const pipeSegmentAt = new Int32Array(total).fill(-1);
  const errorCells = new Set<string>();

  const powerRanges: ResolvedRange[] = [];
  const environmentRanges: ResolvedRange[] = [];

  // 1. 收集有效供电覆盖与环境/投影覆盖范围
  factory.buildings.forEach((placement, index) => {
    const def = buildingMap.get(placement.kind);
    if (!def) return;
    const rot = placement.rot ?? 0;
    const disabled = Boolean(placement.disabled);

    for (const range of def.ranges) {
      const localRotated = rotateRect(range.rect, def.width, def.height, rot);
      const worldRect: WorldRect = {
        x: placement.pos[0] + localRotated.x,
        y: placement.pos[1] + localRotated.y,
        width: localRotated.width,
        height: localRotated.height,
      };
      if (range.effect === 'power_grid') {
        if (!disabled) {
          powerRanges.push({
            buildingIndex: index,
            rect: worldRect,
            matchRule: range.match_rule,
            kind: 'power',
          });
          const x0 = Math.max(0, worldRect.x);
          const y0 = Math.max(0, worldRect.y);
          const x1 = Math.min(width, worldRect.x + worldRect.width);
          const y1 = Math.min(height, worldRect.y + worldRect.height);
          for (let y = y0; y < y1; y++) {
            for (let x = x0; x < x1; x++) {
              powerCovered[y * width + x] = 1;
            }
          }
        }
      } else if (range.effect === 'gas_field') {
        environmentRanges.push({
          buildingIndex: index,
          rect: worldRect,
          matchRule: range.match_rule,
          kind: 'gas',
        });
      } else if (
        typeof range.effect === 'object' &&
        'luminance_projection' in range.effect
      ) {
        const slot = range.effect.luminance_projection.slot;
        const phase = placement.projections?.[slot];
        environmentRanges.push({
          buildingIndex: index,
          rect: worldRect,
          matchRule: range.match_rule,
          kind: 'projection',
          projectionPhase: phase,
        });
      }
    }
  });

  // 2. 展开全部建筑占位、旋转端口与供电状态
  const buildings: ResolvedBuilding[] = [];
  factory.buildings.forEach((placement, index) => {
    const def = buildingMap.get(placement.kind);
    if (!def) return;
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

    const isPipeLayer = isPipeLayerBuilding(def);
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
  });

  // 3. 展开地面传送带
  const belts: ResolvedPath[] = (factory.belts ?? []).map((segment, index) => {
    const cells = expandPathCells(segment);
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
    const cells = expandPathCells(segment);
    for (const c of cells) {
      if (c.x < 0 || c.y < 0 || c.x >= width || c.y >= height) continue;
      const flat = c.y * width + c.x;
      if (pipeFittingAt[flat] !== -1 || pipeSegmentAt[flat] !== -1) {
        errorCells.add(cellKey(c.x, c.y));
      }
      pipeSegmentAt[flat] = index;

      const groundBIdx = groundBuildingAt[flat];
      if (groundBIdx !== -1) {
        const b = buildings[groundBIdx];
        if (b && !allowsPipeOverhead(b.def)) {
          errorCells.add(cellKey(c.x, c.y));
        }
      }
    }
    return { index, channel: 'pipe', segment, cells };
  });

  // 检查高架管道物流件下方地面建筑是否允许跨越
  for (const b of buildings) {
    if (!b.isPipeLayer) continue;
    const flat = b.y * width + b.x;
    if (flat < 0 || flat >= total) continue;
    const groundBIdx = groundBuildingAt[flat];
    if (groundBIdx !== -1) {
      const gb = buildings[groundBIdx];
      if (gb && !allowsPipeOverhead(gb.def)) {
        errorCells.add(cellKey(b.x, b.y));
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
    powerCovered,
    errorCells,
    groundBuildingAt,
    groundBeltAt,
    pipeFittingAt,
    pipeSegmentAt,
  };
}
