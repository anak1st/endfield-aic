/**
 * 主舞台未加载存档时的启航面板：
 *
 * 保持极简工业终端网格底纹，提供一键继续已有存档、四号谷地蓝图开局与空白地区开局。
 */

import { Archive, FolderPlus, Play, Sparkles } from 'lucide-react';
import { formatWorldClock, useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';

export function GameStageEmpty() {
  const saves = useGameStore((s) => s.saves);
  const savesLoading = useGameStore((s) => s.savesLoading);
  const actionBusy = useGameStore((s) => s.actionBusy);
  const wsStatus = useGameStore((s) => s.wsStatus);

  const openSave = useGameStore((s) => s.openSave);
  const createAndOpenSave = useGameStore((s) => s.createAndOpenSave);
  const setDrawer = useGameStore((s) => s.setDrawer);

  const healthySaves = saves.filter((s) => s.valid);
  const latestSave = healthySaves[0];

  return (
    <div className="flex max-w-md flex-col items-stretch gap-4 rounded-[2px] border border-border bg-card/95 p-6 shadow-md backdrop-blur-xs">
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <span className="h-3.5 w-1 bg-signal ring-1 ring-foreground/20" />
          <span className="font-mono text-xs font-semibold tracking-[0.18em] text-foreground">
            ENDFIELD // AIC
          </span>
        </div>
        <span className="font-mono text-3xs text-muted-foreground">
          {wsStatus === 'connected' ? 'LIVE READY' : 'CONNECTING...'}
        </span>
      </div>

      <p className="text-xs leading-relaxed text-muted-foreground">
        本地多存档实时工业仿真世界。每份存档同时包含四号谷地与武陵两座独立运行的地区，共用统一时钟并支持时间线回档。
      </p>

      {latestSave && (
        <div className="space-y-2 border border-border bg-background/80 p-3">
          <div className="flex items-center justify-between gap-2">
            <div className="min-w-0">
              <div className="font-mono text-3xs uppercase tracking-wider text-muted-foreground">
                CONTINUE // 最近存档
              </div>
              <div className="mt-0.5 truncate text-sm font-semibold text-foreground">
                {latestSave.name}
              </div>
            </div>
            {latestSave.latest && (
              <span className="font-mono shrink-0 text-2xs text-muted-foreground">
                {formatWorldClock(latestSave.latest.world_secs)}
              </span>
            )}
          </div>
          <Button
            size="default"
            variant="default"
            disabled={actionBusy}
            className="h-8 w-full"
            onClick={() => void openSave(latestSave.id)}
          >
            <Play className="h-3.5 w-3.5" />
            <span>继续游玩</span>
          </Button>
        </div>
      )}

      <div className="grid grid-cols-2 gap-2">
        <Button
          size="default"
          variant={latestSave ? 'outline' : 'default'}
          disabled={actionBusy}
          className="h-8"
          onClick={() =>
            void createAndOpenSave({
              name: '四号谷地蓝图开局',
              active_region: 'valley_iv',
              seed: 'blank',
              region_seeds: { valley_iv: 'blueprint', wuling: 'blank' },
              load: true,
              paused: false,
            })
          }
        >
          <Sparkles className="h-3.5 w-3.5" />
          <span>四号谷地蓝图开局</span>
        </Button>

        <Button
          size="default"
          variant="outline"
          disabled={actionBusy}
          className="h-8"
          onClick={() =>
            void createAndOpenSave({
              name: '空白地区开局',
              active_region: 'valley_iv',
              seed: 'blank',
              load: true,
              paused: false,
            })
          }
        >
          <FolderPlus className="h-3.5 w-3.5" />
          <span>空白地区开局</span>
        </Button>
      </div>

      {healthySaves.length > 0 && (
        <button
          type="button"
          onClick={() => setDrawer('saves')}
          className="flex items-center justify-center gap-1.5 border-t border-border pt-3 text-xs text-muted-foreground transition-colors hover:text-foreground cursor-pointer"
        >
          <Archive className="h-3.5 w-3.5" />
          <span>
            管理全部 {saves.length} 份本地存档与历史回档
          </span>
        </button>
      )}
      {savesLoading && healthySaves.length === 0 && (
        <div className="text-center font-mono text-3xs text-muted-foreground">
          SCANNING SAVES...
        </div>
      )}
    </div>
  );
}
