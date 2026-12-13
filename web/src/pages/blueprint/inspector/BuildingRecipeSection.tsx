/**
 * 建筑详情内的配方小节：按设备运行模式列出候选配方。
 *
 * 默认只展示前若干条，列表末尾提供一次性「展开全部」；折叠本小节后
 * 列表组件卸载，展开状态自动清零。
 */

import { CollapsibleSection } from '@/ui/CollapsibleSection';
import { ExpandableList } from '@/ui/ExpandableList';
import type { ResolvedBuilding } from '@/domain/geometry';
import { recipesForBuilding, type RecipeIndex } from '@/domain/recipes';
import type { BuildingDef, ItemDef } from '@/domain/types';
import { RecipeCard } from '@/features/recipe/RecipeCard';

interface BuildingRecipeSectionProps {
  building: ResolvedBuilding;
  index: RecipeIndex;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  onPickItem: (itemId: string) => void;
  /** 默认展示的配方条数。 */
  limit?: number;
}

export function BuildingRecipeSection({
  building,
  index,
  itemMap,
  buildingMap,
  onPickItem,
  limit = 3,
}: BuildingRecipeSectionProps) {
  const recipes = recipesForBuilding(index, building.def.id, building.mode);

  return (
    <CollapsibleSection
      title="RECIPE // 候选配方"
      hint={recipes.length > 0 ? `${recipes.length} 条` : '无'}
      defaultOpen
    >
      {recipes.length > 0 ? (
        <>
          <ExpandableList
            items={recipes}
            limit={limit}
            renderItem={(recipe) => (
              <RecipeCard
                recipe={recipe}
                itemMap={itemMap}
                buildingMap={buildingMap}
                onPickItem={onPickItem}
              />
            )}
          />
          {building.mode !== 'normal' && (
            <div className="mt-1 text-3xs text-muted-foreground">
              当前仅列出 {building.mode} 模式可执行配方
            </div>
          )}
        </>
      ) : (
        <p className="text-3xs text-muted-foreground">
          该设备没有配方类作业（物流、供电或仓储设备），运行态将在实时推演接入后展示。
        </p>
      )}
    </CollapsibleSection>
  );
}
