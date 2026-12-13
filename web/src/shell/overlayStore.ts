/**
 * 全局实体弹窗的视图栈。
 *
 * 三个一级界面共用同一套栈：打开实体是 `open`/`push`，返回是 `pop`，
 * 面包屑跳转是 `jumpTo`。标签在入栈时从当前目录快照解析，避免渲染层重复查表。
 */

import { create } from 'zustand';
import { entityKey, type EntityRef } from '@/domain/entity';
import { useWorkspaceStore } from '@/shell/workspaceStore';

/** 栈中的一个实体视图。 */
export interface EntityView {
  ref: EntityRef;
  /** 主标题（物品/配方/设备名称）。 */
  label: string;
  /** 副标题（内部 ID 或实例位置）。 */
  detail: string;
}

interface OverlayState {
  stack: EntityView[];
  /** 打开一个实体并重置当前栈。 */
  open: (ref: EntityRef) => void;
  /** 在当前栈上追加一个实体。 */
  push: (ref: EntityRef) => void;
  /** 返回上一层；栈空时由调用方关闭。 */
  pop: () => void;
  /** 跳到指定层（截断其后的视图）。 */
  jumpTo: (index: number) => void;
  /** 关闭整个弹窗。 */
  close: () => void;
}

/** 从当前目录快照解析实体标签。 */
function resolveView(ref: EntityRef): EntityView {
  const { itemMap, buildingMap, recipeIndex } = useWorkspaceStore.getState();
  if (ref.kind === 'item') {
    const def = itemMap.get(ref.id);
    return { ref, label: def?.name ?? ref.id, detail: def?.id ?? ref.id };
  }
  if (ref.kind === 'recipe') {
    const def = recipeIndex.byId.get(ref.id);
    return { ref, label: def?.name ?? ref.id, detail: def?.id ?? ref.id };
  }
  const def = buildingMap.get(ref.id);
  const instance = ref.instance;
  return {
    ref,
    label: def?.name ?? ref.id,
    detail: instance
      ? `${instance.region} / ${instance.zone} · #${instance.index}`
      : (def?.id ?? ref.id),
  };
}

export const useOverlayStore = create<OverlayState>((set) => ({
  stack: [],

  open: (ref) => set({ stack: [resolveView(ref)] }),

  push: (ref) =>
    set((state) => {
      const view = resolveView(ref);
      if (state.stack.length > 0 && entityKey(state.stack[state.stack.length - 1].ref) === entityKey(ref)) {
        return state;
      }
      return { stack: [...state.stack, view] };
    }),

  pop: () =>
    set((state) => ({
      stack: state.stack.length > 1 ? state.stack.slice(0, -1) : [],
    })),

  jumpTo: (index) =>
    set((state) => ({
      stack: index >= 0 && index < state.stack.length ? state.stack.slice(0, index + 1) : state.stack,
    })),

  close: () => set({ stack: [] }),
}));

/** 打开一个实体（重置栈）。 */
export function openEntity(ref: EntityRef): void {
  useOverlayStore.getState().open(ref);
}

/** 从实体内部追加跳转。 */
export function pushEntity(ref: EntityRef): void {
  useOverlayStore.getState().push(ref);
}
