/**
 * 游戏主舞台顶部悬浮控制条：
 *
 * - 左侧：ESC 菜单按钮 + 地区切换 + 基地自定义下拉；
 * - 右侧：实时电网功率置左（数字位数变化时仅向左伸缩，不导致右侧播放控制抖动）+ 暂停/倍速/单步控制。
 */

import {
  AlertTriangle,
  Menu,
  Pause,
  Play,
  SkipForward,
  WifiOff,
  Zap,
} from 'lucide-react';
import { REGIONS } from '@/domain/catalogData';
import { useGameStore } from '@/store/gameStore';
import { useOverlayStore } from '@/store/overlayStore';
import { Button } from '@/ui/Button';
import { Select, type SelectOption } from '@/ui/Select';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

const SPEED_OPTIONS: readonly (1 | 2 | 4)[] = [1, 2, 4];

export function GameTopHud() {
  const openMenu = useOverlayStore((s) => s.openMenu);

  const wsStatus = useGameStore((s) => s.wsStatus);
  const session = useGameStore((s) => s.session);
  const viewRegion = useGameStore((s) => s.viewRegion);
  const viewZone = useGameStore((s) => s.viewZone);
  const paused = useGameStore((s) => s.paused);
  const speed = useGameStore((s) => s.speed);
  const powerGenW = useGameStore((s) => s.powerGenW);
  const powerDemandW = useGameStore((s) => s.powerDemandW);
  const powerOutage = useGameStore((s) => s.powerOutage);

  const selectView = useGameStore((s) => s.selectView);
  const setPlayback = useGameStore((s) => s.setPlayback);
  const stepTicks = useGameStore((s) => s.stepTicks);

  if (!session || !viewRegion || !viewZone) return null;

  const currentRegionSnap = session.regions[viewRegion];
  const currentRegionDef = REGIONS.find((r) => r.id === viewRegion);

  const zoneOptions: SelectOption[] =
    currentRegionSnap?.ordered_zones.map((zoneId) => {
      const baseDef = currentRegionDef?.bases.find((b) => b.zone === zoneId);
      return {
        value: zoneId,
        label: baseDef ? `${baseDef.zone_name} · ${baseDef.name}` : zoneId,
      };
    }) ?? [];

  return (
    <div
      className={`pointer-events-none fixed inset-x-4 top-2.5 ${Z_LAYER.HUD} flex flex-wrap items-center justify-between gap-2`}
    >
      {/* 左侧组合：ESC 菜单按钮 + 地区与基地切换 */}
      <div className="pointer-events-auto flex items-center gap-2">
        <button
          type="button"
          onClick={openMenu}
          title="打开主菜单 (ESC)"
          className="group relative flex h-7 shrink-0 items-center gap-2 rounded-[2px] border border-border bg-card/95 px-2.5 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/60 hover:bg-card cursor-pointer"
        >
          <span className="absolute inset-y-0 left-0 w-[2px] bg-transparent transition-colors group-hover:bg-signal" />
          <Menu className="h-3.5 w-3.5 text-muted-foreground transition-colors group-hover:text-foreground" />
          <span className="font-mono text-2xs font-semibold leading-none tracking-wider">
            ESC
          </span>
          <span aria-hidden className="h-3 w-px bg-border" />
          <span className="text-xs leading-none text-muted-foreground transition-colors group-hover:text-foreground">
            菜单
          </span>
        </button>

        {/* 地区与基地切换：两个控件连成一组，组内两个地区选项仍保持原样式 */}
        <div className="inline-flex items-center rounded-[2px] shadow-sm backdrop-blur-xs">
          <div className="flex h-7 items-center gap-0.5 rounded-l-[2px] rounded-r-none border border-border bg-card/95 px-1">
            {REGIONS.map((reg) => {
              const active = reg.id === viewRegion;
              return (
                <button
                  key={reg.id}
                  type="button"
                  onClick={() => selectView(reg.id)}
                  className={cn(
                    'h-5 rounded-[2px] px-2 text-2xs font-medium transition-colors cursor-pointer',
                    active
                      ? 'bg-primary text-primary-foreground'
                      : 'text-muted-foreground hover:bg-muted hover:text-foreground',
                  )}
                >
                  {reg.name}
                </button>
              );
            })}
          </div>

          {zoneOptions.length > 0 && (
            <Select
              value={viewZone}
              options={zoneOptions}
              onValueChange={(nextZone) => selectView(viewRegion, nextZone)}
              className="-ml-px rounded-l-none rounded-r-[2px] bg-card/95"
            />
          )}
        </div>
      </div>

      {/* 右侧组合：断线提示 + 实时电网功率与播放控制（共用一条接缝） */}
      <div className="pointer-events-auto flex items-center gap-2">
        {wsStatus !== 'connected' && (
          <span className="flex items-center gap-1 font-mono text-3xs text-amber-700">
            <WifiOff className="h-3 w-3" />
            {wsStatus === 'superseded'
              ? '已被接管'
              : wsStatus === 'reconnecting'
                ? '重连中'
                : '连接中'}
          </span>
        )}

        <div className="inline-flex h-7 items-stretch rounded-[2px] shadow-sm backdrop-blur-xs">
          {/* 电网功率读数：位于最左，数字位数变化仅向左伸展，锚定右侧播放按钮不位移 */}
          <div
            className={cn(
              'flex h-7 min-w-[104px] items-center justify-end gap-1 rounded-l-[2px] border border-border bg-card/95 px-2 font-mono text-2xs',
              powerOutage ? 'font-semibold text-destructive' : 'text-foreground',
            )}
            title={powerOutage ? '当前地区功率不足' : '功率：发电 / 耗电'}
          >
            {powerOutage ? (
              <AlertTriangle className="h-3 w-3 shrink-0" />
            ) : (
              <Zap className="h-3 w-3 shrink-0 text-amber-600" />
            )}
            <span>
              功率 {powerGenW} / {powerDemandW}
            </span>
          </div>

          <div className="-ml-px flex h-7 items-center gap-1.5 rounded-r-[2px] border border-border bg-card/95 px-2">
            {/* 暂停 / 继续 */}
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  size="icon"
                  variant={paused ? 'default' : 'ghost'}
                  aria-label={paused ? '继续' : '暂停'}
                  className="h-5 w-5"
                  onClick={() => void setPlayback(!paused)}
                >
                  {paused ? (
                    <Play className="h-3 w-3" />
                  ) : (
                    <Pause className="h-3 w-3" />
                  )}
                </Button>
              </TooltipTrigger>
              <TooltipContent>
                {paused ? '继续 (Space)' : '暂停 (Space)'}
              </TooltipContent>
            </Tooltip>

            {/* 1x / 2x / 4x 倍速 */}
            <div className="flex items-center gap-0.5">
              {SPEED_OPTIONS.map((opt) => (
                <button
                  key={opt}
                  type="button"
                  onClick={() => void setPlayback(false, opt)}
                  className={cn(
                    'h-5 rounded-[2px] px-1.5 font-mono text-3xs font-semibold transition-colors cursor-pointer',
                    !paused && speed === opt
                      ? 'bg-signal text-foreground ring-1 ring-foreground/20'
                      : 'text-muted-foreground hover:bg-muted hover:text-foreground',
                  )}
                >
                  {opt}x
                </button>
              ))}
            </div>

            {/* 单步 +1 拍 */}
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  size="icon"
                  variant="ghost"
                  aria-label="单步推进"
                  className="h-5 w-5"
                  onClick={() => void stepTicks(1)}
                >
                  <SkipForward className="h-3 w-3" />
                </Button>
              </TooltipTrigger>
              <TooltipContent>单步推进 0.5 秒</TooltipContent>
            </Tooltip>
          </div>
        </div>
      </div>
    </div>
  );
}
