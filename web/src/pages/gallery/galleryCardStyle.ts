/**
 * 图鉴卡片的共用尺寸与分类识别色。
 */

import type { RecipeKindKey } from '@/domain/production/recipes';
import type { ItemCategory } from '@/domain/model/catalog';

/** 图鉴建筑、物品、配方卡片共用的最小高度。 */
export const GALLERY_CARD_HEIGHT_CLASS = 'min-h-[180px]';

/** 物品分类的识别色。 */
export const ITEM_CATEGORY_ACCENT: Record<ItemCategory, string> = {
  natural_resource: '#65a30d',
  industrial_product: '#2563eb',
  usable_item: '#d97706',
  functional_item: '#0d9488',
};

/** 配方大类的识别色。 */
export const RECIPE_KIND_ACCENT: Record<RecipeKindKey, string> = {
  crafting: '#2563eb',
  extraction: '#78716c',
  formation: '#7c3aed',
  power_generation: '#eab308',
  environment_maintenance: '#0d9488',
  formation_maintenance: '#7c3aed',
  delivery: '#0284c7',
  disposal: '#6b7280',
};
