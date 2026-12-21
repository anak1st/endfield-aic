/**
 * 应用壳层：无顶栏全屏容器、实体弹窗宿主，以及统一键盘 / Esc 调度。
 */

import { Power, RotateCcw } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { Outlet, useLocation, useNavigate } from 'react-router';
import { EntityDialog } from '@/features/entity/EntityDialog';
import {
  BLUEPRINTS_PATH,
  GAME_PATH,
  HOME_PATH,
  MENU_PATH,
  resolveRouteKey,
} from '@/app/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useBlueprintViewStore } from '@/store/blueprintViewStore';
import { useDisplayPrefsStore } from '@/store/displayPrefsStore';
import { useEntityNavStore } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { pageReturnPath, useNavOriginStore } from '@/store/navOriginStore';
import { Button } from '@/ui/Button';
import { TooltipProvider } from '@/ui/Tooltip';
import { Z_LAYER } from '@/ui/layers';

/** 判断当前键盘事件是否落在可输入控件内。 */
function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLSelectElement ||
    target.isContentEditable
  );
}

export function Shell() {
  const location = useLocation();
  const navigate = useNavigate();
  const routeKey = resolveRouteKey(location.pathname);

  const supportsPipes = useBlueprintStore((s) => s.supportsPipes);
  const selection = useBlueprintViewStore((s) => s.selection);
  const setSelection = useBlueprintViewStore((s) => s.setSelection);
  const requestFit = useBlueprintViewStore((s) => s.requestFit);
  const toggleLayer = useBlueprintViewStore((s) => s.toggleLayer);
  const rotateView = useBlueprintViewStore((s) => s.rotateView);

  const warehouseOpen = useGameStore((s) => s.warehouseOpen);
  const setWarehouseOpen = useGameStore((s) => s.setWarehouseOpen);
  const wsStatus = useGameStore((s) => s.wsStatus);
  const gameSession = useGameStore((s) => s.session);
  const gamePaused = useGameStore((s) => s.paused);
  const appExited = useGameStore((s) => s.appExited);
  const setGamePlayback = useGameStore((s) => s.setPlayback);
  const requestGameFit = useGameStore((s) => s.requestFit);
  const connectGame = useGameStore((s) => s.connect);
  const disconnectGame = useGameStore((s) => s.disconnect);
  const refreshSaves = useGameStore((s) => s.refreshSaves);
  const refreshCapabilities = useGameStore((s) => s.refreshCapabilities);
  const loadDisplayPrefs = useDisplayPrefsStore((s) => s.load);
  const relaunchApp = useGameStore((s) => s.relaunchApp);

  const overlayDepth = useEntityNavStore((s) => s.stack.length);
  const popEntity = useEntityNavStore((s) => s.pop);
  const closeEntity = useEntityNavStore((s) => s.close);

  const entryOrigin = useNavOriginStore((s) => s.entryOrigin);
  const autoPausedSession = useRef<string | null>(null);

  // 全站常驻实时会话连接与本地存档概览，切换存档/蓝图/图鉴页时不重复握手
  useEffect(() => {
    connectGame();
    void refreshSaves();
    void refreshCapabilities();
    void loadDisplayPrefs();
    return () => {
      disconnectGame();
    };
  }, [
    connectGame,
    disconnectGame,
    refreshSaves,
    refreshCapabilities,
    loadDisplayPrefs,
  ]);

  // 路由变化时关闭弹窗；离开主舞台时关闭仓库弹窗。
  useEffect(() => {
    closeEntity();
    if (routeKey !== 'game') {
      setWarehouseOpen(false);
    }
  }, [location.pathname, routeKey, closeEntity, setWarehouseOpen]);

  // 离开游戏主舞台（菜单、蓝图等页面）自动暂停；回到主舞台时只恢复由本机制暂停的运行。
  // 游戏主舞台上的仓库、报表、实体详情等浮层不改变路由，不会触发这里。
  useEffect(() => {
    if (appExited) return;
    if (!gameSession) {
      autoPausedSession.current = null;
      return;
    }
    if (
      autoPausedSession.current !== null &&
      autoPausedSession.current !== gameSession.session_id
    ) {
      autoPausedSession.current = null;
    }
    if (routeKey !== 'game') {
      if (!gamePaused) {
        autoPausedSession.current = gameSession.session_id;
        void setGamePlayback(true);
      }
      return;
    }
    if (autoPausedSession.current === gameSession.session_id) {
      autoPausedSession.current = null;
      if (gamePaused) {
        void setGamePlayback(false);
      }
    }
  }, [appExited, routeKey, gameSession, gamePaused, setGamePlayback]);

  // 页面级 Esc 返回、实体栈 Alt+← 与蓝图画布快捷键（Dialog / Popover 内部 Esc 由 Radix 优先消费）
  useEffect(() => {
    if (appExited) return;

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.defaultPrevented || isEditableTarget(e.target)) return;

      if (overlayDepth > 0) {
        if (e.altKey && e.key === 'ArrowLeft') {
          e.preventDefault();
          popEntity();
        }
        return;
      }

      if (e.key === 'Escape') {
        e.preventDefault();
        if (routeKey === 'blueprint_detail') {
          if (selection) {
            setSelection(null);
          } else {
            navigate(BLUEPRINTS_PATH);
          }
        } else if (routeKey === 'game') {
          if (!gameSession) {
            return;
          }
          if (warehouseOpen) {
            setWarehouseOpen(false);
          } else {
            navigate(MENU_PATH);
          }
        } else if (routeKey === 'menu') {
          navigate(gameSession ? GAME_PATH : HOME_PATH);
        } else if (routeKey !== 'home') {
          navigate(pageReturnPath(routeKey, entryOrigin, Boolean(gameSession)));
        }
        return;
      }

      if (e.ctrlKey || e.metaKey || e.altKey) return;

      if (routeKey === 'game' && gameSession) {
        if (e.key === 'f' || e.key === 'F') {
          requestGameFit();
        } else if (e.key === ' ' && !(e.target instanceof HTMLButtonElement)) {
          e.preventDefault();
          void setGamePlayback(!gamePaused);
        }
        return;
      }

      if (routeKey !== 'blueprint_detail') return;

      if (e.key === 'f' || e.key === 'F') {
        requestFit();
      } else if ((e.key === 'p' || e.key === 'P') && supportsPipes) {
        toggleLayer('pipeFocus');
      } else if (e.key === 'q' || e.key === 'Q') {
        rotateView(-1);
      } else if (e.key === 'e' || e.key === 'E') {
        rotateView(1);
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    appExited,
    routeKey,
    supportsPipes,
    overlayDepth,
    popEntity,
    entryOrigin,
    navigate,
    selection,
    setSelection,
    requestFit,
    toggleLayer,
    rotateView,
    warehouseOpen,
    setWarehouseOpen,
    gameSession,
    gamePaused,
    setGamePlayback,
    requestGameFit,
  ]);

  if (appExited) {
    return (
      <div className="flex h-screen w-screen flex-col items-center justify-center bg-background p-6 text-foreground">
        <div className="flex w-full max-w-sm flex-col items-center border border-border bg-card p-8 text-center shadow-sm">
          <span className="flex h-11 w-11 items-center justify-center border border-border bg-background text-muted-foreground">
            <Power className="h-5 w-5" />
          </span>
          <div className="mt-4 font-mono text-3xs tracking-[0.2em] text-muted-foreground">
            ENDFIELD AIC
          </div>
          <h1 className="mt-1.5 text-base font-semibold text-foreground">
            游戏已结束
          </h1>
          <p className="mt-1.5 text-xs text-muted-foreground">
            现在可以安全关闭此页面
          </p>
          <Button
            size="default"
            variant="outline"
            className="mt-6"
            onClick={() => {
              relaunchApp();
              navigate(HOME_PATH);
            }}
          >
            <RotateCcw className="h-3.5 w-3.5" />
            <span>重新进入</span>
          </Button>
        </div>
      </div>
    );
  }

  return (
    <TooltipProvider delayDuration={200}>
      <div className="relative flex h-screen w-screen overflow-hidden bg-background text-foreground">
        <main className="relative flex min-h-0 min-w-0 flex-1 overflow-hidden">
          <Outlet />
        </main>
        {wsStatus === 'superseded' && (
          <div
            role="alert"
            className={`fixed inset-x-0 top-0 ${Z_LAYER.TOOLTIP} flex items-center justify-center gap-3 border-b border-amber-600/40 bg-amber-50/95 px-4 py-2 text-xs text-amber-950 shadow-sm backdrop-blur-xs`}
          >
            <span>游戏已在其他窗口打开，本窗口的实时同步已暂停。</span>
            <Button
              size="sm"
              variant="outline"
              className="h-6 border-amber-700/40 bg-card px-2.5 text-2xs text-foreground"
              onClick={() => connectGame()}
            >
              重新接管
            </Button>
          </div>
        )}
        <EntityDialog />
      </div>
    </TooltipProvider>
  );
}
