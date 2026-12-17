/**
 * 在途物品显示辅助：分流 / 汇流格隐藏物品，以及传送带物品沿流向的矩形朝向。
 */

import type { ResolvedBaseLayout } from './geometry';
import type { Direction } from './types';

const excludedCellCache = new WeakMap<ResolvedBaseLayout, Set<string>>();
const beltDirectionCache = new WeakMap<
  ResolvedBaseLayout,
  Map<string, Direction>
>();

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

/** 每格传送带的出料方向（矩形长边沿流向摆放；同格多段时取先注册的段）。 */
export function beltFlowDirections(
  layout: ResolvedBaseLayout,
): Map<string, Direction> {
  const cached = beltDirectionCache.get(layout);
  if (cached) return cached;
  const directions = new Map<string, Direction>();
  for (const segment of layout.belts) {
    for (const cell of segment.cells) {
      const key = `${cell.x},${cell.y}`;
      if (!directions.has(key)) directions.set(key, cell.dirOut);
    }
  }
  beltDirectionCache.set(layout, directions);
  return directions;
}
