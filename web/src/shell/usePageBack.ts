/**
 * 全屏功能页统一返回逻辑：
 * - 从 ESC 主菜单进入的页面，返回并恢复打开主菜单；
 * - 从游戏主舞台直接进入的页面，直接返回游戏。
 */

import { useCallback } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { GAME_PATH, resolveRouteKey } from '@/shell/routes';
import { shouldReturnToMenu, useOverlayStore } from '@/store/overlayStore';

export function usePageBack() {
  const location = useLocation();
  const navigate = useNavigate();
  const entryOrigin = useOverlayStore((s) => s.entryOrigin);
  const openMenu = useOverlayStore((s) => s.openMenu);

  const routeKey = resolveRouteKey(location.pathname);
  const toMenu = shouldReturnToMenu(routeKey, entryOrigin);

  const onBack = useCallback(() => {
    if (toMenu) {
      openMenu();
    }
    navigate(GAME_PATH);
  }, [navigate, openMenu, toMenu]);

  return {
    backLabel: toMenu ? '返回菜单' : '返回游戏',
    onBack,
  };
}
