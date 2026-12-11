/**
 * 前端静态图像资源路径解析与分类文案辅助。
 *
 * 所有图标统一按 `aic-data` 内部 `snake_case` ID 直接命名，零额外映射表：
 * - `icons/items/<item_id>.webp`：原始 256×256 游戏物品图标；
 * - `icons/buildings/<building_id>.webp`：原始 256×256 游戏建筑面板图标；
 * - `topdown/reference/<building_id>.webp`：参考俯视贴图（供检视与后续自研重绘对照）。
 */

import type { BuildingCategory, ItemCategory, ItemForm } from '@/domain/types';

/** 建筑官方分类排序（供顶栏筛选与图鉴共用）。 */
export const BUILDING_CATEGORY_ORDER: BuildingCategory[] = [
  'logistics',
  'resource_extraction',
  'warehouse',
  'basic_production',
  'advanced_manufacturing',
  'power',
  'functional',
];

/** 物品官方分类排序（供顶栏筛选与图鉴共用）。 */
export const ITEM_CATEGORY_ORDER: ItemCategory[] = [
  'natural_resource',
  'industrial_product',
  'usable_item',
  'functional_item',
];

/** 不可通过建造栏摆放的固定设施或抽象占位实体（无面板图标，仅含俯视图与矢量重绘图）。 */
export const UNBUILDABLE_BUILDING_IDS = new Set<string>([
  'water_purifier_node',
  'protocol_core',
  'protocol_core_sub',
  'rebuilding_supply_port',
  'array_light_t4',
  'array_dark_t4',
  'array_equilibrium_t1',
]);

/** 判断建筑是否具备可建造 UI 面板图标。 */
export function hasBuildingUiIcon(buildingId: string): boolean {
  return !UNBUILDABLE_BUILDING_IDS.has(buildingId);
}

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
