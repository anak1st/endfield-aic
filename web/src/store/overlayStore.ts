/**
 * 全局覆盖层状态：仅管理 ESC 全屏磁贴主菜单的显隐。
 *
 * 蓝图库、蓝图预览与编辑、图鉴与设置均由路由承载；实体弹窗栈在 `entityNavStore`。
 */

import { create } from 'zustand';

interface OverlayState {
  /** ESC 全屏主菜单是否打开。 */
  menuOpen: boolean;
  openMenu: () => void;
  closeMenu: () => void;
  toggleMenu: () => void;
}

export const useOverlayStore = create<OverlayState>((set) => ({
  menuOpen: false,
  openMenu: () => set({ menuOpen: true }),
  closeMenu: () => set({ menuOpen: false }),
  toggleMenu: () => set((s) => ({ menuOpen: !s.menuOpen })),
}));
