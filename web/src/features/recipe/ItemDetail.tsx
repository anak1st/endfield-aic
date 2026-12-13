/**
 * 物品详情：紧凑身份条 + 两列属性 + 一跳配方。
 *
 * 该面板同时服务蓝图检视与素材图鉴，物品跳转行为由 `onPickItem` 注入，
 * 因此不持有任何页面级状态；完整工艺图不在侧栏内展开。
 */

import { ChevronLeft, X } from 'lucide-react';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { ScrollArea } from '@/ui/ScrollArea';
import { ITEM_CATEGORY_LABELS, itemFormZh, itemIconUrl } from '@/domain/catalog';
import type { RecipeIndex } from '@/domain/recipes';
import type { BuildingDef, ItemDef } from '@/domain/types';
import { ItemRecipesPanel } from './ItemRecipesPanel';

interface ItemDetailProps {
  item: ItemDef;
  index: RecipeIndex;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  onPickItem: (itemId: string) => void;
  /** 返回上一件物品（存在历史时提供）。 */
  onBack?: () => void;
  /** 关闭物品详情并回到画布选中对象或基地概览。 */
  onClose?: () => void;
}

export function ItemDetail({
  item,
  index,
  itemMap,
  buildingMap,
  onPickItem,
  onBack,
  onClose,
}: ItemDetailProps) {
  const specEntries: KVEntry[] = [
    { label: '官方分类', value: ITEM_CATEGORY_LABELS[item.category] },
    { label: '物态与堆叠', value: itemFormZh(item.form) },
  ];
  if (item.fuel) {
    specEntries.push({
      label: '燃料规格',
      value: `${item.fuel.power_w} W · ${item.fuel.burn_secs}s`,
      mono: true,
    });
  }

  return (
    <aside className="flex h-full w-full flex-col">
      <div className="border-b border-border px-3 py-1.5">
        <div className="flex items-start justify-between gap-2">
          <div className="flex min-w-0 items-center gap-2">
            {onBack && (
              <Button size="icon-sm" variant="ghost" title="返回上一件物品" onClick={onBack}>
                <ChevronLeft className="h-3.5 w-3.5" />
              </Button>
            )}
            <img
              src={itemIconUrl(item.id)}
              alt={item.name}
              className="h-10 w-10 shrink-0 border border-border bg-muted/40 object-contain p-0.5"
            />
            <div className="min-w-0">
              <h2 className="truncate text-sm font-semibold text-foreground">{item.name}</h2>
              <p className="font-mono truncate text-3xs text-muted-foreground">
                {item.id}
              </p>
            </div>
          </div>
          {onClose && (
            <Button size="icon-sm" variant="ghost" onClick={onClose}>
              <X className="h-3.5 w-3.5" />
            </Button>
          )}
        </div>
      </div>

      <ScrollArea className="flex-1">
        <div className="space-y-3 p-3">
          <KVGrid entries={specEntries} />
          <ItemRecipesPanel
            key={item.id}
            itemId={item.id}
            index={index}
            itemMap={itemMap}
            buildingMap={buildingMap}
            onPickItem={onPickItem}
            limit={2}
          />
        </div>
      </ScrollArea>
    </aside>
  );
}
