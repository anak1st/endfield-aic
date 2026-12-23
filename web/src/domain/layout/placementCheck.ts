/**
 * 前端实时建造与移动合法性预判纯模块（对齐后端 `validate_factory` 与 `editor` 规则）。
 *
 * 用于画布幽灵预览的即时绿/红反馈与冲突格高亮；最终权威仍由服务端校验兜底。
 */

import { BUILDING_MAP } from '@/domain/catalog/data';
import {
  type ResolvedBaseLayout,
  type WorldRect,
  buildingHeightCollides,
  getLogisticsInfo,
  rotateDirection,
  rotateFootprint,
  rotateRect,
} from '@/domain/layout/geometry';
import type {
  BuildingDef,
  Direction,
  PortKind,
  RegionDef,
  WarehouseRole,
} from '@/domain/model/catalog';
import type { BaseFactory } from '@/domain/model/factory';

/** 单次放置/移动合法性预判结果。 */
export interface PlacementCheckResult {
  ok: boolean;
  /** 合法但会在线打断替换同通道路径格时，指明被替换的通道类型。 */
  replacePath?: PortKind;
  /** 非法时的简短中文原因。 */
  reason?: string;
  /** 需要标红高亮的冲突网格坐标列表。 */
  conflictCells: [number, number][];
}

export interface PlacementCheckInput {
  layout: ResolvedBaseLayout;
  region: RegionDef | undefined;
  /** 当前地区全部基地的静态工厂布局（用于全区上限校验，如武陵天有洪炉 ≤ 16）。 */
  regionFactories?: Readonly<Record<string, BaseFactory>>;
  def: BuildingDef;
  pos: [number, number];
  rot: number;
  /** 移动已有建筑时传入其布局下标：忽略自身原占地、原阵列区且不重复计入上限。 */
  ignoreBuildingIndex?: number;
}

/** 按鼠标所在格计算建筑居中对齐后的左上角坐标。 */
export function centeredPlacementPos(
  def: BuildingDef,
  rot: number,
  hoverCell: readonly [number, number],
): [number, number] {
  const [fw, fh] = rotateFootprint(def.width, def.height, rot);
  return [
    hoverCell[0] - Math.floor(fw / 2),
    hoverCell[1] - Math.floor(fh / 2),
  ];
}

function oppositeDir(dir: Direction): Direction {
  switch (dir) {
    case 'north':
      return 'south';
    case 'east':
      return 'west';
    case 'south':
      return 'north';
    case 'west':
      return 'east';
  }
}

function warehouseRoleOf(def: BuildingDef): WarehouseRole | null {
  return typeof def.role === 'object' && 'warehouse' in def.role
    ? def.role.warehouse
    : null;
}

function rectsOverlap(a: WorldRect, b: WorldRect): boolean {
  return (
    a.x < b.x + b.width &&
    b.x < a.x + a.width &&
    a.y < b.y + b.height &&
    b.y < a.y + a.height
  );
}

function rectsEqual(a: WorldRect, b: WorldRect): boolean {
  return (
    a.x === b.x &&
    a.y === b.y &&
    a.width === b.width &&
    a.height === b.height
  );
}

function cellKey(x: number, y: number): string {
  return `${x},${y}`;
}

function backSideTouches(
  x0: number,
  y0: number,
  fw: number,
  fh: number,
  back: Direction,
  connected: ReadonlySet<string>,
): boolean {
  switch (back) {
    case 'north':
      for (let dx = 0; dx < fw; dx += 1) {
        if (connected.has(cellKey(x0 + dx, y0 - 1))) return true;
      }
      return false;
    case 'south':
      for (let dx = 0; dx < fw; dx += 1) {
        if (connected.has(cellKey(x0 + dx, y0 + fh))) return true;
      }
      return false;
    case 'west':
      for (let dy = 0; dy < fh; dy += 1) {
        if (connected.has(cellKey(x0 - 1, y0 + dy))) return true;
      }
      return false;
    case 'east':
      for (let dy = 0; dy < fh; dy += 1) {
        if (connected.has(cellKey(x0 + fw, y0 + dy))) return true;
      }
      return false;
  }
}

