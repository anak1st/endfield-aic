/**
 * 游戏主舞台底部悬浮控制与遥测条：
 *
 * - 左下角：图层控制 Popover + 归位 (F)（不提供 Q/E 视角旋转，只保留物体旋转 R）；
 * - 右下角：悬停坐标、当前格实时在途物品提示、在途物品总数与缩放百分比。
 */

import { Popover } from 'radix-ui';
import {
  Check,
  Crosshair,
  Eye,
  Layers,
  Plug,
  Sparkles,
  Zap,
} from 'lucide-react';
import { useState } from 'react';
import { itemIconUrl } from '@/domain/catalog';
import { ITEM_MAP, REGION_MAP } from '@/domain/catalogData';
import {
  DEFAULT_LAYERS,
  pipeFocusLayers,
  powerFocusLayers,
} from '@/domain/layers';
import { findCellItemsAt } from '@/domain/simBuffer';
import type { HoverInfo, LayerVisibility } from '@/domain/types';
import { useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

interface LayerRowDef {
  key: Exclude<keyof LayerVisibility, 'pipeFocus'>;
  label: string;
  icon: typeof Layers;
  pipeOnly?: boolean;
}

const LAYER_ROWS: LayerRowDef[] = [
  { key: 'ground', label: '地面建筑与传送带', icon: Layers },
  { key: 'pipe', label: '高架管道与暗管', icon: Eye, pipeOnly: true },
  { key: 'ports', label: '物理端口朝向', icon: Plug },
  { key: 'power', label: '供电覆盖范围', icon: Zap },
  { key: 'environment', label: '气体与明晦投影', icon: Sparkles },
];

interface GameBottomHudProps {
  /** 当前画布缩放百分比。 */
  zoomPercent: number;
  /** 鼠标当前悬停格摘要。 */
  hover: HoverInfo | null;
}

export function GameBottomHud({ zoomPercent, hover }: GameBottomHudProps) {
  const [open, setOpen] = useState(false);

  const viewRegion = useGameStore((s) => s.viewRegion);
  const viewZone = useGameStore((s) => s.viewZone);
  const layers = useGameStore((s) => s.layers);
  const inTransitCount = useGameStore((s) => s.inTransitCount);
  const tick = useGameStore((s) => s.tick);
  const toggleLayer = useGameStore((s) => s.toggleLayer);
  const setLayers = useGameStore((s) => s.setLayers);
  const requestFit = useGameStore((s) => s.requestFit);

  // 订阅 tick 确保悬停固定格时随 2Hz 推进刷新格内物品名称
  void tick;

  const supportsPipes = viewRegion
    ? (REGION_MAP.get(viewRegion)?.supports_pipes ?? true)
    : true;

  const activeLayerCount = LAYER_ROWS.filter(
    (row) => !(row.pipeOnly && !supportsPipes) && layers[row.key],
  ).length;

  const hoverItems =
    hover && viewRegion && viewZone
      ? findCellItemsAt(viewRegion, viewZone, hover.x, hover.y)
      : [];

  const applyPreset = (preset: 'default' | 'pipe' | 'power') => {
    if (preset === 'default') {
      setLayers({ ...DEFAULT_LAYERS, pipe: supportsPipes });
    } else if (preset === 'pipe') {
      setLayers(pipeFocusLayers());
    } else {
      setLayers(powerFocusLayers());
    }
  };

  return (
    <div
      className={`pointer-events-none absolute inset-x-4 bottom-4 ${Z_LAYER.HUD} flex items-end justify-between gap-3`}
    >
      {/* 左下角：图层控制 + 归位 */}
      <div className="pointer-events-auto flex items-center gap-2 rounded-[2px] border border-border bg-card/95 px-2 py-1 shadow-sm backdrop-blur-xs">
        <Popover.Root open={open} onOpenChange={setOpen}>
          <Tooltip>
            <TooltipTrigger asChild>
              <Popover.Trigger asChild>
                <Button size="default" variant={open ? 'default' : 'outline'}>
                  <Layers className="h-3.5 w-3.5" />
                  <span>图层</span>
                  <span className="font-mono text-3xs opacity-75">
                    {activeLayerCount}
                  </span>
                </Button>
              </Popover.Trigger>
            </TooltipTrigger>
            <TooltipContent>显示图层与视图预设</TooltipContent>
          </Tooltip>

          <Popover.Portal>
            <Popover.Content
              side="top"
              align="start"
              sideOffset={10}
              onEscapeKeyDown={(event) => event.stopPropagation()}
              className={cn(
                Z_LAYER.POPOVER,
                'aic-popover-in w-60 rounded-[2px] border border-border bg-card/95 p-3 shadow-md backdrop-blur-xs focus-visible:outline-none',
              )}
            >
              <div className="mb-2 flex items-center justify-between">
                <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
                  LAYERS // 显示图层
                </span>
                <span className="font-mono text-3xs text-muted-foreground">
                  已开 {activeLayerCount}
                </span>
              </div>

              <div className="mb-2 grid grid-cols-3 gap-1">
                <Button
                  size="default"
                  variant="outline"
                  className="px-2"
                  onClick={() => applyPreset('default')}
                >
                  默认
                </Button>
                <Button
                  size="default"
                  variant="outline"
                  disabled={!supportsPipes}
                  className="px-2"
                  onClick={() => applyPreset('pipe')}
                >
                  管道
                </Button>
                <Button
                  size="default"
                  variant="outline"
                  className="px-2"
                  onClick={() => applyPreset('power')}
                >
                  供电
                </Button>
              </div>

              <div className="space-y-1 border-t border-border pt-2">
                {LAYER_ROWS.map((row) => {
                  const Icon = row.icon;
                  const disabled = Boolean(row.pipeOnly && !supportsPipes);
                  const active = !disabled && layers[row.key];
                  return (
                    <button
                      key={row.key}
                      type="button"
                      disabled={disabled}
                      onClick={() => toggleLayer(row.key)}
                      className={cn(
                        'flex w-full items-center justify-between gap-2 rounded-[2px] px-2 py-2 text-left text-xs transition-colors cursor-pointer disabled:pointer-events-none disabled:opacity-40',
                        active
                          ? 'bg-accent text-foreground'
                          : 'text-muted-foreground hover:bg-muted/70 hover:text-foreground',
                      )}
                    >
                      <div className="flex min-w-0 items-center gap-2">
                        <Icon className="h-3.5 w-3.5 shrink-0" />
                        <span className="truncate font-medium">
                          {row.label}
                        </span>
                      </div>
                      <span
                        className={cn(
                          'flex h-4 w-4 shrink-0 items-center justify-center rounded-[2px] border',
                          active
                            ? 'border-foreground/40 bg-primary text-primary-foreground'
                            : 'border-border bg-card',
                        )}
                      >
                        {active && <Check className="h-3 w-3" />}
                      </span>
                    </button>
                  );
                })}
              </div>
            </Popover.Content>
          </Popover.Portal>
        </Popover.Root>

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
