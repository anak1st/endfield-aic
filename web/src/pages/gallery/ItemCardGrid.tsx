/**
 * 物品原始图标卡片网格。
 */

import { itemFormZh, itemIconUrl } from '@/domain/catalog';
import type { ItemDef } from '@/domain/types';
import { AssetImage, CHECKER_BG_STYLE } from './AssetImage';

interface ItemCardGridProps {
  items: ItemDef[];
  selectedId: string | null;
  onSelect: (item: ItemDef) => void;
}

export function ItemCardGrid({
  items,
  selectedId,
  onSelect,
}: ItemCardGridProps) {
  return (
    <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6 xl:grid-cols-8">
      {items.map((item) => {
        const active = selectedId === item.id;
        return (
          <button
            key={item.id}
            type="button"
            onClick={() => onSelect(item)}
            className={`flex flex-col border bg-card p-2 text-left transition-colors cursor-pointer ${
              active
                ? 'border-foreground ring-1 ring-signal'
                : 'border-border hover:border-foreground/40'
            }`}
          >
            <div
              className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 p-2"
              style={CHECKER_BG_STYLE}
            >
              <AssetImage
                src={itemIconUrl(item.id)}
                alt={item.name}
                className="h-full w-full object-contain"
              />
            </div>
            <div className="mt-1.5 truncate text-xs font-medium text-foreground">
              {item.name}
            </div>
            <div className="font-mono-tech truncate text-[10px] text-muted-foreground">
              {item.id}
            </div>
            <div className="mt-0.5 text-[10px] text-muted-foreground">
              {itemFormZh(item.form)}
            </div>
          </button>
        );
      })}
    </div>
  );
}
