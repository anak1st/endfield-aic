/**
 * 素材图鉴的筛选与当前项匹配（纯函数）。
 *
 * 默认不自动选中首项：当 `selectedId` 为空或不在当前筛选结果内时返回 `null`。
 */

import { type RecipeKindKey, recipeKindKey, recipeOutputItems } from '@/domain/production/recipes';
import type {
  BuildingCategory,
  BuildingDef,
  ItemCategory,
  ItemDef,
  RecipeDef,
} from '@/domain/model/catalog';

/** 关键词是否命中中文名或内部 ID；空关键词恒为真。 */
export function matchesQuery(
  entry: { name: string; id: string },
  query: string,
): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  return (
    entry.name.toLowerCase().includes(q) || entry.id.toLowerCase().includes(q)
  );
}

/** 按官方分类与关键词筛选建筑。 */
export function filterBuildings(
  buildings: readonly BuildingDef[],
  category: 'all' | BuildingCategory,
  query: string,
): BuildingDef[] {
  return buildings.filter(
    (b) =>
      (category === 'all' || b.category === category) &&
      matchesQuery(b, query),
  );
}

/** 按官方分类与关键词筛选物品。 */
export function filterItems(
  items: readonly ItemDef[],
  category: 'all' | ItemCategory,
  query: string,
): ItemDef[] {
  return items.filter(
    (i) =>
      (category === 'all' || i.category === category) &&
      matchesQuery(i, query),
  );
}

/** 关键词是否命中配方名称、ID、关联物品（输入/产出/激活）或可执行设备；空关键词恒为真。 */
export function matchesRecipeQuery(
  recipe: RecipeDef,
  query: string,
  itemMap?: ReadonlyMap<string, ItemDef>,
  buildingMap?: ReadonlyMap<string, BuildingDef>,
): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  if (matchesQuery(recipe, q)) return true;

  for (const itemId of [
    ...recipe.inputs.map((entry) => entry.item),
    ...recipeOutputItems(recipe),
    ...recipe.activation_inputs.map((entry) => entry.item),
  ]) {
    if (itemId.toLowerCase().includes(q)) return true;
    const itemName = itemMap?.get(itemId)?.name;
    if (itemName && itemName.toLowerCase().includes(q)) return true;
  }

  for (const buildingId of recipe.buildings) {
    if (buildingId.toLowerCase().includes(q)) return true;
    const buildingName = buildingMap?.get(buildingId)?.name;
    if (buildingName && buildingName.toLowerCase().includes(q)) return true;
  }

  return false;
}

/** 按配方大类、执行设备与关键词筛选配方。 */
export function filterRecipes(
  recipes: readonly RecipeDef[],
  kind: 'all' | RecipeKindKey,
  buildingId: string,
  query: string,
  itemMap?: ReadonlyMap<string, ItemDef>,
  buildingMap?: ReadonlyMap<string, BuildingDef>,
): RecipeDef[] {
  return recipes.filter(
    (recipe) =>
      (kind === 'all' || recipeKindKey(recipe.kind) === kind) &&
      (buildingId === 'all' || recipe.buildings.includes(buildingId)) &&
      matchesRecipeQuery(recipe, query, itemMap, buildingMap),
  );
}

/** 在当前列表中查找选中项；未选中或被筛选排除时返回 `null`。 */
export function pickActive<T extends { id: string }>(
  list: readonly T[],
  selectedId: string | null,
): T | null {
  if (!selectedId) return null;
  return list.find((entry) => entry.id === selectedId) ?? null;
}
