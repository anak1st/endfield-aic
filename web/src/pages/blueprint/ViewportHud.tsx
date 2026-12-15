/**
 * 蓝图画布左下角悬浮控制栏（Viewport HUD）：
 *
 * - 共用图层控制面板、归位 (F) 与 90° 视角旋转 (Q/E)；
 * - 实时工程遥测读数（缩放比例、旋转角度、鼠标悬停格坐标）。
 */

import { Crosshair, RotateCcw, RotateCw } from 'lucide-react';
import type { HoverInfo } from '@/domain/types';
import { LayerVisibilityPopover } from '@/features/canvas/LayerVisibilityPopover';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useBlueprintViewStore } from '@/store/blueprintViewStore';
import { Button } from '@/ui/Button';
import { ToolbarDivider } from '@/ui/ToolbarDivider';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { Z_LAYER } from '@/ui/layers';

interface ViewportHudProps {
  /** 当前画布缩放百分比。 */
  zoomPercent: number;
  /** 鼠标当前悬停的格信息。 */
  hover: HoverInfo | null;
}

export function ViewportHud({ zoomPercent, hover }: ViewportHudProps) {
  const supportsPipes = useBlueprintStore((s) => s.supportsPipes);
  const layers = useBlueprintViewStore((s) => s.layers);
  const viewRotation = useBlueprintViewStore((s) => s.viewRotation);
  const toggleLayer = useBlueprintViewStore((s) => s.toggleLayer);
  const rotateView = useBlueprintViewStore((s) => s.rotateView);
  const setLayers = useBlueprintViewStore((s) => s.setLayers);
  const requestFit = useBlueprintViewStore((s) => s.requestFit);

  return (
    <div
      className={`pointer-events-none absolute inset-x-4 bottom-4 ${Z_LAYER.HUD} flex items-end justify-between gap-3`}
    >
      {/* 左下角：图层面板 + 归位与旋转操作条 */}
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

        <ToolbarDivider />

        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              size="icon"
              variant="outline"
              aria-label="逆时针旋转视图 90 度"
              onClick={() => rotateView(-1)}
            >
              <RotateCcw className="h-3.5 w-3.5" />
            </Button>
          </TooltipTrigger>
          <TooltipContent>逆时针转 90° (Q)</TooltipContent>
        </Tooltip>

        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              size="icon"
              variant="outline"
              aria-label="顺时针旋转视图 90 度"
              onClick={() => rotateView(1)}
            >
              <RotateCw className="h-3.5 w-3.5" />
            </Button>
          </TooltipTrigger>
          <TooltipContent>顺时针转 90° (E)</TooltipContent>
        </Tooltip>
      </div>

      {/* 右下角：实时缩放、视角旋转与悬停格坐标遥测条 */}
      <div className="pointer-events-auto flex h-9 items-center gap-3 rounded-[2px] border border-border bg-card/90 px-3 font-mono text-2xs text-muted-foreground shadow-sm backdrop-blur-xs">
        <span className="text-foreground select-text">
          {hover ? `(${hover.x}, ${hover.y})` : '(--, --)'}
        </span>
        <span aria-hidden className="h-3.5 w-px bg-border" />
        <span>{viewRotation}°</span>
        <span aria-hidden className="h-3.5 w-px bg-border" />
        <span>{zoomPercent}%</span>
      </div>
    </div>
  );
}
