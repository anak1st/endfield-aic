/**
 * 配方分析表的展示格式化辅助（纯函数）。
 */

import {
  BELT_CAPACITY_PER_MIN,
  ITEM_MAP,
  PIPE_CAPACITY_PER_MIN,
} from '@/domain/catalog/data';
import type { ItemMatter } from '@/domain/model/catalog';
import type { RecipeWorkload } from '@/domain/model/plan';

export function formatQuantity(v: number): string {
  if (Math.abs(v - Math.round(v)) < 0.01) return String(Math.round(v));
  return v.toFixed(v < 10 ? 2 : 1);
}

/** 排序或展示用的理论用量：设备看台数，阵列看直穿格数。 */
export function workloadExact(workload: RecipeWorkload): number {
  return workload.kind === 'equipment'
    ? workload.exact_machines
    : workload.exact_cells;
}

export function formatLogisticsLines(
  ratePerMin: number | null,
  matter: ItemMatter | null,
): string | null {
  if (ratePerMin === null || ratePerMin <= 0 || !matter) return null;
  const isFluid = matter !== 'solid';
  const lines = ratePerMin / (isFluid ? PIPE_CAPACITY_PER_MIN : BELT_CAPACITY_PER_MIN);
  return `${formatQuantity(lines)} ${isFluid ? '管' : '带'}`;
}

export function itemMatterOf(itemId: string): ItemMatter {
  const matter = ITEM_MAP.get(itemId)?.matter;
  if (matter === 'liquid') return 'liquid';
  if (matter === 'gas') return 'gas';
  return 'solid';
}

export function matterShortLabel(matter: ItemMatter): string {
  if (matter === 'liquid') return '液';
  if (matter === 'gas') return '气';
  return '固';
}
