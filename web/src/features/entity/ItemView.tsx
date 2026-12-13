/**
 * 物品实体视图：基础属性 + 产出/消耗配方，配方与设备均可继续点击。
 */

import { Badge } from '@/ui/Badge';
import {
  ITEM_CATEGORY_LABELS,
  itemFormZh,
  itemIconUrl,
} from '@/domain/catalog';
import { useCatalogStore } from '@/store/catalogStore';
import { pushEntity } from '@/store/entityNavStore';
import { ItemRecipeSections } from '@/features/recipe/ItemRecipeSections';

interface ItemViewProps {
  itemId: string;
}

export function ItemView({ itemId }: ItemViewProps) {
  const itemMap = useCatalogStore((s) => s.itemMap);
  const buildingMap = useCatalogStore((s) => s.buildingMap);
  const recipeIndex = useCatalogStore((s) => s.recipeIndex);
  const item = itemMap.get(itemId);

  if (!item) {
    return <p className="text-xs text-muted-foreground">未找到物品：{itemId}</p>;
  }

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

      <ItemRecipeSections
        itemId={item.id}
        index={recipeIndex}
        itemMap={itemMap}
        buildingMap={buildingMap}
        columns={2}
        onPickItem={(id) => pushEntity({ kind: 'item', id })}
        onOpenRecipe={(id) => pushEntity({ kind: 'recipe', id })}
        onOpenBuilding={(id) => pushEntity({ kind: 'building', id })}
      />
    </div>
  );
}
