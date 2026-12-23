/**
 * 传送带与高架管道正交路径推导与逐格碰撞校验纯模块。
 *
 * - 支持从设备/物流件输出口格或已有路径开放尾格起步，以及在设备/物流件输入口格或已有路径开放首格结束；
 * - 空地起止点按路径自身走势直进直出，不做侧向端口猜测；
 * - 直行正交跨过已有同通道直行路径时，自动识别为桥接格（生成传送带/管道桥接器），并按高度区间校验支架冲突。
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

/** 起点预选态的锚点类型与可用出线方向。 */
export type PathStartAnchor =
  | {
      kind: 'port';
      cell: [number, number];
      outDirs: Direction[];
    }
  | {
      kind: 'path_tail';
      cell: [number, number];
      /** 已有路径尾格原本的进入方向（禁止 180° 倒灌）。 */
      tailDirIn: Direction;
      /** 已有路径尾格原本的出口方向（优先直行续接）。 */
      preferredOut: Direction;
      outDirs: Direction[];
    }
  | {
      kind: 'cell';
      cell: [number, number];
    };

/** 单格起点校验结果。 */
export interface PathCellCheckResult {
  ok: boolean;
  /** 合法时解析出的起点锚点（设备端口 / 路径尾格 / 空地格）。 */
  anchor?: PathStartAnchor;
  reason?: string;
}

/** 终点或起点吸附到的显式接口锚点（用于画布高亮目标端口或实时重绘旧路径接头转向）。 */
export interface PathSnapHighlight {
  cell: [number, number];
  kind: 'port' | 'path_endpoint';
  /** 吸附到已有路径开放端点时，该接头格在本次衔接后的新进出方向（用于在确认前实时预览弯折过渡）。 */
  previewCell?: ResolvedPathCell;
}

/** 正交路径规划与逐格合法性预判结果。 */
export interface PlannedPathResult {
  channel: PortKind;
  pts: [number, number][];
  dirIn: Direction;
  dirOut: Direction;
  cells: ResolvedPathCell[];
  /** 十字交叉自动生成桥接器的格子列表。 */
  bridgeCells: [number, number][];
  /** 起点吸附到的设备端口或路径尾格（空地起步时省略）。 */
  startSnap?: PathSnapHighlight;
  /** 终点吸附到的设备端口或路径首格（空地收口时省略）。 */
  endSnap?: PathSnapHighlight;
  /** 起点锚定在端口/路径尾格但鼠标仍停在起点格尚未指出拉出方向。 */
  awaitingDirection?: boolean;
  ok: boolean;
  reason?: string;
  conflictCells: [number, number][];
}

const ALL_DIRS: readonly Direction[] = ['north', 'east', 'south', 'west'];

function isHorizontal(dir: Direction): boolean {
  return dir === 'east' || dir === 'west';
}

function portKey(x: number, y: number, dir: Direction): string {
  return `${x},${y}:${dir}`;
}

function stepCell(
  cell: readonly [number, number],
  dir: Direction,
): [number, number] {
  const [dx, dy] = directionDelta(dir);
  return [cell[0] + dx, cell[1] + dy];
}

function inBounds(
  layout: ResolvedBaseLayout,
  cell: readonly [number, number],
): boolean {
  return (
    cell[0] >= 0 &&
    cell[1] >= 0 &&
    cell[0] < layout.width &&
    cell[1] < layout.height
  );
}

/** 收集同通道全部已有输出口与输入口，用于判断已有路径首尾是否处于开放状态。 */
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
      if (p.flow === 'output') outputs.add(key);
      else inputs.add(key);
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

/** 查找位于 `cell` 处的建筑在指定通道上的全部指定流向端口方向。 */
function findBuildingPortDirsAt(
  layout: ResolvedBaseLayout,
  channel: PortKind,
  cell: readonly [number, number],
  flow: 'output' | 'input',
): Direction[] {
  const dirs: Direction[] = [];
  const seen = new Set<Direction>();
  for (const b of layout.buildings) {
    for (const p of b.ports) {
      if (p.kind !== channel || p.x !== cell[0] || p.y !== cell[1]) continue;
      const matched =
        flow === 'output'
          ? p.flow === 'output'
          : p.flow === 'input' || p.flow === 'activation_input';
      if (matched && !seen.has(p.dir)) {
        seen.add(p.dir);
        dirs.push(p.dir);
      }
    }
  }
  return dirs;
}

