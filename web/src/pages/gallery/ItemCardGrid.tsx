/**
 * 物品原始图标卡片网格。
 */

import { ITEM_CATEGORY_LABELS, itemIconUrl } from '@/domain/view/catalogDisplay';
import type { ItemDef } from '@/domain/model/catalog';
import { Badge } from '@/ui/Badge';
import { ASSET_STAGE_STYLE, AssetImage } from '@/ui/AssetImage';
import {
  GALLERY_CARD_HEIGHT_CLASS,
  ITEM_CATEGORY_ACCENT,
} from './galleryCardStyle';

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
    <div className="grid grid-cols-2 gap-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-7 min-[1800px]:grid-cols-8">
      {items.map((item) => {
        const active = selectedId === item.id;
        return (
          <button
            key={item.id}
            type="button"
            aria-pressed={active}
            onClick={() => onSelect(item)}
            className={`flex flex-col rounded-[2px] border bg-card p-2 text-left transition-colors cursor-pointer ${GALLERY_CARD_HEIGHT_CLASS} ${
              active
                ? 'border-foreground shadow-[inset_0_0_0_1.5px_var(--signal)]'
                : 'border-border hover:border-foreground/40'
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <div className="flex items-center gap-2">
                  <span
                    className="h-2 w-2 shrink-0"
                    title={ITEM_CATEGORY_LABELS[item.category]}
                    style={{ backgroundColor: ITEM_CATEGORY_ACCENT[item.category] }}
                  />
                  <span className="truncate text-2xs font-semibold text-foreground">
                    {item.name}
                  </span>
                </div>
                <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                  {item.id}
                </div>
              </div>
              <Badge
                variant="outline"
                className="shrink-0 text-muted-foreground"
              >
                物品
              </Badge>
            </div>
            <div
              className="relative mt-2 flex h-[122px] shrink-0 items-center justify-center overflow-hidden p-2"
              style={ASSET_STAGE_STYLE}
            >
              <AssetImage
                src={itemIconUrl(item.id)}
                alt={item.name}
                className="h-full w-full object-contain"
              />
            </div>
          </button>
        );
      })}
    </div>
  );
}
