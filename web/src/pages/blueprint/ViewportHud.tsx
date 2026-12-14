/**
 * 蓝图画布左下角悬浮控制栏（Viewport HUD）：
 *
 * - 基于 Radix Popover 的图层控制面板（3 组预设 + 5 项独立图层开关）；
 * - 归位 (F) 与 90° 视角旋转 (Q/E)；
 * - 实时工程遥测读数（缩放比例、旋转角度、鼠标悬停格坐标）。
 */

import * as Popover from '@radix-ui/react-popover';
import {
  Check,
  Crosshair,
  Eye,
  Layers,
  Plug,
  RotateCcw,
  RotateCw,
  Sparkles,
  Zap,
} from 'lucide-react';
import { useState } from 'react';
import { REGION_MAP } from '@/domain/catalogData';
import {
  DEFAULT_LAYERS,
  pipeFocusLayers,
  powerFocusLayers,
} from '@/domain/layers';
import type { HoverInfo, LayerVisibility } from '@/domain/types';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useBlueprintViewStore } from '@/store/blueprintViewStore';
import { Button } from '@/ui/Button';
import { ToolbarDivider } from '@/ui/ToolbarDivider';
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
  {
    key: 'pipe',
    label: '高架管道与暗管',
    icon: Eye,
    pipeOnly: true,
  },
  { key: 'ports', label: '物理端口朝向', icon: Plug },
  { key: 'power', label: '供电覆盖范围', icon: Zap },
  {
    key: 'environment',
    label: '气体与明晦投影',
    icon: Sparkles,
  },
];

interface ViewportHudProps {
  /** 当前画布缩放百分比。 */
  zoomPercent: number;
  /** 鼠标当前悬停的格信息。 */
  hover: HoverInfo | null;
}

export function ViewportHud({ zoomPercent, hover }: ViewportHudProps) {
  const [open, setOpen] = useState(false);

  const activeRegionId = useBlueprintStore((s) => s.activeRegionId);
  const layers = useBlueprintViewStore((s) => s.layers);
  const viewRotation = useBlueprintViewStore((s) => s.viewRotation);
  const toggleLayer = useBlueprintViewStore((s) => s.toggleLayer);
  const rotateView = useBlueprintViewStore((s) => s.rotateView);
  const setLayers = useBlueprintViewStore((s) => s.setLayers);
  const requestFit = useBlueprintViewStore((s) => s.requestFit);

  const supportsPipes = activeRegionId
    ? (REGION_MAP.get(activeRegionId)?.supports_pipes ?? true)
    : true;

  const activeLayerCount = LAYER_ROWS.filter(
    (row) => !(row.pipeOnly && !supportsPipes) && layers[row.key],
  ).length;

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
      {/* 左下角：图层面板 + 归位与旋转操作条 */}
      <div className="pointer-events-auto flex items-center gap-2 rounded-[2px] border border-border bg-card/95 px-2 py-1 shadow-sm backdrop-blur-xs">
        <Popover.Root open={open} onOpenChange={setOpen}>
          <Tooltip>
            <TooltipTrigger asChild>
              <Popover.Trigger asChild>
                <Button
                  size="default"
                  variant={open ? 'default' : 'outline'}
                >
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
