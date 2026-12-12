/**
 * 蓝图画布左下角极简悬浮控制栏（Viewport HUD）。
 *
 * 将原本堆在顶栏的图层与视角按钮收纳为：
 * - 「图层」弹出面板（含 3 组快速视图预设 + 5 项独立图层开关，管道专注即其「管道」预设）；
 * - 「归位 (F)」按钮与视图旋转按钮组（逆时针 Q / 顺时针 E，仅 90° 步进，角度读数在底部状态栏）。
 *
 * 按钮沿用工具栏控件高度与正文字号档位。
 */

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
import { useEffect, useRef, useState } from 'react';
import { Button } from '@/ui/Button';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/ui/Tooltip';
import { cn } from '@/ui/cn';
import { ToolbarDivider } from '@/ui/ToolbarDivider';
import {
  type LayerVisibility,
  useWorkspaceStore,
} from '@/shell/workspaceStore';

interface LayerRowDef {
  key: Exclude<keyof LayerVisibility, 'pipeFocus'>;
  label: string;
  desc: string;
  icon: typeof Layers;
  pipeOnly?: boolean;
}

const LAYER_ROWS: LayerRowDef[] = [
  { key: 'ground', label: '地面建筑与传送带', desc: '地面层实体与带线', icon: Layers },
  {
    key: 'pipe',
    label: '高架管道与暗管',
    desc: '高架管道层与暗管配对',
    icon: Eye,
    pipeOnly: true,
  },
  { key: 'ports', label: '物理端口朝向', desc: '输入/输出口与连通点', icon: Plug },
  { key: 'power', label: '供电覆盖范围', desc: '供电桩 12×12 网格场', icon: Zap },
  {
    key: 'environment',
    label: '气体与明晦投影',
    desc: '气体场与 5×5 投影区',
    icon: Sparkles,
  },
];

export function ViewportHud() {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement | null>(null);

  const availableRegions = useWorkspaceStore((s) => s.availableRegions);
  const activeRegionId = useWorkspaceStore((s) => s.activeRegionId);
  const layers = useWorkspaceStore((s) => s.layers);
  const toggleLayer = useWorkspaceStore((s) => s.toggleLayer);
  const rotateView = useWorkspaceStore((s) => s.rotateView);
  const setLayers = useWorkspaceStore((s) => s.setLayers);
  const requestFit = useWorkspaceStore((s) => s.requestFit);

  const activeRegionSummary = availableRegions.find(
    (r) => r.region === activeRegionId,
  );
  const supportsPipes = activeRegionSummary?.supports_pipes ?? true;

  // 点击浮层外部或按 Esc 时自动收起图层面板
  useEffect(() => {
    if (!open) return;
    const onPointerDown = (e: PointerEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setOpen(false);
    };
    window.addEventListener('pointerdown', onPointerDown);
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('pointerdown', onPointerDown);
      window.removeEventListener('keydown', onKeyDown);
    };
  }, [open]);

  const activeLayerCount = LAYER_ROWS.filter(
    (row) => !(row.pipeOnly && !supportsPipes) && layers[row.key],
  ).length;

  const applyPreset = (preset: 'default' | 'pipe' | 'power') => {
    if (preset === 'default') {
      setLayers({
        ground: true,
        pipe: supportsPipes,
        ports: false,
        power: false,
        environment: false,
        pipeFocus: false,
      });
    } else if (preset === 'pipe') {
      setLayers({
        ground: true,
        pipe: true,
        ports: true,
        power: false,
        environment: false,
        pipeFocus: true,
      });
    } else {
      setLayers({
        ground: true,
        pipe: false,
        ports: false,
        power: true,
        environment: false,
        pipeFocus: false,
      });
    }
  };

  return (
    <div
      ref={rootRef}
      className="pointer-events-none absolute bottom-4 left-4 z-20 flex flex-col items-start gap-2"
    >
      {/* 向上展开的图层浮层卡片 */}
      {open && (
        <div className="pointer-events-auto w-60 rounded-[2px] border border-border bg-card/95 p-3 shadow-md backdrop-blur-xs">
          <div className="mb-2 flex items-center justify-between">
            <span className="font-mono-tech text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
              LAYERS // 显示图层
            </span>
            <span className="font-mono-tech text-3xs text-muted-foreground">
              已开 {activeLayerCount}
            </span>
          </div>

          {/* 快捷预设（3 个等高 h-7 按钮） */}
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

          {/* 独立图层开关清单 */}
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
        </div>
      )}

      {/* 底部极简悬浮操作条（全部统一 h-7 = 28px） */}
      <div className="pointer-events-auto flex items-center gap-2 rounded-[2px] border border-border bg-card/95 px-2 py-1 shadow-sm backdrop-blur-xs">
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              size="default"
              variant={open ? 'default' : 'outline'}
              onClick={() => setOpen((v) => !v)}
            >
              <Layers className="h-3.5 w-3.5" />
              <span>图层</span>
              <span className="font-mono-tech text-3xs opacity-75">
                {activeLayerCount}
              </span>
            </Button>
          </TooltipTrigger>
          <TooltipContent>显示图层与视图预设</TooltipContent>
        </Tooltip>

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
    </div>
  );
}
