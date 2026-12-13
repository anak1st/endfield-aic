/**
 * 物品配方面板：产出配方与消耗配方的一跳清单。
 *
 * 每类配方默认只展示前若干条，展开入口放在各自列表末尾且只展开一次；
 * 完整体验（上下游链条）属于独立工艺图工作区，不在侧栏递归展开。
 */

import { ExpandableList } from '@/ui/ExpandableList';
import { recipesConsuming, recipesProducing, type RecipeIndex } from '@/domain/recipes';
import type { BuildingDef, ItemDef } from '@/domain/types';
import { RecipeCard } from './RecipeCard';

interface ItemRecipesPanelProps {
  itemId: string;
  index: RecipeIndex;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  onPickItem: (itemId: string) => void;
  onOpenRecipe: (recipeId: string) => void;
  onOpenBuilding: (buildingId: string) => void;
  /** 每类默认展示的配方条数。 */
  limit?: number;
}

/** 小节标题与计数。 */
function SectionTitle({ text, count }: { text: string; count: number }) {
  return (
    <div className="mb-2 flex items-center justify-between">
      <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
        {text}
      </span>
      <span className="font-mono text-3xs text-muted-foreground">{count}</span>
    </div>
  );
}

export function ItemRecipesPanel({
  itemId,
  index,
  itemMap,
  buildingMap,
  onPickItem,
  onOpenRecipe,
  onOpenBuilding,
  limit = 2,
}: ItemRecipesPanelProps) {
  const producing = recipesProducing(index, itemId);
  const consuming = recipesConsuming(index, itemId);

  return (
    <div className="space-y-4">
      <section>
        <SectionTitle text="PRODUCE // 产出配方" count={producing.length} />
        {producing.length > 0 ? (
          <ExpandableList
            items={producing}
            limit={limit}
            className="space-y-2"
            renderItem={(recipe) => (
              <RecipeCard
                recipe={recipe}
                itemMap={itemMap}
                buildingMap={buildingMap}
                onPickItem={onPickItem}
                onOpenRecipe={onOpenRecipe}
                onOpenBuilding={onOpenBuilding}
              />
            )}
          />
        ) : (
          <p className="text-3xs text-muted-foreground">
            无配方产出该物品，可能由矿机、气泵或外部边界直供。
          </p>
        )}
      </section>

      <section>
        <SectionTitle text="CONSUME // 消耗配方" count={consuming.length} />
        {consuming.length > 0 ? (
          <ExpandableList
            items={consuming}
            limit={limit}
            className="space-y-2"
            renderItem={(recipe) => (
              <RecipeCard
                recipe={recipe}
                itemMap={itemMap}
                buildingMap={buildingMap}
                onPickItem={onPickItem}
                onOpenRecipe={onOpenRecipe}
                onOpenBuilding={onOpenBuilding}
              />
            )}
          />
        ) : (
          <p className="text-3xs text-muted-foreground">
            该物品暂未作为任何配方的工艺输入或激活消耗。
          </p>
        )}
      </section>
    </div>
  );
}
