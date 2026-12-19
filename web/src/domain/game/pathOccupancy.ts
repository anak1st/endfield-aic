/**
 * 连续传送带/管道侧栏的在途统计：当前件数、总容量与按物品汇总数量。
 *
 * 每个路径格槽同一时刻最多容纳一件物品，因此容量按物理格数计算；
 * 只统计属于指定通道且落在所选路径格内的帧条目。
 */

import type { CellItemFrame } from '@/domain/model/game';

export interface PathOccupancy {
  /** 当前路径格上的在途物品总件数。 */
  current: number;
  /** 路径总容量（每格 1 件）。 */
  capacity: number;
  /** 按物品汇总的在途数量，按数量降序、物品标识升序排列。 */
  byItem: Array<[itemId: string, count: number]>;
}

/** 汇总指定路径段上的在途物品占用。 */
export function summarizePathOccupancy(
  cells: ReadonlyArray<{ x: number; y: number }>,
  channel: 'belt' | 'pipe',
  cellItems: ReadonlyArray<CellItemFrame>,
): PathOccupancy {
  const pathCells = new Set(cells.map((cell) => `${cell.x},${cell.y}`));
  const counts = new Map<string, number>();
  let current = 0;
  for (const item of cellItems) {
    if (item.channel !== channel) continue;
    if (!pathCells.has(`${item.x},${item.y}`)) continue;
    counts.set(item.item_id, (counts.get(item.item_id) ?? 0) + 1);
    current += 1;
  }
  return {
    current,
    capacity: pathCells.size,
    byItem: Array.from(counts.entries()).sort(
      (a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
    ),
  };
}
