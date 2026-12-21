/**
 * 全屏功能页统一返回逻辑：
 * - 无活跃游戏会话或从首页进入：回到开始界面；
 * - 从 ESC 主菜单进入：回到独立的 ESC 主菜单页；
 * - 从游戏主舞台直接进入：回到游戏。
 */

import { useCallback } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { GAME_PATH, HOME_PATH, MENU_PATH, resolveRouteKey } from '@/app/routes';
import { useGameStore } from '@/store/gameStore';
import { pageReturnPath, useNavOriginStore } from '@/store/navOriginStore';

export function usePageBack() {
  const location = useLocation();
  const navigate = useNavigate();
  const hasSession = useGameStore((s) => s.session !== null);
  const entryOrigin = useNavOriginStore((s) => s.entryOrigin);

  const routeKey = resolveRouteKey(location.pathname);
  const returnPath = pageReturnPath(routeKey, entryOrigin, hasSession);

  const onBack = useCallback(() => {
    navigate(returnPath);
  }, [navigate, returnPath]);

  const backLabel = !hasSession
    ? '返回开始界面'
    : returnPath === MENU_PATH
      ? '返回菜单'
      : returnPath === HOME_PATH
        ? '返回开始界面'
        : returnPath === GAME_PATH
          ? '返回游戏'
          : '返回';

  return {
    backLabel,
    onBack,
  };
}
