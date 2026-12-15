/**
 * ESC 全屏主菜单：基于 Radix Dialog 实现焦点管理，工业机能磁贴框格布局。
 *
 * 仅在游戏进行中呼出，五张主磁贴各具专属极简线框图形与大写英文编号点缀，
 * 底部对称提供刷新本地蓝图与返回开始界面；后端仿真持续运行。
 */

import { Dialog } from 'radix-ui';
import {
  Archive,
  ArrowUpRight,
  BookOpen,
  Compass,
  Layers,
  LogOut,
  Power,
  RefreshCw,
  Save,
  Settings,
} from 'lucide-react';
import { type CSSProperties, useState } from 'react';
import { useNavigate } from 'react-router';
import { buildingIconUrl, itemIconUrl } from '@/domain/catalog';
import { BUILDING_MAP, ITEM_MAP } from '@/domain/catalogData';
import { ASSET_STAGE_STYLE } from '@/pages/gallery/AssetImage';
import {
  ArchiveTimelineDecor,
  BLUEPRINT_GRID_DECOR_STYLE,
  BlueprintSchematicDecor,
  PlannerFlowDecor,
  SettingsDialDecor,
} from '@/shell/MenuTileArt';
import {
  BLUEPRINTS_PATH,
  GALLERY_PATH,
  GAME_PATH,
  PLAN_PATH,
  SAVES_PATH,
  SETTINGS_PATH,
} from '@/shell/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useGameStore } from '@/store/gameStore';
import { useOverlayStore } from '@/store/overlayStore';
import { PageHeader } from '@/ui/PageHeader';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';

/** 图鉴磁贴中段展示的代表性设备与物品图标。 */
const GALLERY_SHOWCASE = [
  { kind: 'building' as const, id: 'forge_of_the_sky' },
  { kind: 'building' as const, id: 'reactor_crucible' },
  { kind: 'item' as const, id: 'xiranite' },
  { kind: 'item' as const, id: 'battery_wuling_hc' },
];

function tileDelay(ms: number): CSSProperties {
  return { '--tile-delay': `${ms}ms` } as CSSProperties;
}

