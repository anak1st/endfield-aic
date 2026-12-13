/**
 * 物品实体视图：基础属性 + 产出/消耗配方，配方与设备均可继续点击。
 */

import { Badge } from '@/ui/Badge';
import {
  ITEM_CATEGORY_LABELS,
  itemFormZh,
  itemIconUrl,
} from '@/domain/catalog';
import { recipesConsuming, recipesProducing } from '@/domain/recipes';
import { pushEntity } from '@/shell/overlayStore';
import { useWorkspaceStore } from '@/shell/workspaceStore';
import { RecipeCard } from '@/features/recipe/RecipeCard';
import { EntitySection } from './EntitySection';

interface ItemViewProps {
  itemId: string;
}

export function ItemView({ itemId }: ItemViewProps) {
  const itemMap = useWorkspaceStore((s) => s.itemMap);
  const buildingMap = useWorkspaceStore((s) => s.buildingMap);
  const recipeIndex = useWorkspaceStore((s) => s.recipeIndex);
  const item = itemMap.get(itemId);

  if (!item) {
    return <p className="text-xs text-muted-foreground">未找到物品：{itemId}</p>;
  }

  const producing = recipesProducing(recipeIndex, itemId);
  const consuming = recipesConsuming(recipeIndex, itemId);

  return (
    <div className="space-y-4">
      <header className="flex items-stretch gap-3">
        <div className="flex w-14 shrink-0 items-center justify-center border border-border bg-muted/40 p-1">
          <img
            src={itemIconUrl(item.id)}
            alt={item.name}
            className="h-full w-full object-contain"
          />
        </div>
        <div className="min-w-0">
          <h2 className="truncate text-base font-semibold text-foreground">{item.name}</h2>
          <p className="font-mono text-3xs text-muted-foreground">{item.id}</p>
          <div className="mt-1.5 flex flex-wrap items-center gap-1">
            <Badge variant="secondary">{ITEM_CATEGORY_LABELS[item.category]}</Badge>
            <Badge variant="outline">{itemFormZh(item.form)}</Badge>
            {item.fuel && (
              <Badge variant="outline">
                燃料 {item.fuel.power_w} W · {item.fuel.burn_secs}s
              </Badge>
            )}
          </div>
        </div>
      </header>

      <EntitySection title="PRODUCE // 产出配方" count={producing.length}>
        {producing.length > 0 ? (
          <div className="grid grid-cols-2 items-start gap-2">
            {producing.map((recipe) => (
              <RecipeCard
                key={recipe.id}
                recipe={recipe}
                itemMap={itemMap}
                buildingMap={buildingMap}
                onPickItem={(id) => pushEntity({ kind: 'item', id })}
                onOpenRecipe={(id) => pushEntity({ kind: 'recipe', id })}
                onOpenBuilding={(id) => pushEntity({ kind: 'building', id })}
              />
            ))}
          </div>
        ) : (
          <p className="text-3xs text-muted-foreground">
            无配方产出该物品，可能由矿机、气泵或外部边界直供。
          </p>
        )}
      </EntitySection>

      <EntitySection title="CONSUME // 消耗配方" count={consuming.length}>
        {consuming.length > 0 ? (
          <div className="grid grid-cols-2 items-start gap-2">
            {consuming.map((recipe) => (
              <RecipeCard
                key={recipe.id}
                recipe={recipe}
                itemMap={itemMap}
                buildingMap={buildingMap}
                onPickItem={(id) => pushEntity({ kind: 'item', id })}
                onOpenRecipe={(id) => pushEntity({ kind: 'recipe', id })}
                onOpenBuilding={(id) => pushEntity({ kind: 'building', id })}
              />
            ))}
          </div>
        ) : (
          <p className="text-3xs text-muted-foreground">
            该物品暂未作为任何配方的工艺输入或激活消耗。
          </p>
        )}
      </EntitySection>

    </div>
  );
}
