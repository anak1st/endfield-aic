/**
 * 游戏主舞台底部悬浮控制与遥测条：
 *
 * - 左下角：共用图层控制面板 + 归位 (F)（不提供 Q/E 视角旋转，只保留物体旋转 R）；
 * - 右下角：悬停坐标、当前格实时在途物品提示、在途物品总数与缩放百分比。
 */

import { Crosshair } from 'lucide-react';
import { useSyncExternalStore } from 'react';
import { itemIconUrl } from '@/domain/catalog';
import { ITEM_MAP, REGION_MAP } from '@/domain/catalogData';
import {
  findCellItemsAt,
  getSimFrameBufferVersion,
  subscribeSimFrameBuffer,
} from '@/domain/simBuffer';
import type { HoverInfo } from '@/domain/types';
import { LayerVisibilityPopover } from '@/features/canvas/LayerVisibilityPopover';
import { useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { Z_LAYER } from '@/ui/layers';

interface GameBottomHudProps {
  /** 当前画布缩放百分比。 */
  zoomPercent: number;
  /** 鼠标当前悬停格摘要。 */
  hover: HoverInfo | null;
}

export function GameBottomHud({ zoomPercent, hover }: GameBottomHudProps) {
  const viewRegion = useGameStore((s) => s.viewRegion);
  const viewZone = useGameStore((s) => s.viewZone);
  const layers = useGameStore((s) => s.layers);
  const inTransitCount = useGameStore((s) => s.inTransitCount);
  const toggleLayer = useGameStore((s) => s.toggleLayer);
  const setLayers = useGameStore((s) => s.setLayers);
  const requestFit = useGameStore((s) => s.requestFit);

  // 通过 external store 订阅缓冲区版本号，仅在悬停格需要展示实时在途物品时刷新读数
  useSyncExternalStore(subscribeSimFrameBuffer, getSimFrameBufferVersion);

  const supportsPipes = viewRegion
    ? (REGION_MAP.get(viewRegion)?.supports_pipes ?? true)
    : true;

  const hoverItems =
    hover && viewRegion && viewZone
      ? findCellItemsAt(viewRegion, viewZone, hover.x, hover.y)
      : [];

  return (
    <div
      className={`pointer-events-none absolute inset-x-4 bottom-4 ${Z_LAYER.HUD} flex items-end justify-between gap-3`}
    >
      {/* 左下角：图层控制 + 归位 */}
      <div className="pointer-events-auto flex items-center gap-2 rounded-[2px] border border-border bg-card/95 px-2 py-1 shadow-sm backdrop-blur-xs">
        <LayerVisibilityPopover
          layers={layers}
          supportsPipes={supportsPipes}
          onToggleLayer={toggleLayer}
          onSetLayers={setLayers}
        />

        <Tooltip>
          <TooltipTrigger asChild>
            <Button size="default" variant="outline" onClick={requestFit}>
              <Crosshair className="h-3.5 w-3.5" />
              <span>归位</span>
            </Button>
          </TooltipTrigger>
          <TooltipContent>适配完整基地 (F)</TooltipContent>
        </Tooltip>
      </div>

      {/* 右下角：悬停在途物品 + 坐标 + 在途数 + 缩放 */}
      <div className="pointer-events-auto flex h-9 items-center gap-3 rounded-[2px] border border-border bg-card/90 px-3 font-mono text-2xs text-muted-foreground shadow-sm backdrop-blur-xs">
        {hoverItems.length > 0 && (
          <>
            <div className="flex items-center gap-2 font-sans text-xs text-foreground">
              {hoverItems.map((entry) => {
                const def = ITEM_MAP.get(entry.item_id);
                return (
                  <span
                    key={`${entry.channel}-${entry.item_id}`}
                    className="flex items-center gap-1"
                  >
                    <img
                      src={itemIconUrl(entry.item_id)}
                      alt={def?.name ?? entry.item_id}
                      className="h-4 w-4 shrink-0 object-contain"
                    />
                    <span className="font-medium">
                      {def?.name ?? entry.item_id}
                    </span>
                    <span className="font-mono text-3xs text-muted-foreground">
                      {entry.channel === 'pipe' ? '管' : '带'}
                    </span>
                  </span>
                );
              })}
            </div>
            <span aria-hidden className="h-3.5 w-px bg-border" />
          </>
        )}

        <span className="text-foreground select-text">
          {hover ? `(${hover.x}, ${hover.y})` : '(--, --)'}
        </span>
        <span aria-hidden className="h-3.5 w-px bg-border" />
        <span title="当前基地传送带与管道在途物品总数">
          在途 {inTransitCount}
        </span>
        <span aria-hidden className="h-3.5 w-px bg-border" />
        <span>{zoomPercent}%</span>
      </div>
    </div>
  );
}
