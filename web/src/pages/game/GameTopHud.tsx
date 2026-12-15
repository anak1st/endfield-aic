/**
 * 游戏主舞台顶部悬浮控制条（紧邻左上角 ESC 菜单按钮右侧）：
 *
 * 承载存档名与一键保存、地区与基地切换、统一世界时钟、暂停/倍速/单步控制及实时电网功率。
 */

import {
  AlertTriangle,
  Archive,
  Clock,
  Pause,
  Play,
  Save,
  SkipForward,
  WifiOff,
  Zap,
} from 'lucide-react';
import { REGIONS } from '@/domain/catalogData';
import { formatWorldClock, useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { ToolbarDivider } from '@/ui/ToolbarDivider';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

const SPEED_OPTIONS: readonly (1 | 2 | 4)[] = [1, 2, 4];

export function GameTopHud() {
  const wsStatus = useGameStore((s) => s.wsStatus);
  const session = useGameStore((s) => s.session);
  const viewRegion = useGameStore((s) => s.viewRegion);
  const viewZone = useGameStore((s) => s.viewZone);
  const worldSecs = useGameStore((s) => s.worldSecs);
  const paused = useGameStore((s) => s.paused);
  const speed = useGameStore((s) => s.speed);
  const dirty = useGameStore((s) => s.dirty);
  const powerGenW = useGameStore((s) => s.powerGenW);
  const powerDemandW = useGameStore((s) => s.powerDemandW);
  const powerOutage = useGameStore((s) => s.powerOutage);
  const actionBusy = useGameStore((s) => s.actionBusy);

  const selectView = useGameStore((s) => s.selectView);
  const setPlayback = useGameStore((s) => s.setPlayback);
  const stepTicks = useGameStore((s) => s.stepTicks);
  const saveCurrent = useGameStore((s) => s.saveCurrent);
  const toggleDrawer = useGameStore((s) => s.toggleDrawer);

  if (!session || !viewRegion || !viewZone) return null;

  const currentRegionSnap = session.regions[viewRegion];
  const currentRegionDef = REGIONS.find((r) => r.id === viewRegion);

  return (
    <div
      className={`pointer-events-none fixed left-[118px] right-4 top-2.5 ${Z_LAYER.HUD} flex flex-wrap items-center justify-between gap-2`}
    >
      {/* 左侧组合：存档名 + 地区/基地切换 */}
      <div className="pointer-events-auto flex h-7 items-center gap-1.5 rounded-[2px] border border-border bg-card/95 px-2 shadow-sm backdrop-blur-xs">
        <button
          type="button"
          onClick={() => toggleDrawer('saves')}
          title="打开多存档与时间线回档"
          className="flex items-center gap-1.5 text-xs font-medium text-foreground transition-colors hover:text-foreground/75 cursor-pointer"
        >
          <Archive className="h-3.5 w-3.5 text-muted-foreground" />
          <span className="max-w-[140px] truncate">{session.save_name}</span>
          {dirty && (
            <span
              title="有未保存进度"
              className="h-1.5 w-1.5 rounded-full bg-signal ring-1 ring-foreground/30"
            />
          )}
        </button>

        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              size="icon"
              variant="ghost"
              disabled={actionBusy}
              aria-label="保存当前进度"
              className="h-5 w-5"
              onClick={() => void saveCurrent()}
            >
              <Save className="h-3 w-3" />
            </Button>
          </TooltipTrigger>
          <TooltipContent>保存新时间线快照</TooltipContent>
        </Tooltip>

        <ToolbarDivider />

        {/* 地区切换（四号谷地 / 武陵） */}
        <div className="flex items-center gap-0.5">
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

        {/* 基地选择 */}
        {currentRegionSnap && currentRegionSnap.ordered_zones.length > 0 && (
          <>
            <ToolbarDivider />
            <select
              aria-label="切换基地"
              value={viewZone}
              onChange={(e) => selectView(viewRegion, e.target.value)}
              className="h-5 rounded-[2px] bg-transparent pr-1 text-2xs font-medium text-foreground focus:outline-none cursor-pointer"
            >
              {currentRegionSnap.ordered_zones.map((zoneId) => {
                const baseDef = currentRegionDef?.bases.find(
                  (b) => b.zone === zoneId,
                );
                const label = baseDef
                  ? `${baseDef.zone_name} · ${baseDef.name}`
                  : zoneId;
                return (
                  <option key={zoneId} value={zoneId}>
                    {label}
                  </option>
                );
              })}
            </select>
          </>
        )}
      </div>

      {/* 右侧组合：世界时钟 + 播放控制 + 电网功率 + 断线指示 */}
      <div className="pointer-events-auto flex h-7 items-center gap-1.5 rounded-[2px] border border-border bg-card/95 px-2 shadow-sm backdrop-blur-xs">
        {/* 世界时钟 */}
        <div className="flex items-center gap-1 font-mono text-2xs text-foreground">
          <Clock className="h-3 w-3 text-muted-foreground" />
          <span>{formatWorldClock(worldSecs)}</span>
        </div>

        <ToolbarDivider />

        {/* 暂停 / 继续 */}
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              size="icon"
              variant={paused ? 'default' : 'ghost'}
              aria-label={paused ? '继续仿真' : '暂停仿真'}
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
          <TooltipContent>{paused ? '继续 (Space)' : '暂停 (Space)'}</TooltipContent>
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
              aria-label="单步推进 1 拍"
              className="h-5 w-5"
              onClick={() => void stepTicks(1)}
            >
              <SkipForward className="h-3 w-3" />
            </Button>
          </TooltipTrigger>
          <TooltipContent>单步推进 1 拍 (0.5s)</TooltipContent>
        </Tooltip>

        <ToolbarDivider />

        {/* 电网功率读数 */}
        <div
          className={cn(
            'flex items-center gap-1 font-mono text-2xs',
            powerOutage ? 'font-semibold text-destructive' : 'text-foreground',
          )}
          title={
            powerOutage
              ? '当前地区发电不足，处于断电停机状态'
              : '当前地区实时发电 / 额定耗电'
          }
        >
          {powerOutage ? (
            <AlertTriangle className="h-3 w-3 shrink-0" />
          ) : (
            <Zap className="h-3 w-3 shrink-0 text-amber-600" />
          )}
          <span>
            {powerGenW} / {powerDemandW} W
          </span>
        </div>

        {wsStatus !== 'connected' && (
          <>
            <ToolbarDivider />
            <span className="flex items-center gap-1 font-mono text-3xs text-amber-700">
              <WifiOff className="h-3 w-3" />
              {wsStatus === 'reconnecting' ? '重连中' : '连接中'}
            </span>
          </>
        )}
      </div>
    </div>
  );
}
