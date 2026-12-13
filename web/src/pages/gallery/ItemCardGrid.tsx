/**
 * 物品原始图标卡片网格。
 */

import { itemIconUrl } from '@/domain/catalog';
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
    <div className="grid grid-cols-2 gap-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-7">
      {items.map((item) => {
        const active = selectedId === item.id;
        return (
          <button
            key={item.id}
            type="button"
            onClick={() => onSelect(item)}
            className={`flex flex-col border bg-card p-2 text-left transition-colors cursor-pointer ${
              active
                ? 'border-foreground shadow-[inset_0_0_0_1.5px_var(--signal)]'
                : 'border-border hover:border-foreground/40'
            }`}
          >
            <div
              className="relative flex h-28 items-center justify-center overflow-hidden border border-border/80 p-2"
              style={CHECKER_BG_STYLE}
            >
              <span className="font-mono absolute left-1 top-1 border border-border bg-card/90 px-1 text-3xs leading-4 text-muted-foreground">
                物品
              </span>
              <AssetImage
                src={itemIconUrl(item.id)}
                alt={item.name}
                className="h-full w-full object-contain"
              />
            </div>
            <div className="mt-2 truncate text-2xs font-medium text-foreground">
              {item.name}
            </div>
            <div className="font-mono truncate text-3xs text-muted-foreground">
              {item.id}
            </div>
          </button>
        );
      })}
    </div>
  );
}
