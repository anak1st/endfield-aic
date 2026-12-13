/**
 * 建筑详情内的配方小节：按设备运行模式列出候选配方。
 *
 * 默认只展示前若干条，列表末尾提供一次性「展开全部」；折叠本小节后
 * 列表组件卸载，展开状态自动清零。
 */

import { CollapsibleSection } from '@/ui/CollapsibleSection';
import type { ResolvedBuilding } from '@/domain/geometry';
import { recipesForBuilding, type RecipeIndex } from '@/domain/recipes';
import type { BuildingDef, ItemDef } from '@/domain/types';
import {
  EMPTY_BUILDING_RECIPES,
  RecipeList,
} from '@/features/recipe/RecipeList';

interface BuildingRecipeSectionProps {
  building: ResolvedBuilding;
  index: RecipeIndex;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  onPickItem: (itemId: string) => void;
  onOpenRecipe: (recipeId: string) => void;
  onOpenBuilding: (buildingId: string) => void;
  /** 默认展示的配方条数。 */
  limit?: number;
}

export function BuildingRecipeSection({
  building,
  index,
  itemMap,
  buildingMap,
  onPickItem,
  onOpenRecipe,
  onOpenBuilding,
  limit = 3,
}: BuildingRecipeSectionProps) {
  const recipes = recipesForBuilding(index, building.def.id);

  return (
    <CollapsibleSection
      title="RECIPE // 候选配方"
      hint={recipes.length > 0 ? `${recipes.length} 条` : '无'}
      defaultOpen
    >
      <RecipeList
        recipes={recipes}
        itemMap={itemMap}
        buildingMap={buildingMap}
        limit={limit}
        empty={EMPTY_BUILDING_RECIPES}
        onPickItem={onPickItem}
        onOpenRecipe={onOpenRecipe}
        onOpenBuilding={onOpenBuilding}
      />
    </CollapsibleSection>
  );
}
