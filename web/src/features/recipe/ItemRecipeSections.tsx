/**
 * 物品的产出 / 消耗两组配方小节，物品详情与图鉴侧栏共用。
 */

import { Section } from '@/ui/Section';
import {
  recipesConsuming,
  recipesProducing,
  type RecipeIndex,
} from '@/domain/recipes';
import type { BuildingDef, ItemDef } from '@/domain/types';
import { RecipeList } from './RecipeList';

const EMPTY_PRODUCE = '无配方产出该物品，可能由矿机、气泵或外部边界直供。';
const EMPTY_CONSUME = '该物品暂未作为任何配方的工艺输入或激活消耗。';

interface ItemRecipeSectionsProps {
  itemId: string;
  index: RecipeIndex;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  onPickItem: (itemId: string) => void;
  onOpenRecipe: (recipeId: string) => void;
  onOpenBuilding: (buildingId: string) => void;
  /** 每类默认展示条数；省略时全部展开。 */
  limit?: number;
  columns?: 1 | 2;
}

export function ItemRecipeSections({
  itemId,
  index,
  itemMap,
  buildingMap,
  onPickItem,
  onOpenRecipe,
  onOpenBuilding,
  limit,
  columns = 1,
}: ItemRecipeSectionsProps) {
  const producing = recipesProducing(index, itemId);
  const consuming = recipesConsuming(index, itemId);
  const listProps = {
    itemMap,
    buildingMap,
    onPickItem,
    onOpenRecipe,
    onOpenBuilding,
    limit,
    columns,
  };

  return (
    <div className="space-y-4">
      <Section title="PRODUCE // 产出配方" count={producing.length}>
        <RecipeList recipes={producing} empty={EMPTY_PRODUCE} {...listProps} />
      </Section>

      <Section title="CONSUME // 消耗配方" count={consuming.length}>
        <RecipeList recipes={consuming} empty={EMPTY_CONSUME} {...listProps} />
      </Section>
    </div>
  );
}
