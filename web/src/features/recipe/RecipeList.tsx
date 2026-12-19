/**
 * 配方列表：按需限量 + 一次性展开，卡片布局由 `columns` 决定。
 *
 * 设备详情、物品详情、图鉴侧栏都走这里，避免同一种列表各写一遍。
 */

import type { ReactNode } from 'react';
import { ExpandableList } from '@/ui/ExpandableList';
import type { BuildingDef, ItemDef, RecipeDef } from '@/domain/model/catalog';
import { RecipeCard } from './RecipeCard';

/** 设备类对象的通用空态提示。 */
export const EMPTY_BUILDING_RECIPES =
  '该设备不执行配方作业（物流、供电或仓储设备）。';

interface RecipeListProps {
  recipes: readonly RecipeDef[];
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  onPickItem: (itemId: string) => void;
  onOpenRecipe: (recipeId: string) => void;
  onOpenBuilding: (buildingId: string) => void;
  /** 默认展示条数；省略时全部展开。 */
  limit?: number;
  /** 卡片列数，默认单列。 */
  columns?: 1 | 2;
  /** 列表为空时的提示。 */
  empty?: ReactNode;
}

export function RecipeList({
  recipes,
  itemMap,
  buildingMap,
  onPickItem,
  onOpenRecipe,
  onOpenBuilding,
  limit,
  columns = 1,
  empty,
}: RecipeListProps) {
  if (recipes.length === 0) {
    return <p className="text-3xs text-muted-foreground">{empty ?? '暂无配方'}</p>;
  }

  const renderCard = (recipe: RecipeDef) => (
    <RecipeCard
      recipe={recipe}
      itemMap={itemMap}
      buildingMap={buildingMap}
      onPickItem={onPickItem}
      onOpenRecipe={onOpenRecipe}
      onOpenBuilding={onOpenBuilding}
    />
  );

  const className =
    columns === 2 ? 'grid grid-cols-2 items-stretch gap-2' : 'space-y-2';

  if (limit === undefined) {
    return (
      <div className={className}>
        {recipes.map((recipe) => (
          <div key={recipe.id} className="h-full">
            {renderCard(recipe)}
          </div>
        ))}
      </div>
    );
  }

  return (
    <ExpandableList
      items={recipes}
      limit={limit}
      className={className}
      getKey={(recipe) => recipe.id}
      renderItem={(recipe) => renderCard(recipe)}
    />
  );
}
