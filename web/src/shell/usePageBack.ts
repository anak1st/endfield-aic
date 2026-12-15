/**
 * 全屏功能页统一返回逻辑：
 * - 无活跃游戏会话时，始终直接回到开始界面（不弹游戏内 ESC 菜单）；
 * - 有活跃游戏会话且从 ESC 主菜单进入的页面，返回并恢复打开主菜单；
 * - 从游戏主舞台直接进入的页面，直接返回游戏。
 */

import { useCallback } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { GAME_PATH, resolveRouteKey } from '@/shell/routes';
import { useGameStore } from '@/store/gameStore';
import { shouldReturnToMenu, useOverlayStore } from '@/store/overlayStore';

export function usePageBack() {
  const location = useLocation();
  const navigate = useNavigate();
  const hasSession = useGameStore((s) => s.session !== null);
  const entryOrigin = useOverlayStore((s) => s.entryOrigin);
  const openMenu = useOverlayStore((s) => s.openMenu);

  const routeKey = resolveRouteKey(location.pathname);
  const toMenu = hasSession && shouldReturnToMenu(routeKey, entryOrigin);

  const onBack = useCallback(() => {
    if (toMenu) {
      openMenu();
    }
    navigate(GAME_PATH);
  }, [navigate, openMenu, toMenu]);

  const backLabel = !hasSession
    ? '返回开始界面'
    : toMenu
      ? '返回菜单'
      : '返回游戏';

  return {
    backLabel,
    onBack,
  };
}
