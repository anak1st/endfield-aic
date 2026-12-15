/**
 * 共用的画布显示图层控制弹层（供蓝图预览画布与游戏实时主舞台共享）。
 *
 * 包含 3 组快捷预设（默认 / 管道 / 供电）与 5 项独立图层开关，自动按当前地区是否支持管道控制管道项可用性。
 */

import { Popover } from 'radix-ui';
import { Check, Eye, Layers, Plug, Sparkles, Zap } from 'lucide-react';
import { useState } from 'react';
import {
  DEFAULT_LAYERS,
  pipeFocusLayers,
  powerFocusLayers,
} from '@/domain/layers';
import type { LayerVisibility } from '@/domain/types';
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

interface LayerVisibilityPopoverProps {
  /** 当前图层显隐配置。 */
  layers: LayerVisibility;
  /** 当前地区或蓝图是否支持管道图层。 */
  supportsPipes: boolean;
  /** 切换单项图层开关。 */
  onToggleLayer: (key: Exclude<keyof LayerVisibility, 'pipeFocus'>) => void;
  /** 应用整套图层预设。 */
  onSetLayers: (layers: LayerVisibility) => void;
}

export function LayerVisibilityPopover({
  layers,
  supportsPipes,
  onToggleLayer,
  onSetLayers,
}: LayerVisibilityPopoverProps) {
  const [open, setOpen] = useState(false);

  const activeLayerCount = LAYER_ROWS.filter(
    (row) => !(row.pipeOnly && !supportsPipes) && layers[row.key],
  ).length;

  const applyPreset = (preset: 'default' | 'pipe' | 'power') => {
    if (preset === 'default') {
      onSetLayers({ ...DEFAULT_LAYERS, pipe: supportsPipes });
    } else if (preset === 'pipe') {
      onSetLayers(pipeFocusLayers());
    } else {
      onSetLayers(powerFocusLayers());
    }
  };

  return (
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
                  onClick={() => onToggleLayer(row.key)}
                  className={cn(
                    'flex w-full items-center justify-between gap-2 rounded-[2px] px-2 py-2 text-left text-xs transition-colors cursor-pointer disabled:pointer-events-none disabled:opacity-40',
                    active
                      ? 'bg-accent text-foreground'
                      : 'text-muted-foreground hover:bg-muted/70 hover:text-foreground',
                  )}
                >
                  <div className="flex min-w-0 items-center gap-2">
                    <Icon className="h-3.5 w-3.5 shrink-0" />
                    <span className="truncate font-medium">{row.label}</span>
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
  );
}
