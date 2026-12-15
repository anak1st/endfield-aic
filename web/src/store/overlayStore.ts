/**
 * 全局覆盖层状态：管理 ESC 全屏磁贴主菜单显隐与当前页面的入口来源。
 *
 * 从主菜单进入的功能页，点击返回或按 ESC 会回到主菜单；
 * 从游戏主舞台直接进入的页面（如右侧蓝图入口），返回则直接回到游戏。
 */

import { create } from 'zustand';
import type { RouteKey } from '@/shell/routes';

export type PageEntryOrigin = 'menu' | 'game' | null;

/** 判断当前路由按返回时是否应当回到 ESC 主菜单。 */
export function shouldReturnToMenu(
  routeKey: RouteKey,
  entryOrigin: PageEntryOrigin,
): boolean {
  if (entryOrigin === 'menu') return true;
  if (entryOrigin === 'game') return false;
  // 直接访问 URL 时，主菜单专属页面默认回到主菜单
  return (
    routeKey === 'saves' ||
    routeKey === 'gallery' ||
    routeKey === 'plan' ||
    routeKey === 'settings'
  );
}

interface OverlayState {
  /** ESC 全屏主菜单是否打开。 */
  menuOpen: boolean;
  /** 最近一次从主舞台/主菜单进入功能页的来源。 */
  entryOrigin: PageEntryOrigin;
  openMenu: () => void;
  closeMenu: () => void;
  toggleMenu: () => void;
  enterFromMenu: () => void;
  enterFromGame: () => void;
}

export const useOverlayStore = create<OverlayState>((set) => ({
  menuOpen: false,
  entryOrigin: null,
  openMenu: () => set({ menuOpen: true }),
  closeMenu: () => set({ menuOpen: false }),
  toggleMenu: () => set((s) => ({ menuOpen: !s.menuOpen })),
  enterFromMenu: () => set({ menuOpen: false, entryOrigin: 'menu' }),
  enterFromGame: () => set({ menuOpen: false, entryOrigin: 'game' }),
}));
