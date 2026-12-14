/**
 * 应用壳层：无顶栏全屏容器、主菜单与实体弹窗宿主，以及统一键盘 / Esc 调度。
 */

import { useEffect } from 'react';
import { Outlet, useLocation, useNavigate } from 'react-router';
import { EntityDialog } from '@/features/entity/EntityDialog';
import { MainMenuOverlay } from '@/shell/MainMenuOverlay';
import { BLUEPRINTS_PATH, GAME_PATH, resolveRouteKey } from '@/shell/routes';
import { useEntityNavStore } from '@/store/entityNavStore';
import { useOverlayStore } from '@/store/overlayStore';
import { useWorkspaceStore } from '@/store/workspaceStore';
import { TooltipProvider } from '@/ui/Tooltip';

export function Shell() {
  const location = useLocation();
  const navigate = useNavigate();
  const routeKey = resolveRouteKey(location.pathname);

  const selection = useWorkspaceStore((s) => s.selection);
  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const requestFit = useWorkspaceStore((s) => s.requestFit);
  const toggleLayer = useWorkspaceStore((s) => s.toggleLayer);
  const rotateView = useWorkspaceStore((s) => s.rotateView);

  const overlayDepth = useEntityNavStore((s) => s.stack.length);
  const popEntity = useEntityNavStore((s) => s.pop);
  const closeEntity = useEntityNavStore((s) => s.close);

  const menuOpen = useOverlayStore((s) => s.menuOpen);
  const openMenu = useOverlayStore((s) => s.openMenu);
  const closeMenu = useOverlayStore((s) => s.closeMenu);

  // 路由变化时收口跨页覆盖层，避免弹窗残留
  useEffect(() => {
    closeEntity();
    closeMenu();
  }, [location.pathname, closeEntity, closeMenu]);

  // 全局 Esc 分层回退与蓝图画布快捷键（自顶向下，每次仅消费最顶层）
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.defaultPrevented) return;
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLTextAreaElement
      ) {
        return;
      }

      if (overlayDepth > 0) {
        if (e.key === 'Escape') {
          e.preventDefault();
          popEntity();
          return;
        }
        if (e.altKey && e.key === 'ArrowLeft') {
          e.preventDefault();
          popEntity();
          return;
        }
        return;
      }

      if (e.key === 'Escape') {
        e.preventDefault();
        if (menuOpen) {
          closeMenu();
        } else if (routeKey === 'blueprint_detail') {
          if (selection) {
            setSelection(null);
          } else {
            navigate(BLUEPRINTS_PATH);
          }
        } else if (routeKey !== 'game') {
          navigate(GAME_PATH);
        } else {
          openMenu();
        }
        return;
      }

      if (routeKey !== 'blueprint_detail' || menuOpen) return;

      if (e.key === 'f' || e.key === 'F') {
        requestFit();
      } else if (e.key === 'p' || e.key === 'P') {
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
    routeKey,
    overlayDepth,
    popEntity,
    menuOpen,
    openMenu,
    closeMenu,
    navigate,
    selection,
    setSelection,
    requestFit,
    toggleLayer,
    rotateView,
  ]);

  return (
    <TooltipProvider delayDuration={200}>
      <div className="relative flex h-screen w-screen overflow-hidden bg-background text-foreground">
        <main className="relative flex min-h-0 min-w-0 flex-1 overflow-hidden">
          <Outlet />
        </main>
        <MainMenuOverlay />
        <EntityDialog />
      </div>
    </TooltipProvider>
  );
}
