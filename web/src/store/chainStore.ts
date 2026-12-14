/**
 * 物品横向合成树弹窗状态：管理当前展示的目标物品与节点级配方覆写。
 */

import { create } from 'zustand';

interface ChainState {
  /** 当前打开的合成树目标物品 ID，`null` 表示弹窗关闭。 */
  itemId: string | null;
  /** 物品 ID → 选定的配方 ID 覆写表。 */
  recipeOverrides: Record<string, string>;
  openChain: (itemId: string, initialOverrides?: Record<string, string>) => void;
  setRecipeOverride: (itemId: string, recipeId: string) => void;
  resetOverrides: () => void;
  closeChain: () => void;
}

export const useChainStore = create<ChainState>((set) => ({
  itemId: null,
  recipeOverrides: {},
  openChain: (itemId, initialOverrides) =>
    set({
      itemId,
      recipeOverrides: initialOverrides ? { ...initialOverrides } : {},
    }),
  setRecipeOverride: (itemId, recipeId) =>
    set((s) => ({
      recipeOverrides: { ...s.recipeOverrides, [itemId]: recipeId },
    })),
  resetOverrides: () => set({ recipeOverrides: {} }),
  closeChain: () => set({ itemId: null }),
}));

/** 快捷打开指定物品的横向合成树弹窗。 */
export function openItemChain(
  itemId: string,
  initialOverrides?: Record<string, string>,
): void {
  useChainStore.getState().openChain(itemId, initialOverrides);
}
