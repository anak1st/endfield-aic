/**
 * 游戏主舞台底部悬浮控制与遥测条：
 *
 * - 左下角：共用图层控制面板 + 归位 (F)（不提供 Q/E 视角旋转，只保留物体旋转 R）；
 * - 底部居中：未来设备快捷栏的占位入口（可展开 / 收起）；
 * - 右下角：连接异常时显示状态 tag；连接正常时显示当前悬浮设备。设备侧栏展开时隐藏，
 *   让出侧栏覆盖的区域。
 */

import { Crosshair, WifiOff } from 'lucide-react';
import { REGION_MAP } from '@/domain/catalog/data';
import type { WsConnectionStatus } from '@/services/gameTransport';
import type { LayerCapabilities } from '@/domain/layout/layers';
import type { HoverInfo } from '@/domain/model/catalog';
import { hoveredBuilding } from '@/engine/interaction';
import { HoveredBuildingBadge } from '@/features/canvas/HoveredBuildingBadge';
import { LayerVisibilityPopover } from '@/features/canvas/LayerVisibilityPopover';
import { useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { ControlGroup } from '@/ui/ControlGroup';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { Z_LAYER } from '@/ui/layers';
import { GameDeviceDock } from './GameDeviceDock';

interface GameBottomHudProps {
  /** 鼠标当前悬停格摘要。 */
  hover: HoverInfo | null;
  /** 设备侧栏是否已展开（展开时不再显示右下角悬停设备）。 */
  sidebarOpen?: boolean;
  /** 是否开启选中对象的上下游链路高亮。 */
  traceEnabled: boolean;
  /** 切换上下游链路高亮。 */
  onToggleTrace: () => void;
}

export function GameBottomHud({
  hover,
  sidebarOpen = false,
  traceEnabled,
  onToggleTrace,
}: GameBottomHudProps) {
  const viewRegion = useGameStore((s) => s.viewRegion);
  const layers = useGameStore((s) => s.layers);
  const layout = useGameStore((s) => s.layout);
  const toggleLayer = useGameStore((s) => s.toggleLayer);
  const setLayers = useGameStore((s) => s.setLayers);
  const requestFit = useGameStore((s) => s.requestFit);
  const wsStatus = useGameStore((s) => s.wsStatus);

  const supportsPipes = viewRegion
    ? (REGION_MAP.get(viewRegion)?.supports_pipes ?? true)
    : true;
  const region = viewRegion ? REGION_MAP.get(viewRegion) : undefined;
  const capabilities: LayerCapabilities = {
    pipes: supportsPipes,
    gas: region?.supports_gas_environment ?? true,
    formation: region?.supports_formations ?? true,
  };

  const hovered = layout ? hoveredBuilding(layout, layers, hover) : null;

  return (
    <div
      className={`pointer-events-none absolute inset-x-4 bottom-4 ${Z_LAYER.HUD}`}
    >
      <div className="flex items-end justify-between gap-3">
        {/* 左下角：图层控制 + 归位 */}
        <ControlGroup className="pointer-events-auto">
          <LayerVisibilityPopover
            layers={layers}
            capabilities={capabilities}
            onToggleLayer={toggleLayer}
            onSetLayers={setLayers}
            traceEnabled={traceEnabled}
            onToggleTrace={onToggleTrace}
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
        </ControlGroup>

        {/* 右下角：连接异常 tag 优先于悬停设备；侧栏展开时整体隐藏 */}
        <div className="pointer-events-auto shrink-0">
          {!sidebarOpen &&
            (wsStatus !== 'connected' ? (
              <ConnectionStatusTag status={wsStatus} />
            ) : hovered ? (
              <HoveredBuildingBadge building={hovered} />
            ) : null)}
        </div>
      </div>

      {/* 底部居中：未来设备快捷栏的展开入口与预留位置；侧栏展开时按剩余可视画布居中 */}
      <div
        className="pointer-events-none absolute bottom-0 -translate-x-1/2"
        style={{
          left: sidebarOpen
            ? 'calc((100% - var(--layout-inspector)) / 2)'
            : '50%',
          width: `min(520px, calc(100vw - 360px${sidebarOpen ? ' - var(--layout-inspector)' : ''}))`,
        }}
      >
        <div className="pointer-events-auto">
          <GameDeviceDock />
        </div>
      </div>
    </div>
  );
}

/** 右下角连接状态 tag：与悬停设备 badge 共用同一位置。 */
function ConnectionStatusTag({
  status,
}: {
  status: Exclude<WsConnectionStatus, 'connected'>;
}) {
  const label =
    status === 'superseded'
      ? '已被接管'
      : status === 'reconnecting'
        ? '重连中'
        : '连接中';

  return (
    <div
      role="status"
      className="pointer-events-auto flex h-7 items-center gap-1.5 rounded-[2px] border border-amber-600/40 bg-amber-50/95 px-2 text-2xs font-medium text-amber-900 shadow-sm backdrop-blur-xs"
    >
      <WifiOff className="h-3.5 w-3.5 shrink-0 text-amber-700" />
      <span>{label}</span>
    </div>
  );
}
