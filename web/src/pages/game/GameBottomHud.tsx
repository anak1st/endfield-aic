/**
 * 游戏主舞台底部悬浮控制与遥测条：
 *
 * - 左下角：共用图层控制面板 + 归位 (F)（不提供 Q/E 视角旋转，只保留物体旋转 R）；
 * - 右下角：当前悬浮设备的图标与名称。
 */

import { Crosshair } from 'lucide-react';
import { REGION_MAP } from '@/domain/catalogData';
import type { HoverInfo } from '@/domain/types';
import { hoveredBuilding } from '@/engine/interaction';
import { HoveredBuildingBadge } from '@/features/canvas/HoveredBuildingBadge';
import { LayerVisibilityPopover } from '@/features/canvas/LayerVisibilityPopover';
import { useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { Z_LAYER } from '@/ui/layers';

interface GameBottomHudProps {
  /** 鼠标当前悬停格摘要。 */
  hover: HoverInfo | null;
}

export function GameBottomHud({ hover }: GameBottomHudProps) {
  const viewRegion = useGameStore((s) => s.viewRegion);
  const layers = useGameStore((s) => s.layers);
  const layout = useGameStore((s) => s.layout);
  const toggleLayer = useGameStore((s) => s.toggleLayer);
  const setLayers = useGameStore((s) => s.setLayers);
  const requestFit = useGameStore((s) => s.requestFit);

  const supportsPipes = viewRegion
    ? (REGION_MAP.get(viewRegion)?.supports_pipes ?? true)
    : true;

  const hovered = layout ? hoveredBuilding(layout, layers, hover) : null;

  return (
    <div
      className={`pointer-events-none absolute inset-x-4 bottom-4 ${Z_LAYER.HUD} flex items-end justify-between gap-3`}
    >
      {/* 左下角：图层控制 + 归位 */}
      <div className="pointer-events-auto inline-flex items-center -space-x-px [&>button]:rounded-none [&>button:first-child]:rounded-l-[2px] [&>button:last-child]:rounded-r-[2px]">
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

      {/* 右下角：当前悬浮设备 */}
      {hovered && <HoveredBuildingBadge building={hovered} />}
    </div>
  );
}
