/**
 * 传送带与高架管道正交路径推导与逐格碰撞校验纯模块。
 *
 * - 支持两步点击（起点 → 终点）按先横后竖 / 先竖后横生成正交拐点序列；
 * - 自动对齐相邻建筑同通道端口或已有路径段的首尾流向；
 * - 严格按 `HeightRange` 闭区间校验逐格冲突（高架管道可跨地面传送带与存取线）。
 */

import { BUILDING_MAP } from '@/domain/catalog/data';
import {
  type ResolvedBaseLayout,
  type ResolvedPathCell,
  buildingHeightCollides,
  deltaToDirection,
  directionDelta,
  expandPathCells,
  oppositeDirection,
  rotateDirection,
} from '@/domain/layout/geometry';
import type { Direction, PortKind } from '@/domain/model/catalog';

/** 正交 L 型折线的弯折优先顺序。 */
export type PathBendMode = 'horizontal_first' | 'vertical_first';

/** 单格起点校验结果。 */
export interface PathCellCheckResult {
  ok: boolean;
  reason?: string;
}

/** 正交路径规划与逐格合法性预判结果。 */
export interface PlannedPathResult {
  channel: PortKind;
  pts: [number, number][];
  dirIn: Direction;
  dirOut: Direction;
  cells: ResolvedPathCell[];
  ok: boolean;
  reason?: string;
  conflictCells: [number, number][];
}

const ALL_DIRS: readonly Direction[] = ['north', 'east', 'south', 'west'];

function portKey(x: number, y: number, dir: Direction): string {
  return `${x},${y}:${dir}`;
}

/** 收集基地内同通道的全部输出口与输入口集合（含建筑端口与已有路径段首尾）。 */
function collectChannelPorts(
  layout: ResolvedBaseLayout,
  channel: PortKind,
): { outputs: Set<string>; inputs: Set<string> } {
  const outputs = new Set<string>();
  const inputs = new Set<string>();

  for (const b of layout.buildings) {
    for (const p of b.ports) {
      if (p.kind !== channel) continue;
      const key = portKey(p.x, p.y, p.dir);
      if (p.flow === 'output') {
        outputs.add(key);
      } else {
        inputs.add(key);
      }
    }
  }

  const paths = channel === 'pipe' ? layout.pipes : layout.belts;
  for (const seg of paths) {
    if (seg.cells.length === 0) continue;
    const first = seg.cells[0];
    const last = seg.cells[seg.cells.length - 1];
    inputs.add(portKey(first.x, first.y, first.dirIn));
    outputs.add(portKey(last.x, last.y, last.dirOut));
  }

  return { outputs, inputs };
}

/** 判断在 `cell` 的 `dir` 侧相邻格上是否存在反向指向本格的输出口。 */
function hasUpstreamOutputAt(
  cell: readonly [number, number],
  dir: Direction,
  outputs: ReadonlySet<string>,
): boolean {
  const [dx, dy] = directionDelta(dir);
  return outputs.has(
    portKey(cell[0] + dx, cell[1] + dy, oppositeDirection(dir)),
  );
}

/** 判断在 `cell` 的 `dir` 侧相邻格上是否存在反向指向本格的输入口。 */
function hasDownstreamInputAt(
  cell: readonly [number, number],
  dir: Direction,
  inputs: ReadonlySet<string>,
): boolean {
  const [dx, dy] = directionDelta(dir);
  return inputs.has(
    portKey(cell[0] + dx, cell[1] + dy, oppositeDirection(dir)),
  );
}

/** 校验单个网格是否允许铺设指定通道的路径格（边界 + 按 HeightRange 碰撞）。 */
export function checkPathCell(
  layout: ResolvedBaseLayout,
  channel: PortKind,
  cell: readonly [number, number],
): PathCellCheckResult {
  const [cx, cy] = cell;
  if (cx < 0 || cy < 0 || cx >= layout.width || cy >= layout.height) {
    return { ok: false, reason: '超出基地可建边界' };
  }

  const pathDef = BUILDING_MAP.get(channel);
  const flat = cy * layout.width + cx;

  if (channel === 'belt' && layout.groundBeltAt[flat] !== -1) {
    return { ok: false, reason: '与已有传送带重叠' };
  }
  if (channel === 'pipe' && layout.pipeSegmentAt[flat] !== -1) {
    return { ok: false, reason: '与已有管道重叠' };
  }

  if (pathDef) {
    const groundIdx = layout.groundBuildingAt[flat];
    if (groundIdx !== -1) {
      const b = layout.buildings[groundIdx];
      if (b && buildingHeightCollides(pathDef, b.def)) {
        return { ok: false, reason: `与${b.def.name}重叠` };
      }
    }
    const pipeFitIdx = layout.pipeFittingAt[flat];
    if (pipeFitIdx !== -1) {
      const b = layout.buildings[pipeFitIdx];
      if (b && buildingHeightCollides(pathDef, b.def)) {
        return { ok: false, reason: `与${b.def.name}重叠` };
      }
    }
  }

  return { ok: true };
}

/** 根据起止坐标与弯折优先顺序生成压缩后的正交拐点列表。 */
export function buildOrthogonalPoints(
  start: readonly [number, number],
  end: readonly [number, number],
  bend: PathBendMode,
): [number, number][] {
  const [sx, sy] = start;
  const [ex, ey] = end;
  if (sx === ex && sy === ey) {
    return [[sx, sy]];
  }
  if (sx === ex || sy === ey) {
    return [
      [sx, sy],
      [ex, ey],
    ];
  }
  const corner: [number, number] =
    bend === 'horizontal_first' ? [ex, sy] : [sx, ey];
  return [[sx, sy], corner, [ex, ey]];
}

