/**
 * 配方分析表的展示格式化辅助（纯函数）。
 */

import {
  BELT_CAPACITY_PER_MIN,
  ITEM_MAP,
  PIPE_CAPACITY_PER_MIN,
} from '@/domain/catalogData';
import type { PlanItemMatter } from '@/domain/planTypes';

export function formatQuantity(v: number): string {
  if (Math.abs(v - Math.round(v)) < 0.01) return String(Math.round(v));
  return v.toFixed(v < 10 ? 2 : 1);
}

export function formatLogisticsLines(
  ratePerMin: number | null,
  matter: PlanItemMatter | null,
): string | null {
  if (ratePerMin === null || ratePerMin <= 0 || !matter) return null;
  const isFluid = matter !== 'solid';
  const lines = ratePerMin / (isFluid ? PIPE_CAPACITY_PER_MIN : BELT_CAPACITY_PER_MIN);
  return `${formatQuantity(lines)} ${isFluid ? '管' : '带'}`;
}

export function itemMatterOf(itemId: string): PlanItemMatter {
  const form = ITEM_MAP.get(itemId)?.form;
  if (form === 'liquid') return 'liquid';
  if (form === 'gas') return 'gas';
  return 'solid';
}

export function matterShortLabel(matter: PlanItemMatter): string {
  if (matter === 'liquid') return '液';
  if (matter === 'gas') return '气';
  return '固';
}
