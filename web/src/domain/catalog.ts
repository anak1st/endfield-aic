/**
 * 前端静态图像资源路径解析与分类文案辅助。
 *
 * 本文件只维护展示层约定（分类顺序、文案与图标路径），不含游戏数值。
 * 所有图标统一按 `aic-data` 内部 `snake_case` ID 直接命名：
 * - `icons/items/<item_id>.webp`：256×256 游戏物品图标；
 * - `icons/buildings/<building_id>.webp`：256×256 游戏建筑面板图标。
 */

import type { BuildingCategory, ItemCategory, ItemForm } from '@/domain/types';

/** 建筑官方分类排序（供图鉴筛选与分组展示共用）。 */
export const BUILDING_CATEGORY_ORDER: BuildingCategory[] = [
  'logistics',
  'resource_extraction',
  'warehouse',
  'basic_production',
  'advanced_manufacturing',
  'power',
  'functional',
  'combat_support',
];

/** 物品官方分类排序（供图鉴筛选与分组展示共用）。 */
export const ITEM_CATEGORY_ORDER: ItemCategory[] = [
  'natural_resource',
  'industrial_product',
  'usable_item',
  'functional_item',
];

/** 当前素材包缺失面板图标的建筑 ID（仅保留确实无图资源的条目）。 */
export const MISSING_BUILDING_ICON_IDS = new Set<string>([
  'water_purifier_node',
]);

/** 判断建筑是否具备可用的 UI 面板图标。 */
export function hasBuildingUiIcon(buildingId: string): boolean {
  return !MISSING_BUILDING_ICON_IDS.has(buildingId);
}

/** 返回物品原始 UI 图标 URL。 */
export function itemIconUrl(itemId: string): string {
  return `/assets/icons/items/${itemId}.webp`;
}

/** 同相位虚拟阵列共用一套相位图标文件名，避免重复存放多份相同图片。 */
const SHARED_BUILDING_ICON_ID: Record<string, string> = {
  array_light_t1: 'array_light_t4',
  array_light_t2: 'array_light_t4',
  array_light_t3: 'array_light_t4',
  array_dark_t1: 'array_dark_t4',
  array_dark_t2: 'array_dark_t4',
  array_dark_t3: 'array_dark_t4',
  array_equilibrium_t2: 'array_equilibrium_t1',
};

/** 返回建筑原始 UI 图标 URL。 */
export function buildingIconUrl(buildingId: string): string {
  const iconId = SHARED_BUILDING_ICON_ID[buildingId] ?? buildingId;
  return `/assets/icons/buildings/${iconId}.webp`;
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