/** 校验自建存取线基地（武陵）在应用候选建筑后的源桩/基段/存取口全连通约束。 */
function checkBuildableWarehouseBus(
  layout: ResolvedBaseLayout,
  candidateDef: BuildingDef,
  pos: [number, number],
  rot: number,
  ignoreIndex: number | undefined,
): string | null {
  const sourceCells = new Set<string>();
  const segmentCells = new Set<string>();
  const segments: { name: string; x: number; y: number; w: number; h: number }[] =
    [];
  const ios: {
    name: string;
    x: number;
    y: number;
    w: number;
    h: number;
    back: Direction;
  }[] = [];

  const collect = (
    def: BuildingDef,
    x: number,
    y: number,
    r: number,
  ): void => {
    const role = warehouseRoleOf(def);
    if (!role || typeof role === 'object') return;
    const [fw, fh] = rotateFootprint(def.width, def.height, r);
    if (role === 'bus_source') {
      for (let dy = 0; dy < fh; dy += 1) {
        for (let dx = 0; dx < fw; dx += 1) {
          sourceCells.add(cellKey(x + dx, y + dy));
        }
      }
    } else if (role === 'bus_segment') {
      for (let dy = 0; dy < fh; dy += 1) {
        for (let dx = 0; dx < fw; dx += 1) {
          segmentCells.add(cellKey(x + dx, y + dy));
        }
      }
      segments.push({ name: def.name, x, y, w: fw, h: fh });
    } else if (role === 'loader' || role === 'unloader') {
      const portDir = def.ports[0]
        ? rotateDirection(def.ports[0].dir, r)
        : 'north';
      ios.push({
        name: def.name,
        x,
        y,
        w: fw,
        h: fh,
        back: oppositeDir(portDir),
      });
    }
  };

  for (const b of layout.buildings) {
    if (b.index === ignoreIndex) continue;
    collect(b.def, b.x, b.y, b.rot);
  }
  collect(candidateDef, pos[0], pos[1], rot);

  // 从全部源桩出发四邻域 DFS 收集已连通的存取线格
  const connected = new Set<string>(sourceCells);
  const stack: [number, number][] = [];
  for (const key of sourceCells) {
    const [xs, ys] = key.split(',');
    stack.push([Number(xs), Number(ys)]);
  }
  while (stack.length > 0) {
    const [cx, cy] = stack.pop()!;
    for (const [dx, dy] of [
      [1, 0],
      [-1, 0],
      [0, 1],
      [0, -1],
    ] as const) {
      const nk = cellKey(cx + dx, cy + dy);
      if (segmentCells.has(nk) && !connected.has(nk)) {
        connected.add(nk);
        stack.push([cx + dx, cy + dy]);
      }
    }
  }

  for (const seg of segments) {
    let ok = false;
    for (let dy = 0; dy < seg.h && !ok; dy += 1) {
      for (let dx = 0; dx < seg.w; dx += 1) {
        if (connected.has(cellKey(seg.x + dx, seg.y + dy))) {
          ok = true;
          break;
        }
      }
    }
    if (!ok) {
      return '存取线基段须连通到源桩';
    }
  }

  for (const io of ios) {
    if (!backSideTouches(io.x, io.y, io.w, io.h, io.back, connected)) {
      return `${io.name}背部须贴合已连通的存取线`;
    }
  }
  return null;
}

