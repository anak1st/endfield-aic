/**
 * 游戏设备缓存槽：正方形物品格，右下角显示堆叠数量。
 */

import { itemIconUrl } from '@/domain/view/catalogDisplay';
import { ITEM_MAP } from '@/domain/catalog/data';
import { openEntity } from '@/store/entityNavStore';

interface GameItemSlotProps {
  itemId: string;
  count: number;
}

export function GameItemSlot({ itemId, count }: GameItemSlotProps) {
  const name = ITEM_MAP.get(itemId)?.name ?? itemId;
  return (
    <button
      type="button"
      onClick={() => openEntity({ kind: 'item', id: itemId })}
      title={`${name} · ${count} 件 · 点击查看物品`}
      aria-label={`${name} ×${count}`}
      className="relative flex h-12 w-12 shrink-0 items-center justify-center rounded-[2px] border border-border bg-background/70 transition-colors hover:border-foreground/60 hover:bg-accent cursor-pointer"
    >
      <img
        src={itemIconUrl(itemId)}
        alt=""
        draggable={false}
        className="h-9 w-9 object-contain"
      />
      <span className="font-mono absolute bottom-0.5 right-0.5 rounded-[1px] bg-card/90 px-0.5 text-3xs font-semibold leading-[1.1] text-foreground">
        ×{count}
      </span>
    </button>
  );
}

/** 空缓存槽：与物品槽同尺寸的虚线方格。 */
export function GameEmptySlot() {
  return (
    <span
      aria-hidden="true"
      className="block h-12 w-12 shrink-0 rounded-[2px] border border-dashed border-border/70 bg-background/40"
    />
  );
}
