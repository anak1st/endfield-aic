/** 在途物品显示辅助：分流、汇流、桥接与准入口所在格不绘制在途物品。 */

import type { ResolvedBaseLayout } from './geometry';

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
