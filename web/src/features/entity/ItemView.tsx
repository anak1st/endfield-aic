/**
 * 物品实体视图：基础属性 + 横向合成树 / 配方分析快捷入口 + 产出/消耗配方。
 */

import { GitFork, TableProperties } from 'lucide-react';
import { useNavigate } from 'react-router';
import {
  ITEM_CATEGORY_LABELS,
  itemFormZh,
  itemIconUrl,
} from '@/domain/catalog';
import { BUILDING_MAP, ITEM_MAP, RECIPE_INDEX } from '@/domain/catalogData';
import { candidateRecipesForItem } from '@/domain/itemTree';
import { ItemRecipeSections } from '@/features/recipe/ItemRecipeSections';
import { PLAN_PATH } from '@/shell/routes';
import { openItemChain } from '@/store/chainStore';
import { pushEntity, useEntityNavStore } from '@/store/entityNavStore';
import { usePlanStore } from '@/store/planStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';

interface ItemViewProps {
  itemId: string;
}

export function ItemView({ itemId }: ItemViewProps) {
  const navigate = useNavigate();
  const closeEntity = useEntityNavStore((s) => s.close);
  const seedForItem = usePlanStore((s) => s.seedForItem);
  const item = ITEM_MAP.get(itemId);

  if (!item) {
    return (
      <p className="text-xs text-muted-foreground">未找到物品：{itemId}</p>
    );
  }

  const hasRecipes = candidateRecipesForItem(item.id).length > 0;

  return (
    <div className="space-y-4">
      <header className="flex items-start gap-3">
        <div className="flex h-14 w-14 shrink-0 items-center justify-center rounded-[2px] border border-border bg-card p-1.5">
          <img
            src={itemIconUrl(item.id)}
            alt={item.name}
            className="h-full w-full object-contain"
          />
        </div>
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-base font-semibold text-foreground">
            {item.name}
          </h2>
          <p className="font-mono text-3xs text-muted-foreground">{item.id}</p>
          <div className="mt-1.5 flex flex-wrap items-center gap-1">
            <Badge variant="secondary">
              {ITEM_CATEGORY_LABELS[item.category]}
            </Badge>
            <Badge variant="outline">{itemFormZh(item.form)}</Badge>
            {item.fuel && (
              <Badge variant="outline">
                燃料 {item.fuel.power_w} W · {item.fuel.burn_secs}s
              </Badge>
            )}
          </div>
        </div>
        {hasRecipes && (
          <div className="flex shrink-0 items-center gap-2">
            <Button
              size="default"
              variant="outline"
              onClick={() => {
                closeEntity();
                openItemChain(item.id);
              }}
            >
              <GitFork className="h-3.5 w-3.5" />
              <span>合成树</span>
            </Button>
            <Button
              size="default"
              variant="signal"
              onClick={() => {
                seedForItem(item.id);
                closeEntity();
                navigate(PLAN_PATH);
              }}
            >
              <TableProperties className="h-3.5 w-3.5" />
              <span>配方分析</span>
            </Button>
          </div>
        )}
      </header>

      <ItemRecipeSections
        itemId={item.id}
        index={RECIPE_INDEX}
        itemMap={ITEM_MAP}
        buildingMap={BUILDING_MAP}
        columns={2}
        onPickItem={(id) => pushEntity({ kind: 'item', id })}
        onOpenRecipe={(id) => pushEntity({ kind: 'recipe', id })}
        onOpenBuilding={(id) => pushEntity({ kind: 'building', id })}
      />
    </div>
  );
}
