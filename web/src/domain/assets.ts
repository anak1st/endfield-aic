/**
 * 前端静态图像资源路径解析与分类文案辅助。
 *
 * 所有图标统一按 `aic-data` 内部 `snake_case` ID 直接命名，零额外映射表：
 * - `icons/items/<item_id>.webp`：原始 256×256 游戏物品图标；
 * - `icons/buildings/<building_id>.webp`：原始 256×256 游戏建筑面板图标；
 * - `topdown/reference/<building_id>.webp`：参考俯视贴图（供检视与后续自研重绘对照）。
 */

import type { ItemCategory, ItemForm } from '@/domain/types';

/** 返回物品原始 UI 图标 URL。 */
export function itemIconUrl(itemId: string): string {
  return `/assets/icons/items/${itemId}.webp`;
}

/** 返回建筑原始 UI 图标 URL。 */
export function buildingIconUrl(buildingId: string): string {
  return `/assets/icons/buildings/${buildingId}.webp`;
}

/** 返回建筑参考俯视图 URL。 */
export function buildingTopDownRefUrl(buildingId: string): string {
  return `/assets/topdown/reference/${buildingId}.webp`;
}

/** 物品官方 4 大分类中文名。 */
export const ITEM_CATEGORY_LABELS: Record<ItemCategory, string> = {
  natural_resource: '自然资源',
  industrial_product: '工业产物',
  usable_item: '可用道具',
  functional_item: '功能道具',
};

/** 物品形态中文展示文案。 */
export function itemFormZh(form: ItemForm): string {
  if (form === 'liquid') return '液态';
  if (form === 'gas') return '气态';
  return `固态 · 堆叠 ${form.solid.stack}`;
}
