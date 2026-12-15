/**
 * 游戏开始界面（未加载活跃存档时于 `/` 全屏呈现）：
 *
 * 标题独占上方留白区块，下方左侧为严格等距对齐的主菜单操作列
 * （继续游戏、开始新游戏、存档管理、四项工具入口与结束游戏），右侧留白透气并衬以淡雅图纸线框。
 */

import {
  Archive,
  ArrowUpRight,
  BookOpen,
  Clock,
  Compass,
  FolderPlus,
  Layers,
  Play,
  Power,
  Settings,
} from 'lucide-react';
import { type CSSProperties, useState } from 'react';
import { useNavigate } from 'react-router';
import type { SaveSeedMode } from '@/domain/gameTypes';
import {
  BLUEPRINTS_PATH,
  GALLERY_PATH,
  PLAN_PATH,
  SAVES_PATH,
  SETTINGS_PATH,
} from '@/shell/routes';
import { formatWorldClock, useGameStore } from '@/store/gameStore';
import { useOverlayStore } from '@/store/overlayStore';
import { Button } from '@/ui/Button';
import { Select, type SelectOption } from '@/ui/Select';
import { cn } from '@/ui/cn';

/** 开始界面极简工程网格底纹。 */
const START_GRID_STYLE: CSSProperties = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.045) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.045) 1px, transparent 1px)',
  backgroundSize: '32px 32px',
};

const SEED_OPTIONS: SelectOption[] = [
  { value: 'blueprint', label: '内置蓝图开局' },
  { value: 'blank', label: '空白基地开局' },
];

function formatSavedTime(ms: number): string {
  if (!ms) return '';
  return new Date(ms).toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  });
}

