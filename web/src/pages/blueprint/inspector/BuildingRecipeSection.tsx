/**
 * 建筑详情内的配方小节：按设备运行模式列出候选配方。
 *
 * 配方是唯一保留「继续展开」的列表：默认展示前若干条，末尾提供一次性
 * 「展开全部」；其他长列表只做整段折叠。
 */

import { Section } from '@/ui/Section';
import type { ResolvedBuilding } from '@/domain/layout/geometry';
import { recipesForBuilding, type RecipeIndex } from '@/domain/production/recipes';
import type { BuildingDef, ItemDef } from '@/domain/model/catalog';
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
  const recipes = recipesForBuilding(index, building.def.id, building.mode);

  return (
    <Section title="RECIPE // 候选配方">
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
    </Section>
  );
}
