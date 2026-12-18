/**
 * 传送带/管道侧栏占用统计：当前件数、总容量、按通道与路径范围过滤。
 */

import { describe, expect, it } from 'vitest';
import type { CellItemFrame } from '@/domain/gameTypes';
import { summarizePathOccupancy } from '@/domain/pathOccupancy';

function item(
  x: number,
  y: number,
  channel: 'belt' | 'pipe',
  itemId = 'originium_ore',
): CellItemFrame {
  return { x, y, channel, item_id: itemId, cooldown: 1 };
}

describe('summarizePathOccupancy', () => {
  it('容量按路径格数计算，并只统计该通道、该路径范围内的物品', () => {
    const cells = [
      { x: 2, y: 2 },
      { x: 2, y: 3 },
      { x: 2, y: 4 },
    ];
    const frames = [
      item(2, 2, 'belt', 'originium_ore'),
      item(2, 3, 'belt', 'cuprium_ore'),
      item(2, 3, 'pipe', 'water_clean'),
      item(9, 9, 'belt', 'originium_ore'),
      item(2, 4, 'pipe', 'water_clean'),
      item(2, 4, 'pipe', 'water_clean'),
    ];
    const belt = summarizePathOccupancy(cells, 'belt', frames);
    expect(belt.current).toBe(2);
    expect(belt.capacity).toBe(3);
    expect(belt.byItem).toEqual([
      ['cuprium_ore', 1],
      ['originium_ore', 1],
    ]);

    const pipe = summarizePathOccupancy(cells, 'pipe', frames);
    expect(pipe.current).toBe(3);
    expect(pipe.capacity).toBe(3);
    expect(pipe.byItem).toEqual([['water_clean', 3]]);
  });

  it('空路径容量为 0，满载时当前件数等于总容量', () => {
    const empty = summarizePathOccupancy([], 'belt', [item(1, 1, 'belt')]);
    expect(empty).toEqual({ current: 0, capacity: 0, byItem: [] });

    const cells = [
      { x: 1, y: 1 },
      { x: 1, y: 2 },
    ];
    const full = summarizePathOccupancy(cells, 'belt', [
      item(1, 1, 'belt', 'originium_ore'),
      item(1, 2, 'belt', 'originium_ore'),
    ]);
    expect(full.current).toBe(2);
    expect(full.capacity).toBe(2);
    expect(full.byItem).toEqual([['originium_ore', 2]]);
  });
});
