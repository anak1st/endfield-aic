/**
 * 素材图鉴右侧固定宽度的原寸细节检视面板（与蓝图检视面板同宽 312px，避免点击卡片导致网格跳动）。
 */

import { ScrollArea } from '@/components/ui/scroll-area';
import {
  ITEM_CATEGORY_LABELS,
  buildingIconUrl,
  buildingTopDownRefUrl,
  itemFormZh,
  itemIconUrl,
} from '@/domain/assets';
import { modeZh } from '@/domain/palette';
import type { BuildingDef, ItemDef } from '@/domain/types';
import { AssetImage, CHECKER_BG_STYLE } from './AssetImage';

interface AssetDetailDrawerProps {
  building: BuildingDef | null;
  item: ItemDef | null;
}

export function AssetDetailDrawer({ building, item }: AssetDetailDrawerProps) {
  if (!building && !item) {
    return (
      <aside className="flex w-[312px] shrink-0 items-center justify-center border-l border-border bg-card px-4 text-center text-xs text-muted-foreground">
        未匹配到符合条件的素材
      </aside>
    );
  }

  return (
    <aside className="flex w-[312px] shrink-0 flex-col border-l border-border bg-card">
      <div className="border-b border-border px-3.5 py-2.5">
        <h3 className="truncate text-sm font-semibold text-foreground">
          {building?.name ?? item?.name}
        </h3>
        <p className="font-mono-tech mt-0.5 truncate text-[11px] text-muted-foreground">
          {building?.id ?? item?.id}
        </p>
      </div>

      <ScrollArea className="flex-1">
        <div className="space-y-4 p-3.5">
          {building ? (
            <>
              <div>
                <div className="font-mono-tech mb-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                  UI ICON // 原始面板图标 (256×256)
                </div>
                <div
                  className="flex aspect-square items-center justify-center border border-border p-3"
                  style={CHECKER_BG_STYLE}
                >
                  <AssetImage
                    key={`ui-${building.id}`}
                    src={buildingIconUrl(building.id)}
                    alt={building.name}
                    className="h-full w-full object-contain"
                  />
                </div>
                <div className="font-mono-tech mt-1 break-all text-[10px] text-muted-foreground">
                  {buildingIconUrl(building.id)}
                </div>
              </div>

              <div>
                <div className="font-mono-tech mb-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                  TOP-DOWN REF // 参考俯视图
                </div>
                <div
                  className="flex aspect-square items-center justify-center border border-border p-3"
                  style={CHECKER_BG_STYLE}
                >
                  <AssetImage
                    key={`top-${building.id}`}
                    src={buildingTopDownRefUrl(building.id)}
                    alt={`${building.name} 参考俯视图`}
                    className="h-full w-full object-contain"
                    fallbackText="暂无参考俯视图"
                  />
                </div>
                <div className="font-mono-tech mt-1 break-all text-[10px] text-muted-foreground">
                  {buildingTopDownRefUrl(building.id)}
                </div>
              </div>

              <div className="space-y-1 border-t border-border pt-2.5 text-xs">
                <div className="flex justify-between">
                  <span className="text-muted-foreground">碰撞占地</span>
                  <span className="font-mono-tech font-medium">
                    {building.width} × {building.height}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-muted-foreground">引入版本</span>
                  <span className="font-mono-tech font-medium">
                    {building.introduced_in}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-muted-foreground">运行模式</span>
                  <span className="font-medium">
                    {building.modes.map(modeZh).join(' / ')}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-muted-foreground">端口数量</span>
                  <span className="font-mono-tech font-medium">
                    {building.ports.length}
                  </span>
                </div>
              </div>
            </>
          ) : item ? (
            <>
              <div>
                <div className="font-mono-tech mb-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                  ITEM ICON // 原始物品图标 (256×256)
                </div>
                <div
                  className="flex aspect-square items-center justify-center border border-border p-3"
                  style={CHECKER_BG_STYLE}
                >
                  <AssetImage
                    key={`item-${item.id}`}
                    src={itemIconUrl(item.id)}
                    alt={item.name}
                    className="h-full w-full object-contain"
                  />
                </div>
                <div className="font-mono-tech mt-1 break-all text-[10px] text-muted-foreground">
                  {itemIconUrl(item.id)}
                </div>
              </div>
              <div className="space-y-1 border-t border-border pt-2.5 text-xs">
                <div className="flex justify-between">
                  <span className="text-muted-foreground">官方分类</span>
                  <span className="font-medium">
                    {ITEM_CATEGORY_LABELS[item.category]}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-muted-foreground">物态与堆叠</span>
                  <span className="font-medium">{itemFormZh(item.form)}</span>
                </div>
              </div>
            </>
          ) : null}
        </div>
      </ScrollArea>
    </aside>
  );
}
