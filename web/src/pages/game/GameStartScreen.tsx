/**
 * 开始界面（首页 `/` 的独立路由页面）：
 *
 * 标题独占上方留白区块，下方左侧为严格等距对齐的主菜单操作列
 * （继续游戏、开始新游戏、存档管理、四项工具入口与结束游戏），右侧衬以克制的抽象几何图形。
 */

import {
  AlertTriangle,
  Archive,
  ArrowUpRight,
  BookOpen,
  Compass,
  FolderPlus,
  Layers,
  Play,
  Power,
  RefreshCw,
  Settings,
} from 'lucide-react';
import { type CSSProperties, useState } from 'react';
import { useNavigate } from 'react-router';
import { resolveSaveListStatus } from '@/domain/game/saveList';
import {
  NewGameDialog,
  type NewGameDraft,
} from '@/pages/game/NewGameDialog';
import { StartScreenArtwork } from '@/pages/game/StartScreenArtwork';
import {
  BLUEPRINTS_PATH,
  GAME_PATH,
  GALLERY_PATH,
  PLAN_PATH,
  SAVES_PATH,
  SETTINGS_PATH,
} from '@/app/routes';
import { useGameStore } from '@/store/gameStore';
import { useOverlayStore } from '@/store/overlayStore';
import { cn } from '@/ui/cn';

