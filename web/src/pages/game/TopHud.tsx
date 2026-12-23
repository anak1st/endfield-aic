/**
 * 游戏主舞台顶部悬浮控制条：
 *
 * - 左侧：ESC 菜单按钮 + 地区切换 + 基地自定义下拉；
 * - 中间：实时电网功率；
 * - 右侧：播放控制；设备侧栏展开时移入侧栏顶栏。
 */

import { AlertTriangle, Menu, Zap } from 'lucide-react';
import { useNavigate } from 'react-router';
import { MENU_PATH } from '@/app/routes';
import { REGIONS } from '@/domain/catalog/data';
import { useGameStore } from '@/store/gameStore';
import { ControlGroup } from '@/ui/ControlGroup';
import { Select, type SelectOption } from '@/ui/Select';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';
import { PlaybackControls } from './PlaybackControls';

interface TopHudProps {
  /** 设备侧栏是否已展开（展开时播放控制嵌入侧栏顶栏）。 */
  sidebarOpen?: boolean;
}

export function TopHud({ sidebarOpen = false }: TopHudProps) {
  const navigate = useNavigate();

  const session = useGameStore((s) => s.session);
  const viewRegion = useGameStore((s) => s.viewRegion);
  const viewZone = useGameStore((s) => s.viewZone);

  const selectView = useGameStore((s) => s.selectView);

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
      className={`pointer-events-none absolute inset-x-4 top-2.5 ${Z_LAYER.HUD} grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-start gap-2`}
    >
      {/* 左侧组合：ESC 菜单按钮 + 地区与基地切换 */}
      <div className="pointer-events-auto flex min-w-0 items-center gap-2">
        <button
          type="button"
          onClick={() => navigate(MENU_PATH)}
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
        <ControlGroup className="rounded-[2px] shadow-sm backdrop-blur-xs">
          <div className="flex h-7 items-center gap-0.5 border border-border bg-card/95 px-1">
            {REGIONS.map((reg) => {
              const active = reg.id === viewRegion;
              return (
                <button
                  key={reg.id}
                  type="button"
                  aria-pressed={active}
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
              ariaLabel="选择基地"
              onValueChange={(nextZone) => selectView(viewRegion, nextZone)}
              className="bg-card/95"
            />
          )}
        </ControlGroup>
      </div>

      {/* 中间：实时电网功率独立居中，数字位数变化不再影响右侧播放控制的位置 */}
      <div className="pointer-events-auto justify-self-center">
        <PowerReadout />
      </div>

      {/* 右侧：播放控制在侧栏展开时移入侧栏顶栏 */}
      <div className="pointer-events-auto flex items-center justify-end justify-self-end gap-2">
        {!sidebarOpen && <PlaybackControls />}
      </div>
    </div>
  );
}

/** 实时电网功率读数：始终在顶部控制条中间居中显示。 */
function PowerReadout() {
  const powerGenW = useGameStore((s) => s.powerGenW);
  const powerDemandW = useGameStore((s) => s.powerDemandW);
  const powerOutage = useGameStore((s) => s.powerOutage);

  return (
    <div
      className={cn(
        'flex h-7 min-w-[104px] items-center justify-end gap-1 rounded-[2px] border border-border bg-card/95 px-2 font-mono text-2xs shadow-sm backdrop-blur-xs',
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
        功率 {powerGenW} / {powerDemandW} W
      </span>
    </div>
  );
}