/** 推导单格路径的进出方向：优先匹配相邻上下游端口，否则按用户朝向直通。 */
function inferSingleCellDirections(
  cell: readonly [number, number],
  preferredOut: Direction,
  outputs: ReadonlySet<string>,
  inputs: ReadonlySet<string>,
): { dirIn: Direction; dirOut: Direction } {
  const matchedIns = ALL_DIRS.filter((dir) =>
    hasUpstreamOutputAt(cell, dir, outputs),
  );
  const matchedOuts = ALL_DIRS.filter((dir) =>
    hasDownstreamInputAt(cell, dir, inputs),
  );

  // 若存在一对不同侧的上下游端口匹配，优先直连（优先与 preferredOut 一致）
  if (matchedIns.length > 0 && matchedOuts.length > 0) {
    const preferredPair =
      matchedOuts.includes(preferredOut)
        ? matchedIns.find((inDir) => inDir !== preferredOut)
        : undefined;
    if (preferredPair) {
      return { dirIn: preferredPair, dirOut: preferredOut };
    }
    for (const outDir of matchedOuts) {
      const straightIn = oppositeDirection(outDir);
      if (matchedIns.includes(straightIn)) {
        return { dirIn: straightIn, dirOut: outDir };
      }
    }
    for (const outDir of matchedOuts) {
      const anyIn = matchedIns.find((inDir) => inDir !== outDir);
      if (anyIn) {
        return { dirIn: anyIn, dirOut: outDir };
      }
    }
  }

  if (matchedIns.length > 0) {
    const dirIn = matchedIns[0];
    const dirOut =
      preferredOut !== dirIn ? preferredOut : oppositeDirection(dirIn);
    return { dirIn, dirOut };
  }
  if (matchedOuts.length > 0) {
    const dirOut = matchedOuts.includes(preferredOut)
      ? preferredOut
      : matchedOuts[0];
    return { dirIn: oppositeDirection(dirOut), dirOut };
  }

  return {
    dirIn: oppositeDirection(preferredOut),
    dirOut: preferredOut,
  };
}

/** 规划一段传送带或高架管道正交路径，自动推导首尾接口朝向并执行逐格冲突预判。 */
export function planOrthogonalPath(params: {
  layout: ResolvedBaseLayout;
  channel: PortKind;
  start: readonly [number, number];
  end: readonly [number, number];
  bend: PathBendMode;
  /** 单格铺设时的默认出口朝向（可通过 R 顺时针旋转）。 */
  singleCellOut?: Direction;
}): PlannedPathResult {
  const {
    layout,
    channel,
    start,
    end,
    bend,
    singleCellOut = 'east',
  } = params;
  const pts = buildOrthogonalPoints(start, end, bend);
  const { outputs, inputs } = collectChannelPorts(layout, channel);

  // 先用占位方向展开坐标序列，拿到相邻步进方向
  const rawExpanded = expandPathCells({ in: 'west', out: 'east', pts });
  const coords: [number, number][] = rawExpanded.ok
    ? rawExpanded.cells.map((c) => [c.x, c.y])
    : [[start[0], start[1]]];

  let dirIn: Direction;
  let dirOut: Direction;

  if (coords.length <= 1) {
    const inferred = inferSingleCellDirections(
      start,
      singleCellOut,
      outputs,
      inputs,
    );
    dirIn = inferred.dirIn;
    dirOut = inferred.dirOut;
  } else {
    const firstStep = deltaToDirection(
      coords[1][0] - coords[0][0],
      coords[1][1] - coords[0][1],
    );
    const defaultIn = oppositeDirection(firstStep);
    if (hasUpstreamOutputAt(coords[0], defaultIn, outputs)) {
      dirIn = defaultIn;
    } else {
      const sideIn = ALL_DIRS.find(
        (dir) =>
          dir !== firstStep && hasUpstreamOutputAt(coords[0], dir, outputs),
      );
      dirIn = sideIn ?? defaultIn;
    }

    const lastIdx = coords.length - 1;
    const lastStep = deltaToDirection(
      coords[lastIdx][0] - coords[lastIdx - 1][0],
      coords[lastIdx][1] - coords[lastIdx - 1][1],
    );
    const defaultOut = lastStep;
    const backDir = oppositeDirection(lastStep);
    if (hasDownstreamInputAt(coords[lastIdx], defaultOut, inputs)) {
      dirOut = defaultOut;
    } else {
      const sideOut = ALL_DIRS.find(
        (dir) =>
          dir !== backDir &&
          hasDownstreamInputAt(coords[lastIdx], dir, inputs),
      );
      dirOut = sideOut ?? defaultOut;
    }
  }

  const expanded = expandPathCells({ in: dirIn, out: dirOut, pts });
  const cells: ResolvedPathCell[] = expanded.ok ? expanded.cells : [];

  const conflictCells: [number, number][] = [];
  let firstReason: string | undefined;
  for (const c of cells) {
    const check = checkPathCell(layout, channel, [c.x, c.y]);
    if (!check.ok) {
      conflictCells.push([c.x, c.y]);
      if (!firstReason) firstReason = check.reason;
    }
  }

  return {
    channel,
    pts,
    dirIn,
    dirOut,
    cells,
    ok: conflictCells.length === 0 && cells.length > 0,
    reason: firstReason,
    conflictCells,
  };
}

/** 顺时针旋转单格默认流向 90°。 */
export function rotateSingleCellDirection(dir: Direction): Direction {
  return rotateDirection(dir, 90);
}
