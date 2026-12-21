/**
 * 跨页面导航来源：用于全屏功能页返回时，判断应回首页、ESC 菜单还是游戏主舞台。
 */

import { create } from 'zustand';
import {
  GAME_PATH,
  HOME_PATH,
  MENU_PATH,
  type RouteKey,
} from '@/app/routes';

export type PageEntryOrigin = 'home' | 'menu' | 'game' | null;

/** 判断功能页是否来自 ESC 主菜单，或直接访问时按默认归属回到主菜单。 */
export function shouldReturnToMenu(
  routeKey: RouteKey,
  entryOrigin: PageEntryOrigin,
): boolean {
  if (entryOrigin === 'menu') return true;
  if (entryOrigin === 'game' || entryOrigin === 'home') return false;
  // 直接访问 URL 时，主菜单专属页面默认回到主菜单
  return (
    routeKey === 'saves' ||
    routeKey === 'gallery' ||
    routeKey === 'plan' ||
    routeKey === 'settings'
  );
}

/** 计算功能页的返回目标；有活跃会话时按进入来源与默认归属决定路径。 */
export function pageReturnPath(
  routeKey: RouteKey,
  entryOrigin: PageEntryOrigin,
  hasSession: boolean,
): string {
  if (!hasSession || entryOrigin === 'home') return HOME_PATH;
  if (shouldReturnToMenu(routeKey, entryOrigin)) return MENU_PATH;
  return GAME_PATH;
}

interface NavOriginState {
  /** 最近一次进入全屏功能页的来源。 */
  entryOrigin: PageEntryOrigin;
  enterFromHome: () => void;
  enterFromMenu: () => void;
  enterFromGame: () => void;
}

export const useNavOriginStore = create<NavOriginState>((set) => ({
  entryOrigin: null,
  enterFromHome: () => set({ entryOrigin: 'home' }),
  enterFromMenu: () => set({ entryOrigin: 'menu' }),
  enterFromGame: () => set({ entryOrigin: 'game' }),
}));
