/**
 * 实体弹窗的视图栈。
 *
 * 只保存「打开了哪些实体」，不保存标题等展示信息；标题由渲染层按当前目录解析，
 * 这样目录刷新后标签不会留在旧快照里。
 */

import { create } from 'zustand';
import { entityKey, type EntityRef } from '@/domain/entity';

interface EntityNavState {
  stack: EntityRef[];
  /** 打开一个实体并重置栈。 */
  open: (ref: EntityRef) => void;
  /** 在当前栈上追加一个实体；与栈顶相同时忽略。 */
  push: (ref: EntityRef) => void;
  /** 返回上一层；栈空时由调用方关闭。 */
  pop: () => void;
  /** 跳到指定层（截断其后的视图）。 */
  jumpTo: (index: number) => void;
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

  close: () => set({ stack: [] }),
}));

/** 打开实体（重置栈）。 */
export function openEntity(ref: EntityRef): void {
  useEntityNavStore.getState().open(ref);
}

/** 在实体内部继续跳转。 */
export function pushEntity(ref: EntityRef): void {
  useEntityNavStore.getState().push(ref);
}
