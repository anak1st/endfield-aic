/**
 * 应用壳层：无顶栏全屏容器、主菜单与实体弹窗宿主，以及统一键盘 / Esc 调度。
 */

import { useEffect } from 'react';
import { Outlet, useLocation, useNavigate } from 'react-router';
import { REGION_MAP } from '@/domain/catalogData';
import { ChainDialog } from '@/features/chain/ChainDialog';
import { EntityDialog } from '@/features/entity/EntityDialog';
import { MainMenuOverlay } from '@/shell/MainMenuOverlay';
import { ViewportGuard } from '@/shell/ViewportGuard';
import { BLUEPRINTS_PATH, GAME_PATH, resolveRouteKey } from '@/shell/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useBlueprintViewStore } from '@/store/blueprintViewStore';
import { useChainStore } from '@/store/chainStore';
import { useEntityNavStore } from '@/store/entityNavStore';
import { useOverlayStore } from '@/store/overlayStore';
import { TooltipProvider } from '@/ui/Tooltip';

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

  const activeRegionId = useBlueprintStore((s) => s.activeRegionId);
  const selection = useBlueprintViewStore((s) => s.selection);
  const setSelection = useBlueprintViewStore((s) => s.setSelection);
  const requestFit = useBlueprintViewStore((s) => s.requestFit);
  const toggleLayer = useBlueprintViewStore((s) => s.toggleLayer);
  const rotateView = useBlueprintViewStore((s) => s.rotateView);

  const overlayDepth = useEntityNavStore((s) => s.stack.length);
  const popEntity = useEntityNavStore((s) => s.pop);
  const closeEntity = useEntityNavStore((s) => s.close);

  const chainOpen = useChainStore((s) => s.itemId !== null);
  const closeChain = useChainStore((s) => s.closeChain);

  const menuOpen = useOverlayStore((s) => s.menuOpen);
  const openMenu = useOverlayStore((s) => s.openMenu);
  const closeMenu = useOverlayStore((s) => s.closeMenu);

  // 路由变化时收口跨页覆盖层，避免弹窗残留
  useEffect(() => {
    closeEntity();
    closeChain();
    closeMenu();
  }, [location.pathname, closeEntity, closeChain, closeMenu]);

  // 页面级 Esc 返回、实体栈 Alt+← 与蓝图画布快捷键（Dialog / Popover 内部 Esc 由 Radix 优先消费）
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.defaultPrevented || isEditableTarget(e.target)) return;

      if (overlayDepth > 0) {
        if (e.altKey && e.key === 'ArrowLeft') {
          e.preventDefault();
          popEntity();
        }
        return;
      }

      if (chainOpen || menuOpen) return;

      if (e.key === 'Escape') {
        e.preventDefault();
        if (routeKey === 'blueprint_detail') {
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

      if (routeKey !== 'blueprint_detail') return;
      if (e.ctrlKey || e.metaKey || e.altKey) return;

      const supportsPipes = activeRegionId
        ? (REGION_MAP.get(activeRegionId)?.supports_pipes ?? true)
        : true;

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
    routeKey,
    activeRegionId,
    overlayDepth,
    popEntity,
    chainOpen,
    menuOpen,
    openMenu,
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
        <ChainDialog />
        <EntityDialog />
        <ViewportGuard />
      </div>
    </TooltipProvider>
  );
}
