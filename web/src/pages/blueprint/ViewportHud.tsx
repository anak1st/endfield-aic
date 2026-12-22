/**
 * 蓝图画布左下角悬浮控制栏（Viewport HUD）：
 *
 * - 共用图层控制面板、归位 (F) 与 90° 视角旋转 (Q/E)；
 * - 当前悬浮设备的图标与名称。
 */

import { Crosshair, RotateCcw, RotateCw } from 'lucide-react';
import type { HoverInfo } from '@/domain/model/viewport';
import { hoveredBuilding } from '@/engine/interaction';
import { HoveredBuildingBadge } from '@/features/canvas/HoveredBuildingBadge';
import { LayerVisibilityPopover } from '@/features/canvas/LayerVisibilityPopover';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useBlueprintViewStore } from '@/store/blueprintViewStore';
import { Button } from '@/ui/Button';
import { ControlGroup } from '@/ui/ControlGroup';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { Z_LAYER } from '@/ui/layers';

interface ViewportHudProps {
  /** 鼠标当前悬停的格信息。 */
  hover: HoverInfo | null;
}

export function ViewportHud({ hover }: ViewportHudProps) {
  const supportsPipes = useBlueprintStore((s) => s.supportsPipes);
  const supportsGas = useBlueprintStore((s) => s.supportsGas);
  const supportsFormation = useBlueprintStore((s) => s.supportsFormation);
  const layout = useBlueprintStore((s) => s.layout);
  const layers = useBlueprintViewStore((s) => s.layers);
  const toggleLayer = useBlueprintViewStore((s) => s.toggleLayer);
  const traceEnabled = useBlueprintViewStore((s) => s.traceEnabled);
  const toggleTrace = useBlueprintViewStore((s) => s.toggleTrace);
  const rotateView = useBlueprintViewStore((s) => s.rotateView);
  const setLayers = useBlueprintViewStore((s) => s.setLayers);
  const requestFit = useBlueprintViewStore((s) => s.requestFit);

  const hovered = layout ? hoveredBuilding(layout, layers, hover) : null;

  return (
    <div
      className={`pointer-events-none absolute inset-x-4 bottom-4 ${Z_LAYER.HUD} flex items-end justify-between gap-3`}
    >
      {/* 左下角：图层面板 + 归位与旋转操作条 */}
      <ControlGroup className="pointer-events-auto">
        <LayerVisibilityPopover
          layers={layers}
          capabilities={{
            pipes: supportsPipes,
            gas: supportsGas,
            formation: supportsFormation,
          }}
          onToggleLayer={toggleLayer}
          onSetLayers={setLayers}
          traceEnabled={traceEnabled}
          onToggleTrace={toggleTrace}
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
      </ControlGroup>

      {/* 右下角：当前悬浮设备 */}
      {hovered && <HoveredBuildingBadge building={hovered} />}
    </div>
  );
}