export function MainMenuOverlay() {
  const open = useOverlayStore((s) => s.menuOpen);
  const closeMenu = useOverlayStore((s) => s.closeMenu);
  const enterFromMenu = useOverlayStore((s) => s.enterFromMenu);

  const session = useGameStore((s) => s.session);
  const dirty = useGameStore((s) => s.dirty);
  const actionBusy = useGameStore((s) => s.actionBusy);
  const actionError = useGameStore((s) => s.actionError);
  const clearActionError = useGameStore((s) => s.clearActionError);
  const saveCurrent = useGameStore((s) => s.saveCurrent);
  const exitSession = useGameStore((s) => s.exitSession);
  const quitApp = useGameStore((s) => s.quitApp);

  const loading = useBlueprintStore((s) => s.listLoading);
  const listError = useBlueprintStore((s) => s.listError);
  const loadBlueprints = useBlueprintStore((s) => s.loadBlueprints);
  const [reloadStatus, setReloadStatus] = useState<'idle' | 'ok' | 'err'>(
    'idle',
  );
  const [confirmAction, setConfirmAction] = useState<
    'exit_to_start' | 'quit_app' | null
  >(null);
  const navigate = useNavigate();

  const go = (path: string) => {
    enterFromMenu();
    navigate(path);
  };

  const handleReload = async () => {
    const ok = await loadBlueprints(true);
    setReloadStatus(ok ? 'ok' : 'err');
  };

  const openConfirm = (kind: 'exit_to_start' | 'quit_app') => {
    clearActionError();
    setConfirmAction(kind);
  };

  const handleExitToStartClick = async () => {
    if (dirty) {
      openConfirm('exit_to_start');
      return;
    }
    const ok = await exitSession();
    if (ok) {
      closeMenu();
      navigate(GAME_PATH);
    } else {
      setConfirmAction('exit_to_start');
    }
  };

  const handleConfirmAction = async (saveFirst: boolean) => {
    if (!confirmAction) return;
    if (confirmAction === 'exit_to_start') {
      if (saveFirst && session) {
        const saved = await saveCurrent();
        if (!saved) return;
      }
      const exited = await exitSession();
      if (exited) {
        setConfirmAction(null);
        closeMenu();
        navigate(GAME_PATH);
      }
      return;
    }

    const ok = await quitApp({ saveFirst });
    if (ok) {
      setConfirmAction(null);
      closeMenu();
    }
  };

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) closeMenu();
      }}
    >
      <Dialog.Portal>
        <Dialog.Content
          aria-describedby={undefined}
          className={`fixed inset-0 ${Z_LAYER.MAIN_MENU} aic-menu-in flex flex-col bg-background/94 backdrop-blur-sm focus-visible:outline-none`}
        >
          <Dialog.Title className="sr-only">主菜单</Dialog.Title>

          <PageHeader
            backLabel="返回游戏"
            backTitle="返回游戏 (ESC)"
            onBack={closeMenu}
            title="主菜单"
            subtitle="SYSTEM MENU"
            actions={
              <span className="font-mono inline-flex h-7 items-center border border-border bg-background px-2.5 text-3xs tracking-wider text-muted-foreground">
                ESC
              </span>
            }
          />

          <div className="flex min-h-0 flex-1 items-center justify-center overflow-y-auto py-8">
            <nav
              aria-label="主菜单功能磁贴"
              className="mx-auto w-full max-w-5xl px-6"
            >
              <div className="grid grid-cols-12 gap-3.5 md:grid-rows-[176px_176px]">
                {/* 01 左侧跨两行旗舰磁贴：图鉴 */}
                <button
                  type="button"
                  onClick={() => go(GALLERY_PATH)}
                  style={tileDelay(20)}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between overflow-hidden border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-4 md:row-span-2 cursor-pointer"
                >
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-signal/85 transition-colors group-hover:bg-signal" />
                  <div className="flex items-start justify-between gap-2">
                    <span className="flex h-10 w-10 items-center justify-center bg-foreground text-background transition-transform duration-200 group-hover:scale-[1.04]">
                      <BookOpen className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-[0.14em] text-muted-foreground/80 transition-colors group-hover:text-foreground">
                      <span>01 / ENCYCLOPEDIA</span>
                      <ArrowUpRight className="h-3.5 w-3.5 transition-transform duration-200 group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
                    </span>
                  </div>

                  {/* 代表性设备与物品实物微展柜 */}
                  <div className="my-4 grid grid-cols-4 gap-2">
                    {GALLERY_SHOWCASE.map((entry) => {
                      const src =
                        entry.kind === 'building'
                          ? buildingIconUrl(entry.id)
                          : itemIconUrl(entry.id);
                      const label =
                        entry.kind === 'building'
                          ? (BUILDING_MAP.get(entry.id)?.name ?? entry.id)
                          : (ITEM_MAP.get(entry.id)?.name ?? entry.id);
                      return (
                        <div
                          key={`${entry.kind}:${entry.id}`}
                          style={ASSET_STAGE_STYLE}
                          className="flex aspect-square items-center justify-center p-2"
                        >
                          <img
                            src={src}
                            alt={label}
                            draggable={false}
                            className="h-full w-full object-contain transition-transform duration-200 group-hover:scale-105"
                          />
                        </div>
                      );
                    })}
                  </div>

                  <div className="flex items-end justify-between gap-2 border-t border-border/70 pt-3.5">
                    <div>
                      <div className="text-base font-semibold tracking-tight text-foreground">
                        图鉴
                      </div>
                      <p className="mt-1 text-xs text-muted-foreground">
                        设备、物品与配方资料
                      </p>
                    </div>
                    <span className="font-mono text-3xs tracking-widest text-muted-foreground/50">
                      DATA
                    </span>
                  </div>
                </button>

                {/* 02 中上磁贴：存档管理 */}
                <button
                  type="button"
                  onClick={() => go(SAVES_PATH)}
                  style={tileDelay(45)}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between overflow-hidden border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-4 cursor-pointer"
                >
                  <ArchiveTimelineDecor />
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="relative flex items-start justify-between gap-2">
                    <span className="flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/60">
                      <Archive className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-[0.14em] text-muted-foreground/80 transition-colors group-hover:text-foreground">
                      <span>02 / ARCHIVE</span>
                      <ArrowUpRight className="h-3.5 w-3.5 transition-transform duration-200 group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
                    </span>
                  </div>

                  <div className="relative mt-auto">
                    <div className="text-base font-semibold tracking-tight text-foreground">
                      存档管理
                    </div>
                    <p className="mt-1 text-xs text-muted-foreground">
                      保存进度与加载历史存档
                    </p>
                  </div>
                </button>

                {/* 03 右上磁贴：蓝图库 */}
                <button
                  type="button"
                  onClick={() => go(BLUEPRINTS_PATH)}
                  style={tileDelay(70)}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between overflow-hidden border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-4 cursor-pointer"
                >
                  <span
                    aria-hidden
                    style={BLUEPRINT_GRID_DECOR_STYLE}
                    className="pointer-events-none absolute inset-0"
                  />
                  <BlueprintSchematicDecor />
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="relative flex items-start justify-between gap-2">
                    <span className="flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/60">
                      <Layers className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-[0.14em] text-muted-foreground/80 transition-colors group-hover:text-foreground">
                      <span>03 / BLUEPRINT</span>
                      <ArrowUpRight className="h-3.5 w-3.5 transition-transform duration-200 group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
                    </span>
                  </div>

                  <div className="relative mt-auto">
                    <div className="text-base font-semibold tracking-tight text-foreground">
                      蓝图库
                    </div>
                    <p className="mt-1 text-xs text-muted-foreground">
                      浏览内置与自建蓝图
                    </p>
                  </div>
                </button>

                {/* 04 中下磁贴：配方分析 */}
                <button
                  type="button"
                  onClick={() => go(PLAN_PATH)}
                  style={tileDelay(95)}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between overflow-hidden border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-4 cursor-pointer"
                >
                  <PlannerFlowDecor />
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="relative flex items-start justify-between gap-2">
                    <span className="flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/60">
                      <Compass className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-[0.14em] text-muted-foreground/80 transition-colors group-hover:text-foreground">
                      <span>04 / PLANNER</span>
                      <ArrowUpRight className="h-3.5 w-3.5 transition-transform duration-200 group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
                    </span>
                  </div>

                  <div className="relative mt-auto">
                    <div className="text-base font-semibold tracking-tight text-foreground">
                      配方分析
                    </div>
                    <p className="mt-1 text-xs text-muted-foreground">
                      产速配平与设备需求求解
                    </p>
                  </div>
                </button>

                {/* 05 右下磁贴：设置 */}
                <button
                  type="button"
                  onClick={() => go(SETTINGS_PATH)}
                  style={tileDelay(120)}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between overflow-hidden border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-4 cursor-pointer"
                >
                  <SettingsDialDecor />
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="relative flex items-start justify-between gap-2">
                    <span className="flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/60">
                      <Settings className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-[0.14em] text-muted-foreground/80 transition-colors group-hover:text-foreground">
                      <span>05 / SYSTEM</span>
                      <ArrowUpRight className="h-3.5 w-3.5 transition-transform duration-200 group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
                    </span>
                  </div>

                  <div className="relative mt-auto">
                    <div className="text-base font-semibold tracking-tight text-foreground">
                      设置
                    </div>
                    <p className="mt-1 text-xs text-muted-foreground">
                      数据与系统选项
                    </p>
                  </div>
                </button>
              </div>

              {/* 底部对称操作条：刷新本地蓝图 / 返回开始界面 / 结束游戏 */}
              <div className="mt-3.5 grid grid-cols-12 gap-3.5">
                <button
                  type="button"
                  disabled={loading}
                  onClick={() => void handleReload()}
                  style={tileDelay(145)}
                  className="aic-tile-in group relative col-span-12 flex items-center justify-between gap-3 border border-border bg-card px-5 py-3.5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground disabled:opacity-55 md:col-span-4 cursor-pointer"
                >
                  <span className="absolute inset-y-0 left-0 w-[3px] bg-transparent transition-colors group-hover:bg-signal" />
                  <div className="flex min-w-0 items-center gap-3">
                    <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/60">
                      <RefreshCw
                        className={`h-4 w-4 ${loading ? 'animate-spin' : ''}`}
                      />
                    </span>
                    <div className="min-w-0">
                      <div className="truncate text-xs font-semibold text-foreground">
                        {loading ? '正在刷新蓝图…' : '刷新本地蓝图'}
                      </div>
                      {reloadStatus !== 'idle' && (
                        <div
                          className={`mt-0.5 truncate text-3xs ${
                            reloadStatus === 'err'
                              ? 'text-destructive'
                              : 'text-muted-foreground'
                          }`}
                        >
                          {reloadStatus === 'err'
                            ? (listError ?? '刷新失败')
                            : '已刷新'}
                        </div>
                      )}
                    </div>
                  </div>
                  <span className="font-mono shrink-0 text-3xs tracking-[0.16em] text-muted-foreground/70 transition-colors group-hover:text-foreground">
                    RELOAD
                  </span>
                </button>

                <button
                  type="button"
                  disabled={!session || actionBusy}
                  onClick={() => void handleExitToStartClick()}
                  style={tileDelay(165)}
                  className="aic-tile-in group relative col-span-12 flex items-center justify-between gap-3 border border-border bg-card px-5 py-3.5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground disabled:opacity-55 md:col-span-4 cursor-pointer"
                >
                  <span className="absolute inset-y-0 left-0 w-[3px] bg-transparent transition-colors group-hover:bg-signal" />
                  <div className="flex min-w-0 items-center gap-3">
                    <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/60">
                      <LogOut className="h-4 w-4" />
                    </span>
                    <span className="truncate text-xs font-semibold text-foreground">
                      返回开始界面
                    </span>
                  </div>
                  <span className="font-mono shrink-0 text-3xs tracking-[0.16em] text-muted-foreground/70 transition-colors group-hover:text-foreground">
                    TITLE
                  </span>
                </button>

                <button
                  type="button"
                  disabled={actionBusy}
                  onClick={() => openConfirm('quit_app')}
                  style={tileDelay(185)}
                  className="aic-tile-in group relative col-span-12 flex items-center justify-between gap-3 border border-border bg-card px-5 py-3.5 text-left transition-colors hover:border-destructive/70 focus-visible:outline-none focus-visible:border-destructive disabled:opacity-55 md:col-span-4 cursor-pointer"
                >
                  <span className="absolute inset-y-0 left-0 w-[3px] bg-transparent transition-colors group-hover:bg-destructive" />
                  <div className="flex min-w-0 items-center gap-3">
                    <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-muted-foreground transition-colors group-hover:border-destructive/40 group-hover:text-destructive">
                      <Power className="h-4 w-4" />
                    </span>
                    <span className="truncate text-xs font-semibold text-foreground transition-colors group-hover:text-destructive">
                      结束游戏
                    </span>
                  </div>
                  <span className="font-mono shrink-0 text-3xs tracking-[0.16em] text-muted-foreground/70 transition-colors group-hover:text-destructive">
                    QUIT
                  </span>
                </button>
              </div>
            </nav>
          </div>

          {/* 返回开始界面 / 结束游戏二次确认弹窗（保存失败时留在弹窗内展示错误） */}
          <Dialog.Root
            open={confirmAction !== null}
            onOpenChange={(next) => {
              if (!next && !actionBusy) {
                clearActionError();
                setConfirmAction(null);
              }
            }}
          >
            <Dialog.Portal>
              <Dialog.Overlay
                className={`fixed inset-0 ${Z_LAYER.ENTITY_DIALOG} bg-foreground/25 backdrop-blur-[1px]`}
              />
              <Dialog.Content
                aria-describedby={undefined}
                className={`fixed left-1/2 top-1/2 ${Z_LAYER.ENTITY_DIALOG} w-full max-w-sm -translate-x-1/2 -translate-y-1/2 border border-border bg-card p-5 shadow-lg focus-visible:outline-none`}
              >
                <div className="flex items-center gap-2 text-foreground">
                  {confirmAction === 'exit_to_start' ? (
                    <LogOut className="h-4 w-4 shrink-0 text-foreground" />
                  ) : (
                    <Power className="h-4 w-4 shrink-0 text-destructive" />
                  )}
                  <Dialog.Title className="text-sm font-semibold">
                    {confirmAction === 'exit_to_start'
                      ? '返回开始界面'
                      : '结束游戏'}
                  </Dialog.Title>
                </div>

                <p className="mt-3 text-xs leading-relaxed text-muted-foreground">
                  {confirmAction === 'exit_to_start'
                    ? dirty
                      ? '当前进度尚未保存，是否先保存至当前存档后再返回开始界面？'
                      : '确认关闭当前会话并返回开始界面？'
                    : dirty
                      ? '当前进度尚未保存，是否先保存至当前存档后再结束游戏？'
                      : '确认结束当前游戏？'}
                </p>

                {actionError && (
                  <div className="mt-3 border border-destructive/35 bg-destructive/5 px-3 py-2 text-xs text-destructive">
                    {actionError}
                  </div>
                )}

                <div className="mt-5 flex justify-end gap-2">
                  <Button
                    size="default"
                    variant="outline"
                    disabled={actionBusy}
                    onClick={() => {
                      clearActionError();
                      setConfirmAction(null);
                    }}
                  >
                    取消
                  </Button>
                  {dirty && session && (
                    <Button
                      size="default"
                      variant="default"
                      disabled={actionBusy}
                      onClick={() => void handleConfirmAction(true)}
                    >
                      <Save className="h-3.5 w-3.5" />
                      <span>
                        {confirmAction === 'exit_to_start'
                          ? '保存并返回'
                          : '保存并结束'}
                      </span>
                    </Button>
                  )}
                  <Button
                    size="default"
                    variant="default"
                    disabled={actionBusy}
                    className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                    onClick={() => void handleConfirmAction(false)}
                  >
                    <span>
                      {confirmAction === 'exit_to_start'
                        ? dirty
                          ? '直接返回'
                          : '确认返回'
                        : dirty
                          ? '直接结束'
                          : '确认结束'}
                    </span>
                  </Button>
                </div>
              </Dialog.Content>
            </Dialog.Portal>
          </Dialog.Root>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