/** 开始界面极简工程网格底纹。 */
const START_GRID_STYLE: CSSProperties = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.045) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.045) 1px, transparent 1px)',
  backgroundSize: '32px 32px',
};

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
  const enterFromHome = useOverlayStore((s) => s.enterFromHome);

  const saves = useGameStore((s) => s.saves);
  const savesLoading = useGameStore((s) => s.savesLoading);
  const savesError = useGameStore((s) => s.savesError);
  const actionBusy = useGameStore((s) => s.actionBusy);
  const actionError = useGameStore((s) => s.actionError);

  const refreshSaves = useGameStore((s) => s.refreshSaves);
  const openSave = useGameStore((s) => s.openSave);
  const createAndOpenSave = useGameStore((s) => s.createAndOpenSave);
  const quitApp = useGameStore((s) => s.quitApp);
  const canQuitApp = useGameStore((s) => s.canQuitApp);
  const clearActionError = useGameStore((s) => s.clearActionError);

  const [newGameOpen, setNewGameOpen] = useState(false);

  const quitAvailable = canQuitApp === true && !actionBusy;
  const healthySaves = saves.filter((s) => s.valid);
  const latestSave = healthySaves[0] ?? null;
  const listStatus = resolveSaveListStatus({
    loading: savesLoading,
    error: savesError,
    count: saves.length,
  });
  const continueHint =
    listStatus === 'loading'
      ? '正在读取存档…'
      : listStatus === 'error'
        ? '存档列表读取失败'
        : listStatus === 'empty'
          ? '暂无可用存档'
          : '存档文件已损坏，无法继续';

  const go = (path: string) => {
    enterFromHome();
    navigate(path);
  };

  const handleCreateGame = async (draft: NewGameDraft) => {
    const ok = await createAndOpenSave({
      name:
        draft.name.trim() ||
        (draft.valleySeed === 'blueprint' ? '四号谷地开局' : '空白开局'),
      active_region: 'valley_iv',
      seed: 'blank',
      region_seeds: {
        valley_iv: draft.valleySeed,
        wuling: draft.wulingSeed,
      },
      load: true,
      paused: false,
    });
    if (ok) navigate(GAME_PATH);
  };

  const handleContinue = async (saveId: string) => {
    const ok = await openSave(saveId);
    if (ok) navigate(GAME_PATH);
  };

  const openNewGameDialog = () => {
    clearActionError();
    setNewGameOpen(true);
  };

  const closeNewGameDialog = () => {
    setNewGameOpen(false);
    clearActionError();
  };

  return (
    <div
      style={START_GRID_STYLE}
      className="relative flex h-full w-full flex-col overflow-y-auto bg-background"
    >
      {/* 中央主区域：左侧主菜单与右侧几何图形共用同一行上下边界 */}
      <div className="relative z-10 mx-auto grid w-full max-w-6xl flex-1 content-center items-stretch gap-x-12 gap-y-8 px-8 py-8 lg:grid-cols-[minmax(0,460px)_minmax(0,1fr)]">
        <section className="flex min-h-[500px] w-full max-w-[460px] flex-col justify-center">
          {/* 标题区块 */}
          <div className="mb-8">
            <div className="inline-flex items-center gap-2 font-mono text-3xs tracking-[0.22em] text-muted-foreground">
              <span className="h-1.5 w-1.5 bg-signal" />
              <span>ENDFIELD AIC</span>
            </div>
            <h1 className="mt-3 text-4xl font-semibold tracking-tight text-foreground sm:text-5xl">
              终末地集成工业
            </h1>
          </div>

          {/* 左侧主菜单按钮列：所有条目之间严格统一 gap-2.5 */}
          <div className="flex w-full max-w-[460px] flex-col gap-2.5">
            {/* 读取失败时在原「继续游戏」槽位内替换内容，不增加菜单高度 */}
            {savesError !== null ? (
              <div
                role="alert"
                className="relative flex w-full items-center justify-between gap-3 border border-destructive/40 bg-destructive/5 px-5 py-4 text-left"
              >
                <span className="absolute inset-y-0 left-0 w-1 bg-destructive" />
                <div className="flex min-w-0 items-center gap-3.5">
                  <span className="flex h-10 w-10 shrink-0 items-center justify-center border border-destructive/30 bg-background text-destructive">
                    <AlertTriangle className="h-4.5 w-4.5" />
                  </span>
                  <div className="min-w-0">
                    <div className="text-sm font-semibold tracking-wide text-destructive">
                      存档列表读取失败
                    </div>
                    <div className="mt-0.5 min-w-0 font-mono text-2xs text-destructive/80">
                      <span className="block truncate" title={savesError}>
                        {savesError}
                      </span>
                    </div>
                  </div>
                </div>
                <div className="flex shrink-0 items-center gap-1.5">
                  <button
                    type="button"
                    disabled={savesLoading}
                    onClick={() => void refreshSaves()}
                    className="inline-flex items-center gap-1 border border-destructive/40 bg-card px-2 py-1 text-2xs font-medium text-destructive transition-colors hover:bg-destructive/10 disabled:cursor-not-allowed disabled:opacity-45 cursor-pointer"
                  >
                    <RefreshCw
                      className={cn(
                        'h-3 w-3',
                        savesLoading && 'animate-spin',
                      )}
                    />
                    <span>重试</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => go(SAVES_PATH)}
                    className="inline-flex items-center gap-1 border border-border bg-card px-2 py-1 text-2xs font-medium text-foreground transition-colors hover:border-foreground cursor-pointer"
                  >
                    <span>查看存档页</span>
                    <ArrowUpRight className="h-3 w-3" />
                  </button>
                </div>
              </div>
            ) : (
              <button
                type="button"
                disabled={!latestSave || actionBusy}
                onClick={() => {
                  if (latestSave) void handleContinue(latestSave.id);
                }}
                className={cn(
                  'group relative flex w-full items-center justify-between gap-4 px-5 py-4 text-left transition-colors',
                  latestSave
                    ? 'border border-foreground bg-foreground text-background hover:border-signal hover:bg-foreground/88 disabled:cursor-not-allowed disabled:opacity-55 cursor-pointer'
                    : 'border border-border bg-card text-muted-foreground cursor-not-allowed',
                )}
              >
                <span
                  className={cn(
                    'absolute inset-y-0 left-0 w-1',
                    latestSave ? 'bg-signal' : 'bg-transparent',
                  )}
                />
                <div className="flex min-w-0 items-center gap-3.5">
                  <span
                    className={cn(
                      'flex h-10 w-10 shrink-0 items-center justify-center',
                      latestSave
                        ? 'bg-signal text-foreground'
                        : 'border border-border bg-background text-muted-foreground',
                    )}
                  >
                    <Play className="h-4.5 w-4.5 fill-current" />
                  </span>
                  <div className="min-w-0">
                    <div
                      className={cn(
                        'text-sm font-semibold tracking-wide',
                        !latestSave && 'text-muted-foreground',
                      )}
                    >
                      继续游戏
                    </div>
                    <div
                      className={cn(
                        'mt-0.5 flex min-w-0 flex-nowrap items-center gap-x-2 overflow-hidden font-mono text-2xs',
                        latestSave
                          ? 'text-background/75'
                          : 'text-muted-foreground/70',
                      )}
                    >
                      {latestSave ? (
                        <>
                          <span className="min-w-0 truncate">
                            {latestSave.name}
                          </span>
                          {latestSave.updated_at_ms > 0 && (
                            <>
                              <span className="shrink-0">·</span>
                              <span className="shrink-0">
                                {formatSavedTime(latestSave.updated_at_ms)}
                              </span>
                            </>
                          )}
                        </>
                      ) : (
                        <span className="truncate">{continueHint}</span>
                      )}
                    </div>
                  </div>
                </div>
                <span
                  className={cn(
                    'font-mono inline-flex shrink-0 items-center gap-1 text-3xs tracking-[0.16em] transition-colors',
                    latestSave
                      ? 'text-background/70 group-hover:text-signal'
                      : 'text-muted-foreground/60',
                  )}
                >
                  <span>CONTINUE</span>
                  <ArrowUpRight className="h-3.5 w-3.5" />
                </span>
              </button>
            )}

            {/* 开始新游戏 */}
            <button
              type="button"
              disabled={actionBusy}
              onClick={openNewGameDialog}
              className="group relative flex w-full items-center justify-between gap-4 border border-border bg-card px-5 py-3.5 text-left transition-colors hover:bg-accent/50 disabled:opacity-55 cursor-pointer"
            >
              <span
                className={cn(
                  'absolute inset-y-0 left-0 w-[3px] transition-colors',
                  !latestSave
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
                NEW GAME
              </span>
            </button>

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
              disabled={!quitAvailable}
              onClick={() => void quitApp()}
              className={cn(
                'group relative flex w-full items-center justify-between gap-4 border border-border bg-card px-5 py-3.5 text-left transition-colors disabled:cursor-not-allowed disabled:opacity-45',
                quitAvailable && 'cursor-pointer hover:border-destructive/70',
              )}
            >
              <span
                className={cn(
                  'absolute inset-y-0 left-0 w-[3px] bg-transparent transition-colors',
                  quitAvailable && 'group-hover:bg-destructive',
                )}
              />
              <div className="flex items-center gap-3.5">
                <span
                  className={cn(
                    'flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-muted-foreground transition-colors',
                    quitAvailable &&
                      'group-hover:border-destructive/40 group-hover:text-destructive',
                  )}
                >
                  <Power className="h-4 w-4" />
                </span>
                <span
                  className={cn(
                    'text-sm font-semibold transition-colors',
                    quitAvailable
                      ? 'text-foreground group-hover:text-destructive'
                      : 'text-muted-foreground',
                  )}
                >
                  结束游戏
                </span>
              </div>
              <span
                className={cn(
                  'font-mono shrink-0 text-3xs tracking-[0.16em] transition-colors',
                  quitAvailable
                    ? 'text-muted-foreground/70 group-hover:text-destructive'
                    : 'text-muted-foreground/45',
                )}
              >
                QUIT
              </span>
            </button>
          </div>
        </section>

        <StartScreenArtwork />
      </div>

      {newGameOpen && (
        <NewGameDialog
          busy={actionBusy}
          error={actionError}
          onClose={closeNewGameDialog}
          onCreate={handleCreateGame}
        />
      )}
    </div>
  );
}
