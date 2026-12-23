/**
 * 静态游戏定义的构建期导入。
 *
 * JSON 由导出命令生成，随前端一起构建；模块加载时即完成数组、索引与映射的构建。
 */

import buildingsJson from '@/generated/buildings.json' with { type: 'json' };
import itemsJson from '@/generated/items.json' with { type: 'json' };
import prioritiesJson from '@/generated/priorities.json' with { type: 'json' };
import recipesJson from '@/generated/recipes.json' with { type: 'json' };
import regionsJson from '@/generated/regions.json' with { type: 'json' };
import transportJson from '@/generated/transport.json' with { type: 'json' };
import { type RecipeIndex, buildRecipeIndex } from '@/domain/production/recipes';
import type {
  BuildingDef,
  ItemDef,
  PriorityRule,
  RecipeDef,
  RegionDef,
} from '@/domain/model/catalog';

/** 全量物品定义。 */
export const ITEMS = itemsJson as unknown as ItemDef[];

/** 全量建筑定义。 */
export const BUILDINGS = buildingsJson as unknown as BuildingDef[];

/** 全量配方定义。 */
export const RECIPES = recipesJson as unknown as RecipeDef[];

/** 多配方物品的内置默认优先级表（与规划器共享同一份静态定义）。 */
export const PRIORITIES = prioritiesJson as unknown as PriorityRule[];

/** 全量地区与基地预设。 */
export const REGIONS = regionsJson as unknown as RegionDef[];

/** 传送带与管道的每分钟理论吞吐（由游戏数据统一导出）。 */
export const BELT_CAPACITY_PER_MIN: number = transportJson.belt_capacity_per_min;
export const PIPE_CAPACITY_PER_MIN: number = transportJson.pipe_capacity_per_min;

/** 物品 ID → 默认配方优先级顺序。 */
export const DEFAULT_PRIORITY_MAP: Map<string, string[]> = new Map(
  PRIORITIES.map((rule) => [rule.item, rule.recipes]),
);

/** 物品 ID → 定义。 */
export const ITEM_MAP: Map<string, ItemDef> = new Map(
  ITEMS.map((item) => [item.id, item]),
);

/** 建筑 ID → 定义。 */
export const BUILDING_MAP: Map<string, BuildingDef> = new Map(
  BUILDINGS.map((building) => [building.id, building]),
);

/** 地区 ID → 定义。 */
export const REGION_MAP: Map<string, RegionDef> = new Map(
  REGIONS.map((region) => [region.id, region]),
);

/** 配方双向索引（产出 / 消耗 / 设备 / 按 ID）。 */
export const RECIPE_INDEX: RecipeIndex = buildRecipeIndex(RECIPES);