export function GameStartScreen() {
  const navigate = useNavigate();
  const enterFromGame = useOverlayStore((s) => s.enterFromGame);

  const saves = useGameStore((s) => s.saves);
  const savesLoading = useGameStore((s) => s.savesLoading);
  const actionBusy = useGameStore((s) => s.actionBusy);
  const wsStatus = useGameStore((s) => s.wsStatus);

  const openSave = useGameStore((s) => s.openSave);
  const createAndOpenSave = useGameStore((s) => s.createAndOpenSave);
  const quitApp = useGameStore((s) => s.quitApp);

  const [newGameOpen, setNewGameOpen] = useState(false);
  const [newName, setNewName] = useState('');
  const [valleySeed, setValleySeed] = useState<SaveSeedMode>('blueprint');
  const [wulingSeed, setWulingSeed] = useState<SaveSeedMode>('blank');

  const healthySaves = saves.filter((s) => s.valid);
  const latestSave = healthySaves[0] ?? null;

  const go = (path: string) => {
    enterFromGame();
    navigate(path);
  };

  const handleCreateGame = async () => {
    await createAndOpenSave({
      name:
        newName.trim() ||
        (valleySeed === 'blueprint' ? '四号谷地开局' : '空白开局'),
      active_region: 'valley_iv',
      seed: 'blank',
      region_seeds: {
        valley_iv: valleySeed,
        wuling: wulingSeed,
      },
      load: true,
      paused: false,
    });
  };

  return (
    <div
      style={START_GRID_STYLE}
      className="relative flex h-full w-full flex-col overflow-y-auto bg-background"
    >
      {/* 顶部极简状态栏 */}
      <header className="relative z-10 flex h-12 shrink-0 items-center justify-between border-b border-border/70 bg-background/80 px-6 backdrop-blur-xs">
        <div className="flex items-center gap-2.5">
          <span className="h-3.5 w-1 bg-signal ring-1 ring-foreground/20" />
          <span className="font-mono text-xs font-semibold tracking-[0.2em] text-foreground">
            ENDFIELD // AIC
          </span>
        </div>

        <span className="inline-flex items-center gap-1.5 font-mono text-3xs tracking-wider text-muted-foreground">
          <span
            className={cn(
              'h-1.5 w-1.5 rounded-full',
              wsStatus === 'connected'
                ? 'bg-emerald-600'
                : wsStatus === 'superseded'
                  ? 'bg-destructive'
                  : 'bg-amber-500',
            )}
          />
          {wsStatus === 'connected'
            ? 'ONLINE'
            : wsStatus === 'superseded'
              ? 'SUPERSEDED'
              : 'SYNCING'}
        </span>
      </header>

      {/* 中央主区域：上方标题独占整行，下方左侧严格等距主菜单列 */}
      <div className="relative z-10 mx-auto flex w-full max-w-5xl flex-1 flex-col justify-center px-8 py-10">
        {/* 标题区块（独占整行，右侧纯留白） */}
        <div className="mb-8">
          <div className="inline-flex items-center gap-2 font-mono text-3xs tracking-[0.22em] text-muted-foreground">
            <span className="h-1.5 w-1.5 bg-signal" />
            <span>AIC // AUTOMATED INDUSTRY</span>
          </div>
          <h1 className="mt-3 text-4xl font-semibold tracking-tight text-foreground sm:text-5xl">
            终末地集成工业
          </h1>
        </div>

        {/* 左侧主菜单按钮列：所有条目之间严格统一 gap-2.5 */}
        <div className="flex w-full max-w-[460px] flex-col gap-2.5">
          {latestSave && (
            <button
              type="button"
              disabled={actionBusy}
              onClick={() => void openSave(latestSave.id)}
              className="group relative flex w-full items-center justify-between gap-4 border border-foreground bg-foreground px-5 py-4 text-left text-background transition-colors hover:bg-foreground/92 disabled:opacity-55 cursor-pointer"
            >
              <span className="absolute inset-y-0 left-0 w-1 bg-signal" />
              <div className="flex min-w-0 items-center gap-3.5">
                <span className="flex h-10 w-10 shrink-0 items-center justify-center bg-signal text-foreground">
                  <Play className="h-4.5 w-4.5 fill-current" />
                </span>
                <div className="min-w-0">
                  <div className="text-sm font-semibold tracking-wide">
                    继续游戏
                  </div>
                  <div className="mt-0.5 flex flex-wrap items-center gap-x-2 font-mono text-2xs text-background/75">
                    <span className="truncate">{latestSave.name}</span>
                    {latestSave.latest && (
                      <>
                        <span>·</span>
                        <span className="inline-flex items-center gap-1">
                          <Clock className="h-3 w-3" />
                          {formatWorldClock(latestSave.latest.world_secs)}
                        </span>
                      </>
                    )}
                    {latestSave.updated_at_ms > 0 && (
                      <>
                        <span>·</span>
                        <span>{formatSavedTime(latestSave.updated_at_ms)}</span>
                      </>
                    )}
                  </div>
                </div>
              </div>
              <span className="font-mono inline-flex shrink-0 items-center gap-1 text-3xs tracking-[0.16em] text-background/70 transition-colors group-hover:text-signal">
                <span>CONTINUE</span>
                <ArrowUpRight className="h-3.5 w-3.5" />
              </span>
            </button>
          )}

          {/* 开始新游戏 */}
          <div className="border border-border bg-card">
            <button
              type="button"
              disabled={actionBusy}
              onClick={() => setNewGameOpen((v) => !v)}
              className="group relative flex w-full items-center justify-between gap-4 px-5 py-3.5 text-left transition-colors hover:bg-accent/50 cursor-pointer"
            >
              <span
                className={cn(
                  'absolute inset-y-0 left-0 w-[3px] transition-colors',
                  newGameOpen || !latestSave
                    ? 'bg-signal'
                    : 'bg-transparent group-hover:bg-signal',
                )}
              />
              <div className="flex items-center gap-3.5">
                <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-foreground">
                  <FolderPlus className="h-4 w-4" />
                </span>
                <span className="text-sm font-semibold text-foreground">
                  开始新游戏
                </span>
              </div>
              <span className="font-mono text-3xs tracking-[0.16em] text-muted-foreground/75 transition-colors group-hover:text-foreground">
                {newGameOpen ? 'CLOSE' : 'NEW GAME'}
              </span>
            </button>

            {(newGameOpen || (!latestSave && !savesLoading)) && (
              <div className="space-y-3 border-t border-border bg-background/60 p-4">
                <input
                  type="text"
                  value={newName}
                  onChange={(e) => setNewName(e.target.value)}
                  placeholder="存档名称"
                  className="h-8 w-full rounded-[2px] border border-border bg-card px-2.5 text-xs text-foreground placeholder:text-muted-foreground/70 focus:border-foreground/50 focus:outline-none"
                />
                <div className="grid grid-cols-2 gap-3 text-2xs">
                  <div className="space-y-1">
                    <span className="block text-muted-foreground">四号谷地</span>
                    <Select
                      value={valleySeed}
                      options={SEED_OPTIONS}
                      onValueChange={(v) => setValleySeed(v as SaveSeedMode)}
                      className="h-8 w-full"
                    />
                  </div>
                  <div className="space-y-1">
                    <span className="block text-muted-foreground">武陵</span>
                    <Select
                      value={wulingSeed}
                      options={SEED_OPTIONS}
                      onValueChange={(v) => setWulingSeed(v as SaveSeedMode)}
                      className="h-8 w-full"
                    />
                  </div>
                </div>
                <Button
                  size="default"
                  variant="default"
                  disabled={actionBusy}
                  className="h-8 w-full"
                  onClick={() => void handleCreateGame()}
                >
                  <Play className="h-3.5 w-3.5" />
                  <span>开始</span>
                </Button>
              </div>
            )}
          </div>

          {/* 存档管理 */}
          <button
            type="button"
            onClick={() => go(SAVES_PATH)}
            className="group relative flex w-full items-center justify-between gap-4 border border-border bg-card px-5 py-3.5 text-left transition-colors hover:border-foreground cursor-pointer"
          >
            <span className="absolute inset-y-0 left-0 w-[3px] bg-transparent transition-colors group-hover:bg-signal" />
            <div className="flex items-center gap-3.5">
              <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-foreground">
                <Archive className="h-4 w-4" />
              </span>
              <span className="text-sm font-semibold text-foreground">
                存档管理
              </span>
            </div>
            <span className="font-mono inline-flex shrink-0 items-center gap-1 text-3xs tracking-[0.16em] text-muted-foreground/75 transition-colors group-hover:text-foreground">
              <span>ARCHIVE</span>
              <ArrowUpRight className="h-3.5 w-3.5" />
            </span>
          </button>

          {/* 四项工具入口（与上方主按钮齐宽、等距） */}
          <div className="grid grid-cols-4 gap-2.5">
            {[
              {
                path: BLUEPRINTS_PATH,
                label: '蓝图库',
                code: 'BLUEPRINT',
                icon: Layers,
              },
              {
                path: GALLERY_PATH,
                label: '图鉴',
                code: 'DATA',
                icon: BookOpen,
              },
              {
                path: PLAN_PATH,
                label: '配方分析',
                code: 'PLANNER',
                icon: Compass,
              },
              {
                path: SETTINGS_PATH,
                label: '设置',
                code: 'SYSTEM',
                icon: Settings,
              },
            ].map((item) => {
              const Icon = item.icon;
              return (
                <button
                  key={item.path}
                  type="button"
                  onClick={() => go(item.path)}
                  className="group relative flex flex-col justify-between gap-2.5 border border-border bg-card px-3 py-3 text-left transition-colors hover:border-foreground cursor-pointer"
                >
                  <span className="absolute inset-x-0 top-0 h-[2px] bg-transparent transition-colors group-hover:bg-signal" />
                  <div className="flex items-center justify-between">
                    <Icon className="h-4 w-4 text-muted-foreground transition-colors group-hover:text-foreground" />
                    <ArrowUpRight className="h-3.5 w-3.5 text-muted-foreground/60 transition-colors group-hover:text-foreground" />
                  </div>
                  <div>
                    <div className="text-xs font-semibold text-foreground">
                      {item.label}
                    </div>
                    <div className="mt-0.5 font-mono text-3xs tracking-[0.1em] text-muted-foreground/65">
                      {item.code}
                    </div>
                  </div>
                </button>
              );
            })}
          </div>

          {/* 结束游戏 */}
          <button
            type="button"
            disabled={actionBusy}
            onClick={() => void quitApp()}
            className="group relative flex w-full items-center justify-between gap-4 border border-border bg-card px-5 py-3.5 text-left transition-colors hover:border-destructive/70 disabled:opacity-55 cursor-pointer"
          >
            <span className="absolute inset-y-0 left-0 w-[3px] bg-transparent transition-colors group-hover:bg-destructive" />
            <div className="flex items-center gap-3.5">
              <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-muted-foreground transition-colors group-hover:border-destructive/40 group-hover:text-destructive">
                <Power className="h-4 w-4" />
              </span>
              <span className="text-sm font-semibold text-foreground transition-colors group-hover:text-destructive">
                结束游戏
              </span>
            </div>
            <span className="font-mono shrink-0 text-3xs tracking-[0.16em] text-muted-foreground/70 transition-colors group-hover:text-destructive">
              QUIT
            </span>
          </button>
        </div>
      </div>
    </div>
  );
}