/** 校验单台建筑在指定坐标与旋转角下的摆放或移动合法性。 */
export function checkBuildingPlacement(
  input: PlacementCheckInput,
): PlacementCheckResult {
  const {
    layout,
    region,
    regionFactories,
    def,
    pos,
    rot,
    ignoreBuildingIndex,
  } = input;
  const [x0, y0] = pos;
  const [fw, fh] = rotateFootprint(def.width, def.height, rot);
  const footprintCells: [number, number][] = [];
  for (let dy = 0; dy < fh; dy += 1) {
    for (let dx = 0; dx < fw; dx += 1) {
      footprintCells.push([x0 + dx, y0 + dy]);
    }
  }

  // 1. 基地边界检查
  const oobCells = footprintCells.filter(
    ([cx, cy]) => cx < 0 || cy < 0 || cx >= layout.width || cy >= layout.height,
  );
  if (oobCells.length > 0) {
    return {
      ok: false,
      reason: '超出基地可建边界',
      conflictCells: oobCells,
    };
  }

  // 2. 新建时的地区级与基地级数量上限检查
  if (ignoreBuildingIndex === undefined) {
    if (region) {
      const regLimit = region.building_limits.find(
        ([kind]) => kind === def.id,
      );
      if (regLimit) {
        const [, maxCount] = regLimit;
        let currentCount = 0;
        if (regionFactories) {
          for (const factory of Object.values(regionFactories)) {
            for (const b of factory.buildings) {
              if (b.kind === def.id) currentCount += 1;
            }
          }
        } else {
          for (const b of layout.buildings) {
            if (b.def.id === def.id) currentCount += 1;
          }
        }
        if (currentCount + 1 > maxCount) {
          return {
            ok: false,
            reason: `${def.name}已达地区上限（${maxCount} 台）`,
            conflictCells: footprintCells,
          };
        }
      }
    }
    const baseLimit = layout.baseDef.building_limits.find(
      ([kind]) => kind === def.id,
    );
    if (baseLimit) {
      const [, maxCount] = baseLimit;
      const currentCount = layout.buildings.filter(
        (b) => b.def.id === def.id,
      ).length;
      if (currentCount + 1 > maxCount) {
        return {
          ok: false,
          reason: `${def.name}已达基地上限（${maxCount} 台）`,
          conflictCells: footprintCells,
        };
      }
    }
  }

  // 3. 按 HeightRange 闭区间检查建筑与路径格碰撞（允许 1×1 物流功能件在线替换同通道路径格）
  const logistics = getLogisticsInfo(def);
  const canReplacePathChannel: PortKind | null =
    ignoreBuildingIndex === undefined &&
    logistics !== null &&
    logistics.kind !== 'path' &&
    fw === 1 &&
    fh === 1
      ? logistics.channel
      : null;

  const conflictSet = new Set<string>();
  const conflictCells: [number, number][] = [];
  let firstReason: string | undefined;
  const addConflict = (cx: number, cy: number, reason: string) => {
    const key = cellKey(cx, cy);
    if (!conflictSet.has(key)) {
      conflictSet.add(key);
      conflictCells.push([cx, cy]);
    }
    if (!firstReason) firstReason = reason;
  };

  for (const other of layout.buildings) {
    if (other.index === ignoreBuildingIndex) continue;
    if (!buildingHeightCollides(def, other.def)) continue;
    const ox0 = Math.max(x0, other.x);
    const oy0 = Math.max(y0, other.y);
    const ox1 = Math.min(x0 + fw, other.x + other.width);
    const oy1 = Math.min(y0 + fh, other.y + other.height);
    if (ox0 >= ox1 || oy0 >= oy1) continue;
    for (let cy = oy0; cy < oy1; cy += 1) {
      for (let cx = ox0; cx < ox1; cx += 1) {
        addConflict(cx, cy, `与${other.def.name}重叠`);
      }
    }
  }

  const beltDef = BUILDING_MAP.get('belt');
  const pipeDef = BUILDING_MAP.get('pipe');
  let replacePath: PortKind | undefined;

  for (const [cx, cy] of footprintCells) {
    const flat = cy * layout.width + cx;
    const hasBelt = layout.groundBeltAt[flat] !== -1;
    const hasPipe = layout.pipeSegmentAt[flat] !== -1;

    if (hasBelt && beltDef && buildingHeightCollides(def, beltDef)) {
      if (canReplacePathChannel === 'belt') {
        replacePath = 'belt';
      } else {
        addConflict(cx, cy, '与地面传送带重叠');
      }
    }
    if (hasPipe && pipeDef && buildingHeightCollides(def, pipeDef)) {
      if (canReplacePathChannel === 'pipe') {
        replacePath = 'pipe';
      } else {
        addConflict(cx, cy, '与高架管道重叠');
      }
    }
  }

  if (conflictCells.length > 0) {
    return {
      ok: false,
      reason: firstReason ?? '与已有设施重叠',
      conflictCells,
    };
  }

  // 4. 阵列区冲突检查
  const existingFormationRects = layout.formationRanges
    .filter((range) => range.buildingIndex !== ignoreBuildingIndex)
    .map((range) => range.rect);

  const occupiesGround = def.height_range.min <= 1;
  if (occupiesGround && def.id !== 'belt') {
    for (const [cx, cy] of footprintCells) {
      for (const rect of existingFormationRects) {
        if (
          cx >= rect.x &&
          cx < rect.x + rect.width &&
          cy >= rect.y &&
          cy < rect.y + rect.height
        ) {
          addConflict(cx, cy, '阵列区内只允许铺设传送带');
        }
      }
    }
    if (conflictCells.length > 0) {
      return {
        ok: false,
        reason: firstReason,
        conflictCells,
      };
    }
  }

  const newFormationRects: WorldRect[] = def.ranges
    .filter(
      (range) =>
        typeof range.effect === 'object' && 'formation_zone' in range.effect,
    )
    .map((range) => {
      const local = rotateRect(range.rect, def.width, def.height, rot);
      return {
        x: x0 + local.x,
        y: y0 + local.y,
        width: local.width,
        height: local.height,
      };
    });

  if (newFormationRects.length > 0) {
    for (const rect of newFormationRects) {
      for (const otherRect of existingFormationRects) {
        if (rectsOverlap(rect, otherRect) && !rectsEqual(rect, otherRect)) {
          return {
            ok: false,
            reason: '阵列区必须完全重合或完全分离',
            conflictCells: footprintCells,
          };
        }
      }
      for (const other of layout.buildings) {
        if (other.index === ignoreBuildingIndex) continue;
        if (other.def.height_range.min > 1) continue;
        const otherRect: WorldRect = {
          x: other.x,
          y: other.y,
          width: other.width,
          height: other.height,
        };
        if (rectsOverlap(rect, otherRect)) {
          return {
            ok: false,
            reason: `阵列区被${other.def.name}侵占`,
            conflictCells: footprintCells,
          };
        }
      }
    }
  }

  // 5. 仓库存取线与存取口硬校验
  const wRole = warehouseRoleOf(def);
  const busSpec = layout.baseDef.warehouse_bus;
  if (busSpec !== 'BuildableComponents') {
    if (wRole === 'bus_source' || wRole === 'bus_segment') {
      return {
        ok: false,
        reason: '固定外沿存取线基地不可建造该组件',
        conflictCells: footprintCells,
      };
    }
    if (wRole === 'loader' || wRole === 'unloader') {
      const portDir = def.ports[0]
        ? rotateDirection(def.ports[0].dir, rot)
        : 'north';
      const aligned = busSpec.FixedPerimeter.edges.some((edge) => {
        const flush =
          (edge === 'north' && y0 === 0 && fh === 1) ||
          (edge === 'south' && y0 + fh === layout.height && fh === 1) ||
          (edge === 'west' && x0 === 0 && fw === 1) ||
          (edge === 'east' && x0 + fw === layout.width && fw === 1);
        return flush && portDir === oppositeDir(edge);
      });
      if (!aligned) {
        return {
          ok: false,
          reason: `${def.name}须贴合并朝内对接基地存取线边界`,
          conflictCells: footprintCells,
        };
      }
    }
  } else if (
    wRole === 'bus_source' ||
    wRole === 'bus_segment' ||
    wRole === 'loader' ||
    wRole === 'unloader'
  ) {
    const busError = checkBuildableWarehouseBus(
      layout,
      def,
      pos,
      rot,
      ignoreBuildingIndex,
    );
    if (busError) {
      return {
        ok: false,
        reason: busError,
        conflictCells: footprintCells,
      };
    }
  }

  return {
    ok: true,
    replacePath,
    conflictCells: [],
  };
}