/** 查找包含指定格的已有同通道路径格信息（所在路径段与格下标）。 */
function findExistingPathCell(
  layout: ResolvedBaseLayout,
  channel: PortKind,
  cell: readonly [number, number],
): { segIndex: number; cellIndex: number; pathCell: ResolvedPathCell; len: number } | null {
  if (!inBounds(layout, cell)) return null;
  const flat = cell[1] * layout.width + cell[0];
  const segIndex =
    channel === 'pipe' ? layout.pipeSegmentAt[flat] : layout.groundBeltAt[flat];
  if (segIndex === -1) return null;
  const seg =
    channel === 'pipe' ? layout.pipes[segIndex] : layout.belts[segIndex];
  if (!seg) return null;
  const cellIndex = seg.cells.findIndex(
    (c) => c.x === cell[0] && c.y === cell[1],
  );
  if (cellIndex === -1) return null;
  return {
    segIndex,
    cellIndex,
    pathCell: seg.cells[cellIndex],
    len: seg.cells.length,
  };
}

/** 校验单个空地格是否可铺设指定通道的路径格（不含自动桥接，纯格位碰撞检查）。 */
function checkRawPathCell(
  layout: ResolvedBaseLayout,
  channel: PortKind,
  cell: readonly [number, number],
): { ok: boolean; reason?: string } {
  if (!inBounds(layout, cell)) {
    return { ok: false, reason: '超出基地可建边界' };
  }
  const [cx, cy] = cell;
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

/** 检查在十字交叉格生成对应桥接器是否与其他设施高度冲突（尤其校验管道桥接器地面支架）。 */
function checkConnectorAtCell(
  layout: ResolvedBaseLayout,
  channel: PortKind,
  cell: readonly [number, number],
): { ok: boolean; reason?: string } {
  const connectorId = channel === 'pipe' ? 'pipe_connector' : 'belt_connector';
  const connectorDef = BUILDING_MAP.get(connectorId);
  if (!connectorDef) return { ok: true };

  const flat = cell[1] * layout.width + cell[0];
  const groundIdx = layout.groundBuildingAt[flat];
  if (groundIdx !== -1) {
    const b = layout.buildings[groundIdx];
    if (b && buildingHeightCollides(connectorDef, b.def)) {
      return {
        ok: false,
        reason: `${connectorDef.name}与${b.def.name}重叠`,
      };
    }
  }
  const pipeFitIdx = layout.pipeFittingAt[flat];
  if (pipeFitIdx !== -1) {
    const b = layout.buildings[pipeFitIdx];
    if (b && buildingHeightCollides(connectorDef, b.def)) {
      return {
        ok: false,
        reason: `${connectorDef.name}与${b.def.name}重叠`,
      };
    }
  }
  // 管道桥接器高度 [1,3] 带地面支架，下方若有地面传送带则不可自动桥接
  if (channel === 'pipe' && layout.groundBeltAt[flat] !== -1) {
    const beltDef = BUILDING_MAP.get('belt');
    if (beltDef && buildingHeightCollides(connectorDef, beltDef)) {
      return { ok: false, reason: '管道桥接器支架与地面传送带冲突' };
    }
  }
  return { ok: true };
}

/** 校验并解析铺设起点格：支持设备/物流件输出口格、已有路径开放尾格与普通空地格。 */
export function checkPathCell(
  layout: ResolvedBaseLayout,
  channel: PortKind,
  cell: readonly [number, number],
): PathCellCheckResult {
  if (!inBounds(layout, cell)) {
    return { ok: false, reason: '超出基地可建边界' };
  }

  // 1. 优先识别设备 / 1×1 物流件的同通道输出口格
  const outDirs = findBuildingPortDirsAt(layout, channel, cell, 'output').filter(
    (dir) => inBounds(layout, stepCell(cell, dir)),
  );
  if (outDirs.length > 0) {
    return {
      ok: true,
      anchor: { kind: 'port', cell: [cell[0], cell[1]], outDirs },
    };
  }

  // 2. 识别已有同通道路径的开放尾格（出口端点）
  const existing = findExistingPathCell(layout, channel, cell);
  if (existing && existing.cellIndex === existing.len - 1) {
    const { inputs } = collectChannelPorts(layout, channel);
    const tailOut = existing.pathCell.dirOut;
    const tailNext = stepCell(cell, tailOut);
    const tailConnected = inputs.has(
      portKey(tailNext[0], tailNext[1], oppositeDirection(tailOut)),
    );
    if (tailConnected) {
      return { ok: false, reason: '该路径端点已连接下游' };
    }
    const tailDirIn = existing.pathCell.dirIn;
    const validOutDirs = ALL_DIRS.filter(
      (dir) => dir !== tailDirIn && inBounds(layout, stepCell(cell, dir)),
    );
    if (validOutDirs.length > 0) {
      return {
        ok: true,
        anchor: {
          kind: 'path_tail',
          cell: [cell[0], cell[1]],
          tailDirIn,
          preferredOut: tailOut,
          outDirs: validOutDirs,
        },
      };
    }
  }

  // 3. 普通空地格校验
  const raw = checkRawPathCell(layout, channel, cell);
  if (!raw.ok) return raw;
  return {
    ok: true,
    anchor: { kind: 'cell', cell: [cell[0], cell[1]] },
  };
}

/** 识别终点格是否吸附到设备输入口或已有路径开放首格。 */
function resolveEndAnchor(
  layout: ResolvedBaseLayout,
  channel: PortKind,
  cell: readonly [number, number],
):
  | { kind: 'port'; cell: [number, number]; inDirs: Direction[] }
  | {
      kind: 'path_head';
      cell: [number, number];
      headDirOut: Direction;
      preferredIn: Direction;
      inDirs: Direction[];
    }
  | { kind: 'cell'; cell: [number, number] } {
  if (!inBounds(layout, cell)) {
    return { kind: 'cell', cell: [cell[0], cell[1]] };
  }

  const inDirs = findBuildingPortDirsAt(layout, channel, cell, 'input').filter(
    (dir) => inBounds(layout, stepCell(cell, dir)),
  );
  if (inDirs.length > 0) {
    return { kind: 'port', cell: [cell[0], cell[1]], inDirs };
  }

  const existing = findExistingPathCell(layout, channel, cell);
  if (existing && existing.cellIndex === 0) {
    const { outputs } = collectChannelPorts(layout, channel);
    const headIn = existing.pathCell.dirIn;
    const headPrev = stepCell(cell, headIn);
    const headConnected = outputs.has(
      portKey(headPrev[0], headPrev[1], oppositeDirection(headIn)),
    );
    if (!headConnected) {
      const headDirOut = existing.pathCell.dirOut;
      const validInDirs = ALL_DIRS.filter(
        (dir) => dir !== headDirOut && inBounds(layout, stepCell(cell, dir)),
      );
      if (validInDirs.length > 0) {
        return {
          kind: 'path_head',
          cell: [cell[0], cell[1]],
          headDirOut,
          preferredIn: headIn,
          inDirs: validInDirs,
        };
      }
    }
  }

  return { kind: 'cell', cell: [cell[0], cell[1]] };
}

/** 在多个候选出/入方向中挑选朝向目标最顺路的一个（优先可通行、缩短距离、贴合弯折轴与首选方向）。 */
function pickBestDirection(
  origin: readonly [number, number],
  target: readonly [number, number],
  candidates: readonly Direction[],
  options?: {
    preferred?: Direction;
    preferAxis?: 'horizontal' | 'vertical';
    isStepClear?: (dir: Direction) => boolean;
  },
): Direction {
  let best = candidates[0];
  let bestScore = Number.NEGATIVE_INFINITY;
  const dx = target[0] - origin[0];
  const dy = target[1] - origin[1];

  for (const dir of candidates) {
    const [vx, vy] = directionDelta(dir);
    // 点积衡量方向与目标向量的贴合度，首选轴与首选方向在平手时区分，障碍出线格降权
    const align = vx * dx + vy * dy;
    const step = stepCell(origin, dir);
    const dist = Math.abs(target[0] - step[0]) + Math.abs(target[1] - step[1]);
    const clearBonus =
      options?.isStepClear && !options.isStepClear(dir) ? -100 : 0;
    const axisBonus =
      options?.preferAxis &&
      isHorizontal(dir) === (options.preferAxis === 'horizontal')
        ? 0.25
        : 0;
    const preferredBonus = dir === options?.preferred ? 0.5 : 0;
    const score =
      clearBonus + align * 10 - dist * 2 + axisBonus + preferredBonus;
    if (score > bestScore) {
      bestScore = score;
      best = dir;
    }
  }
  return best;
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

/** 规划一段传送带或高架管道正交路径（支持显式端口/路径端点起止与十字交叉自动桥接）。 */
export function planOrthogonalPath(params: {
  layout: ResolvedBaseLayout;
  channel: PortKind;
  start: readonly [number, number];
  end: readonly [number, number];
  bend: PathBendMode;
  /** 单格空地铺设时的出口朝向（可通过 R 顺时针旋转）。 */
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

  const startRes = checkPathCell(layout, channel, start);
  const startAnchor: PathStartAnchor =
    startRes.ok && startRes.anchor
      ? startRes.anchor
      : { kind: 'cell', cell: [start[0], start[1]] };
  const endAnchor = resolveEndAnchor(layout, channel, end);

  let startSnap: PathSnapHighlight | undefined =
    startAnchor.kind === 'port'
      ? { cell: startAnchor.cell, kind: 'port' }
      : startAnchor.kind === 'path_tail'
        ? { cell: startAnchor.cell, kind: 'path_endpoint' }
        : undefined;
  let endSnap: PathSnapHighlight | undefined =
    endAnchor.kind === 'port'
      ? { cell: endAnchor.cell, kind: 'port' }
      : endAnchor.kind === 'path_head'
        ? { cell: endAnchor.cell, kind: 'path_endpoint' }
        : undefined;

  // 若起点吸附在设备端口或路径尾格，且鼠标仍停在起点格本身，等待玩家移出指明方向
  if (
    startAnchor.kind !== 'cell' &&
    start[0] === end[0] &&
    start[1] === end[1]
  ) {
    return {
      channel,
      pts: [],
      dirIn: oppositeDirection(singleCellOut),
      dirOut: singleCellOut,
      cells: [],
      bridgeCells: [],
      startSnap,
      awaitingDirection: true,
      ok: false,
      conflictCells: [],
    };
  }

  const startPreferAxis: 'horizontal' | 'vertical' =
    bend === 'horizontal_first' ? 'horizontal' : 'vertical';
  const endPreferAxis: 'horizontal' | 'vertical' =
    bend === 'horizontal_first' ? 'vertical' : 'horizontal';

  // 若终点已唯一确定输入口外侧格，起点选向时直接瞄准该格以消除对角多口歧义
  const startTarget: readonly [number, number] =
    endAnchor.kind !== 'cell' && endAnchor.inDirs.length === 1
      ? stepCell(endAnchor.cell, endAnchor.inDirs[0])
      : end;

  // 解析实际路径第一格与强制 dirIn
  let pathStartCell: [number, number] = [start[0], start[1]];
  let forcedDirIn: Direction | null = null;
  if (startAnchor.kind === 'port') {
    const outDir = pickBestDirection(
      startAnchor.cell,
      startTarget,
      startAnchor.outDirs,
      {
        preferAxis: startPreferAxis,
        isStepClear: (dir) => {
          const next = stepCell(startAnchor.cell, dir);
          return (
            (next[0] === end[0] && next[1] === end[1]) ||
            checkRawPathCell(layout, channel, next).ok
          );
        },
      },
    );
    pathStartCell = stepCell(startAnchor.cell, outDir);
    forcedDirIn = oppositeDirection(outDir);
  } else if (startAnchor.kind === 'path_tail') {
    const outDir = pickBestDirection(
      startAnchor.cell,
      startTarget,
      startAnchor.outDirs,
      {
        preferred: startAnchor.preferredOut,
        preferAxis: startPreferAxis,
        isStepClear: (dir) => {
          const next = stepCell(startAnchor.cell, dir);
          return (
            (next[0] === end[0] && next[1] === end[1]) ||
            checkRawPathCell(layout, channel, next).ok
          );
        },
      },
    );
    pathStartCell = stepCell(startAnchor.cell, outDir);
    forcedDirIn = oppositeDirection(outDir);
    startSnap = {
      cell: startAnchor.cell,
      kind: 'path_endpoint',
      previewCell: {
        x: startAnchor.cell[0],
        y: startAnchor.cell[1],
        dirIn: startAnchor.tailDirIn,
        dirOut: outDir,
      },
    };
  }

  // 若起点外侧第一格正好撞上终点设备/端点格：
  // 当其中一端为未接入的开放路径首/尾格且另一端为设备端口时，允许原地弯折该端点直接对接端口
  if (
    startAnchor.kind !== 'cell' &&
    endAnchor.kind !== 'cell' &&
    pathStartCell[0] === endAnchor.cell[0] &&
    pathStartCell[1] === endAnchor.cell[1]
  ) {
    const linkDir = deltaToDirection(
      endAnchor.cell[0] - startAnchor.cell[0],
      endAnchor.cell[1] - startAnchor.cell[1],
    );
    if (
      startAnchor.kind === 'path_tail' &&
      endAnchor.kind === 'port' &&
      startAnchor.outDirs.includes(linkDir) &&
      endAnchor.inDirs.includes(oppositeDirection(linkDir)) &&
      linkDir !== startAnchor.preferredOut
    ) {
      const turnedCell: ResolvedPathCell = {
        x: startAnchor.cell[0],
        y: startAnchor.cell[1],
        dirIn: startAnchor.tailDirIn,
        dirOut: linkDir,
      };
      return {
        channel,
        pts: [startAnchor.cell],
        dirIn: turnedCell.dirIn,
        dirOut: turnedCell.dirOut,
        cells: [turnedCell],
        bridgeCells: [],
        startSnap: {
          cell: startAnchor.cell,
          kind: 'path_endpoint',
          previewCell: turnedCell,
        },
        endSnap,
        ok: true,
        conflictCells: [],
      };
    }
    if (
      startAnchor.kind === 'port' &&
      endAnchor.kind === 'path_head' &&
      startAnchor.outDirs.includes(linkDir) &&
      endAnchor.inDirs.includes(oppositeDirection(linkDir)) &&
      oppositeDirection(linkDir) !== endAnchor.preferredIn
    ) {
      const turnedCell: ResolvedPathCell = {
        x: endAnchor.cell[0],
        y: endAnchor.cell[1],
        dirIn: oppositeDirection(linkDir),
        dirOut: endAnchor.headDirOut,
      };
      return {
        channel,
        pts: [endAnchor.cell],
        dirIn: turnedCell.dirIn,
        dirOut: turnedCell.dirOut,
        cells: [turnedCell],
        bridgeCells: [],
        startSnap,
        endSnap: {
          cell: endAnchor.cell,
          kind: 'path_endpoint',
          previewCell: turnedCell,
        },
        ok: true,
        conflictCells: [],
      };
    }
    return {
      channel,
      pts: [],
      dirIn: forcedDirIn ?? 'west',
      dirOut: oppositeDirection(forcedDirIn ?? 'west'),
      cells: [],
      bridgeCells: [],
      startSnap,
      endSnap,
      ok: false,
      reason: '两个接口已直接相邻，无需铺设路径',
      conflictCells: [],
    };
  }

  // 解析实际路径最后一格与强制 dirOut
  let pathEndCell: [number, number] = [end[0], end[1]];
  let forcedDirOut: Direction | null = null;
  if (endAnchor.kind === 'port') {
    const inDir = pickBestDirection(
      endAnchor.cell,
      pathStartCell,
      endAnchor.inDirs,
      {
        preferAxis: endPreferAxis,
        isStepClear: (dir) =>
          checkRawPathCell(layout, channel, stepCell(endAnchor.cell, dir)).ok,
      },
    );
    pathEndCell = stepCell(endAnchor.cell, inDir);
    forcedDirOut = oppositeDirection(inDir);
  } else if (endAnchor.kind === 'path_head') {
    const inDir = pickBestDirection(
      endAnchor.cell,
      pathStartCell,
      endAnchor.inDirs,
      {
        preferred: endAnchor.preferredIn,
        preferAxis: endPreferAxis,
        isStepClear: (dir) =>
          checkRawPathCell(layout, channel, stepCell(endAnchor.cell, dir)).ok,
      },
    );
    pathEndCell = stepCell(endAnchor.cell, inDir);
    forcedDirOut = oppositeDirection(inDir);
    endSnap = {
      cell: endAnchor.cell,
      kind: 'path_endpoint',
      previewCell: {
        x: endAnchor.cell[0],
        y: endAnchor.cell[1],
        dirIn: inDir,
        dirOut: endAnchor.headDirOut,
      },
    };
  }

  const pts = buildOrthogonalPoints(pathStartCell, pathEndCell, bend);
  const rawExpanded = expandPathCells({ in: 'west', out: 'east', pts });
  const coords: [number, number][] = rawExpanded.ok
    ? rawExpanded.cells.map((c) => [c.x, c.y])
    : [pathStartCell];

  // 严格按显式强制接口方向或路径自身走向确定 dirIn / dirOut，不做侧向端口猜测
  let dirIn: Direction;
  let dirOut: Direction;
  if (coords.length <= 1) {
    if (forcedDirIn && forcedDirOut) {
      dirIn = forcedDirIn;
      dirOut = forcedDirOut;
    } else if (forcedDirIn) {
      dirIn = forcedDirIn;
      dirOut = oppositeDirection(forcedDirIn);
    } else if (forcedDirOut) {
      dirOut = forcedDirOut;
      dirIn = oppositeDirection(forcedDirOut);
    } else {
      dirOut = singleCellOut;
      dirIn = oppositeDirection(singleCellOut);
    }
  } else {
    const firstStep = deltaToDirection(
      coords[1][0] - coords[0][0],
      coords[1][1] - coords[0][1],
    );
    const lastIdx = coords.length - 1;
    const lastStep = deltaToDirection(
      coords[lastIdx][0] - coords[lastIdx - 1][0],
      coords[lastIdx][1] - coords[lastIdx - 1][1],
    );
    dirIn = forcedDirIn ?? oppositeDirection(firstStep);
    dirOut = forcedDirOut ?? lastStep;
  }

  // 单格强制接口方向冲突检查（如同侧进出）
  if (coords.length === 1 && dirIn === dirOut) {
    return {
      channel,
      pts,
      dirIn,
      dirOut,
      cells: [],
      bridgeCells: [],
      startSnap,
      endSnap,
      ok: false,
      reason: '起点与终点接口方向冲突',
      conflictCells: [coords[0]],
    };
  }

  const expanded = expandPathCells({ in: dirIn, out: dirOut, pts });
  const cells: ResolvedPathCell[] = expanded.ok ? expanded.cells : [];

  const conflictCells: [number, number][] = [];
  const bridgeCells: [number, number][] = [];
  let firstReason: string | undefined;

  for (const c of cells) {
    const pos: [number, number] = [c.x, c.y];
    const rawCheck = checkRawPathCell(layout, channel, pos);
    if (rawCheck.ok) continue;

    // 尝试判定是否为合法的十字交叉自动桥接格
    const newStraight = c.dirIn === oppositeDirection(c.dirOut);
    const existing = findExistingPathCell(layout, channel, pos);
    if (newStraight && existing) {
      const oldStraight =
        existing.pathCell.dirIn === oppositeDirection(existing.pathCell.dirOut);
      if (
        oldStraight &&
        isHorizontal(c.dirIn) !== isHorizontal(existing.pathCell.dirIn)
      ) {
        const connectorCheck = checkConnectorAtCell(layout, channel, pos);
        if (connectorCheck.ok) {
          bridgeCells.push(pos);
          continue;
        }
        conflictCells.push(pos);
        if (!firstReason) firstReason = connectorCheck.reason;
        continue;
      }
    }

    conflictCells.push(pos);
    if (!firstReason) firstReason = rawCheck.reason;
  }

  return {
    channel,
    pts,
    dirIn,
    dirOut,
    cells,
    bridgeCells,
    startSnap,
    endSnap,
    ok: conflictCells.length === 0 && cells.length > 0,
    reason: firstReason,
    conflictCells,
  };
}

/** 顺时针旋转单格默认流向 90°。 */
export function rotateSingleCellDirection(dir: Direction): Direction {
  return rotateDirection(dir, 90);
}
