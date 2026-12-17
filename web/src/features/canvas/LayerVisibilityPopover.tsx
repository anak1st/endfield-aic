/**
 * 共用的画布图层控制弹层（供蓝图预览画布与游戏实时主舞台共享）。
 *
 * 普通图层开关之外，管道模式是独立开关：它负责淡化其他内容、优先显示并选中管道，
 * 不是“把几个图层一起打开”的预设。
 */

import { Popover } from 'radix-ui';
import { Check, Eye, GitBranch, Layers, Plug, Sparkles, Zap } from 'lucide-react';
import { useState } from 'react';
import {
  DEFAULT_LAYERS,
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
  /** 切换单项图层或管道模式。 */
  onToggleLayer: (key: keyof LayerVisibility) => void;
  /** 应用整套图层预设。 */
  onSetLayers: (layers: LayerVisibility) => void;
  /** 是否开启选中对象的上下游链路高亮（未传回调时不显示该开关）。 */
  traceEnabled?: boolean;
  /** 切换上下游链路高亮。 */
  onToggleTrace?: () => void;
}

export function LayerVisibilityPopover({
  layers,
  supportsPipes,
  onToggleLayer,
  onSetLayers,
  traceEnabled = false,
  onToggleTrace,
}: LayerVisibilityPopoverProps) {
  const [open, setOpen] = useState(false);
  const pipeFocus = supportsPipes && layers.pipeFocus;

  const activeLayerCount = LAYER_ROWS.filter(
    (row) => !(row.pipeOnly && !supportsPipes) && layers[row.key],
  ).length;

  const applyPreset = (preset: 'default' | 'power') => {
    if (preset === 'default') {
      onSetLayers({ ...DEFAULT_LAYERS, pipe: supportsPipes });
    } else {
      onSetLayers(powerFocusLayers());
    }
  };

  return (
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
            'aic-popover-in w-64 rounded-[2px] border border-border bg-card/95 p-3 shadow-md backdrop-blur-xs focus-visible:outline-none',
          )}
        >
          <div className="mb-2 flex items-center justify-between">
            <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
              LAYERS // 图层
            </span>
            <span className="font-mono text-3xs text-muted-foreground">
              已开 {activeLayerCount} 层
            </span>
          </div>

          {onToggleTrace && (
            <button
              type="button"
              role="switch"
              aria-checked={traceEnabled}
              title={traceEnabled ? '关闭链路高亮' : '开启链路高亮'}
              onClick={onToggleTrace}
              className={cn(
                'mb-2 flex w-full items-center justify-between gap-2.5 rounded-[2px] border px-2.5 py-2 text-left transition-colors cursor-pointer',
                traceEnabled
                  ? 'border-amber-500/55 bg-amber-50/80 text-foreground'
                  : 'border-border bg-background/40 text-foreground hover:bg-accent/60',
              )}
            >
              <span className="flex min-w-0 items-center gap-2">
                <GitBranch
                  className={cn(
                    'h-3.5 w-3.5 shrink-0',
                    traceEnabled ? 'text-amber-700' : 'text-muted-foreground',
                  )}
                />
                <span className="text-xs font-semibold">链路高亮</span>
              </span>
              <span
                aria-hidden
                className={cn(
                  'flex h-4 w-7 shrink-0 items-center rounded-[2px] border px-0.5 transition-colors',
                  traceEnabled
                    ? 'justify-end border-amber-700/50 bg-amber-500'
                    : 'justify-start border-border bg-muted',
                )}
              >
                <span
                  className={cn(
                    'h-2.5 w-2.5 rounded-[1px]',
                    traceEnabled ? 'bg-white' : 'bg-card',
                  )}
                />
              </span>
            </button>
          )}

          {supportsPipes && (
            <button
              type="button"
              role="switch"
              aria-checked={pipeFocus}
              onClick={() => onToggleLayer('pipeFocus')}
              className={cn(
                'mb-2 flex w-full items-start gap-2.5 rounded-[2px] border px-2.5 py-2 text-left transition-colors cursor-pointer',
                pipeFocus
                  ? 'border-sky-600/50 bg-sky-50/80 text-foreground'
                  : 'border-border bg-background/40 text-foreground hover:bg-accent/60',
              )}
            >
              <Eye
                className={cn(
                  'mt-0.5 h-3.5 w-3.5 shrink-0',
                  pipeFocus ? 'text-sky-700' : 'text-muted-foreground',
                )}
              />
              <span className="min-w-0 flex-1">
                <span className="block text-xs font-semibold">管道模式</span>
                <span className="mt-0.5 block text-3xs leading-relaxed text-muted-foreground">
                  淡化其他建筑与传送带，优先显示并选中管道
                </span>
              </span>
              <span
                aria-hidden
                className={cn(
                  'mt-0.5 flex h-4 w-7 shrink-0 items-center rounded-[2px] border px-0.5 transition-colors',
                  pipeFocus
                    ? 'justify-end border-sky-700/50 bg-sky-600'
                    : 'justify-start border-border bg-muted',
                )}
              >
                <span
                  className={cn(
                    'h-2.5 w-2.5 rounded-[1px]',
                    pipeFocus ? 'bg-white' : 'bg-card',
                  )}
                />
              </span>
            </button>
          )}

          <div className="mb-2 grid grid-cols-2 gap-1">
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
