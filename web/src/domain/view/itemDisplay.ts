/** 在途物品显示辅助：排除物流组件格，并提供各物流格的进出侧方向。 */

import type { Direction } from '@/domain/model/catalog';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';

const excludedCellCache = new WeakMap<ResolvedBaseLayout, Set<string>>();

/**
 * 返回不绘制在途物品的格子：分流、汇流、桥接、准入四组 1×1 物流组件（传送带 / 管道各两种通道）。
 * 这些组件是独立设备，不按传送带或管道本身处理。
 */
export function itemExcludedCells(layout: ResolvedBaseLayout): Set<string> {
  const cached = excludedCellCache.get(layout);
  if (cached) return cached;
  const cells = new Set<string>();
  for (const building of layout.buildings) {
    if (
      building.logisticsKind === null ||
      building.logisticsKind === 'path'
    ) {
      continue;
    }
    for (let dy = 0; dy < building.height; dy += 1) {
      for (let dx = 0; dx < building.width; dx += 1) {
        cells.add(`${building.x + dx},${building.y + dy}`);
      }
    }
  }
  excludedCellCache.set(layout, cells);
  return cells;
}

/** 单个物流格在路径上的进入侧与离开侧方向。 */
export interface ItemCellFlow {
  /** 进入侧方向，指向物品来的那一格。 */
  dirIn: Direction;
  /** 离开侧方向，指向物品去的那一格。 */
  dirOut: Direction;
}

const flowCache = new WeakMap<ResolvedBaseLayout, Map<string, ItemCellFlow>>();

/**
 * 返回每个物流格 `通道:x,y` 的进入侧与离开侧方向。
 *
 * 两者用于在途物品在格内沿中心线行进，并在转弯格按圆角转向。
 */
export function itemCellFlows(
  layout: ResolvedBaseLayout,
): Map<string, ItemCellFlow> {
  const cached = flowCache.get(layout);
  if (cached) return cached;
  const flows = new Map<string, ItemCellFlow>();
  for (const seg of layout.belts) {
    for (const c of seg.cells) {
      flows.set(`belt:${c.x},${c.y}`, { dirIn: c.dirIn, dirOut: c.dirOut });
    }
  }
  for (const seg of layout.pipes) {
    for (const c of seg.cells) {
      flows.set(`pipe:${c.x},${c.y}`, { dirIn: c.dirIn, dirOut: c.dirOut });
    }
  }
  flowCache.set(layout, flows);
  return flows;
}
