/**
 * 全局覆盖层状态：主菜单与两层全屏蓝图悬浮层。
 *
 * 只记录覆盖层的开关与蓝图库当前选中目标，不持有蓝图存档数据或画布渲染态。
 */

import { create } from 'zustand';

/** 蓝图唯一目标（地区 + 基地标识）。 */
export interface BlueprintTarget {
  region: string;
  zone: string;
}

interface OverlayState {
  /** ESC 全屏主菜单是否打开。 */
  menuOpen: boolean;
  /** 第一层全屏蓝图库是否打开。 */
  blueprintLibraryOpen: boolean;
  /** 第二层全屏蓝图预览与编辑页是否打开。 */
  blueprintEditorOpen: boolean;
  /** 蓝图库中当前选中的蓝图；非空时右侧展示基础信息侧边栏。 */
  selectedBlueprint: BlueprintTarget | null;

  openMenu: () => void;
  closeMenu: () => void;
  toggleMenu: () => void;
  openBlueprintLibrary: () => void;
  closeBlueprintLibrary: () => void;
  selectBlueprint: (target: BlueprintTarget | null) => void;
  openBlueprintEditor: (target?: BlueprintTarget) => void;
  closeBlueprintEditor: () => void;
  /** 切路由时清空跨页覆盖层状态。 */
  closeAllOverlays: () => void;
}

export const useOverlayStore = create<OverlayState>((set, get) => ({
  menuOpen: false,
  blueprintLibraryOpen: false,
  blueprintEditorOpen: false,
  selectedBlueprint: null,

  openMenu: () => set({ menuOpen: true }),
  closeMenu: () => set({ menuOpen: false }),
  toggleMenu: () => set((s) => ({ menuOpen: !s.menuOpen })),

  openBlueprintLibrary: () =>
    set({
      menuOpen: false,
      blueprintLibraryOpen: true,
    }),

  closeBlueprintLibrary: () =>
    set({
      blueprintLibraryOpen: false,
      blueprintEditorOpen: false,
      selectedBlueprint: null,
    }),

  selectBlueprint: (selectedBlueprint) => set({ selectedBlueprint }),

  openBlueprintEditor: (target) => {
    const nextTarget = target ?? get().selectedBlueprint;
    if (!nextTarget) return;
    set({
      menuOpen: false,
      blueprintLibraryOpen: true,
      selectedBlueprint: nextTarget,
      blueprintEditorOpen: true,
    });
  },

  closeBlueprintEditor: () => set({ blueprintEditorOpen: false }),

  closeAllOverlays: () =>
    set({
      menuOpen: false,
      blueprintLibraryOpen: false,
      blueprintEditorOpen: false,
      selectedBlueprint: null,
    }),
}));
