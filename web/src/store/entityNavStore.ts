/**
 * 统一实体弹窗导航栈（承载物品、配方、设备与横向合成树）。
 *
 * 任意实体与合成树均压入同一导航栈，支持无限深潜、面包屑任意跳转与 `Esc` 逐层返回；
 * 每层合成树独立保存自身的配方覆写状态，回退后保持原样。
 */

import { create } from 'zustand';
import { entityKey, type EntityRef } from '@/domain/model/entity';

interface EntityNavState {
  stack: EntityRef[];
  /** 打开一个实体或合成树并重置栈。 */
  open: (ref: EntityRef) => void;
  /** 在当前栈上追加一层；与栈顶相同时忽略。 */
  push: (ref: EntityRef) => void;
  /** 返回上一层；仅剩一层时关闭弹窗。 */
  pop: () => void;
  /** 跳到指定层（截断其后的视图）。 */
  jumpTo: (index: number) => void;
  /** 更新栈顶合成树节点的配方覆写。 */
  setTopChainOverride: (itemId: string, recipeId: string) => void;
  /** 清空栈顶合成树节点的全部配方覆写。 */
  resetTopChainOverrides: () => void;
  close: () => void;
}

export const useEntityNavStore = create<EntityNavState>((set) => ({
  stack: [],

  open: (ref) => set({ stack: [ref] }),

  push: (ref) =>
    set((state) => {
      const top = state.stack[state.stack.length - 1];
      if (top && entityKey(top) === entityKey(ref)) return state;
      return { stack: [...state.stack, ref] };
    }),

  pop: () =>
    set((state) => ({
      stack: state.stack.length > 1 ? state.stack.slice(0, -1) : [],
    })),

  jumpTo: (index) =>
    set((state) => ({
      stack:
        index >= 0 && index < state.stack.length
          ? state.stack.slice(0, index + 1)
          : state.stack,
    })),

  setTopChainOverride: (itemId, recipeId) =>
    set((state) => {
      if (state.stack.length === 0) return state;
      const top = state.stack[state.stack.length - 1];
      if (!top || top.kind !== 'chain') return state;
      const updated: EntityRef = {
        ...top,
        overrides: { ...(top.overrides ?? {}), [itemId]: recipeId },
      };
      return { stack: [...state.stack.slice(0, -1), updated] };
    }),

  resetTopChainOverrides: () =>
    set((state) => {
      if (state.stack.length === 0) return state;
      const top = state.stack[state.stack.length - 1];
      if (!top || top.kind !== 'chain') return state;
      const updated: EntityRef = { ...top, overrides: {} };
      return { stack: [...state.stack.slice(0, -1), updated] };
    }),

  close: () => set({ stack: [] }),
}));

/** 从弹窗外部打开实体（重置栈）。 */
export function openEntity(ref: EntityRef): void {
  useEntityNavStore.getState().open(ref);
}

/** 在弹窗内部继续深潜（压入新一层）。 */
export function pushEntity(ref: EntityRef): void {
  useEntityNavStore.getState().push(ref);
}

/** 从弹窗外部打开指定物品的横向合成树（重置栈）。 */
export function openItemChain(
  itemId: string,
  initialOverrides?: Record<string, string>,
): void {
  useEntityNavStore.getState().open({
    kind: 'chain',
    id: itemId,
    overrides: initialOverrides ? { ...initialOverrides } : undefined,
  });
}

/** 在弹窗内部压入指定物品的横向合成树（保留上级浏览历史）。 */
export function pushItemChain(
  itemId: string,
  initialOverrides?: Record<string, string>,
): void {
  useEntityNavStore.getState().push({
    kind: 'chain',
    id: itemId,
    overrides: initialOverrides ? { ...initialOverrides } : undefined,
  });
}
