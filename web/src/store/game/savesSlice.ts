/**
 * 多存档管理与宿主生命周期切片：
 *
 * - 为存档列表和每个存档槽位独立维护请求代次与 `AbortController`，删除存档或快照时立即失效在途详情请求；
 * - 按作用域（`session` / `saves`）计数管理写操作忙碌态，防止并发操作互相提前清零 `actionBusy`。
 */

import type { StateCreator } from 'zustand';
import { clearSimFrameBuffer } from '@/engine/simBuffer';
import {
  createGameSave,
  deleteGameSave,
  deleteGameSnapshot,
  fetchGameSaveDetail,
  fetchGameSaves,
  renameGameSave,
} from '@/services/http/saves';
import {
  closeGameSession,
  loadGameSession,
  saveGameSession,
} from '@/services/http/session';
import { fetchAppCapabilities, quitGameApp } from '@/services/http/system';
import type {
  ActionBusyScope,
  GameSavesSlice,
  GameState,
  GameStoreInternals,
} from './types';

/** 删掉对象中指定键，返回新对象。 */
function omitKey<T>(record: Record<string, T>, key: string): Record<string, T> {
  if (!(key in record)) return record;
  const next = { ...record };
  delete next[key];
  return next;
}

export function createSavesSlice(
  internals: GameStoreInternals,
): StateCreator<GameState, [], [], GameSavesSlice> {
  return (set, get) => {
    /** 存档列表请求代次；仅允许最后一次请求更新列表。 */
    let savesRequestSeq = 0;
    /** 每个存档详情请求代次；变更或删除时递增以丢弃旧响应。 */
    const saveDetailRequestSeq = new Map<string, number>();
    /** 每个存档在途详情请求的取消控制器。 */
    const saveDetailControllers = new Map<string, AbortController>();
    /** 各作用域在途写操作计数，保证并发动作不会互相提前清零忙碌态。 */
    const busyCounts: Record<ActionBusyScope, number> = {
      session: 0,
      saves: 0,
    };

    const publishBusyState = () => {
      const busyScopes: Record<ActionBusyScope, boolean> = {
        session: busyCounts.session > 0,
        saves: busyCounts.saves > 0,
      };
      set({
        busyScopes,
        actionBusy: busyScopes.session || busyScopes.saves,
      });
    };

    /** 在指定作用域内执行写操作并自动维护计数，异常由外层自行捕获处理。 */
    const withBusyScope = async <T>(
      scope: ActionBusyScope,
      fn: () => Promise<T>,
    ): Promise<T> => {
      busyCounts[scope] += 1;
      publishBusyState();
      try {
        return await fn();
      } finally {
        busyCounts[scope] = Math.max(0, busyCounts[scope] - 1);
        publishBusyState();
      }
    };

    /** 递增指定存档的详情请求代次并中止任何在途请求，防止迟到响应回写已变更或已删除对象。 */
    const invalidateSaveDetail = (saveId: string) => {
      const nextSeq = (saveDetailRequestSeq.get(saveId) ?? 0) + 1;
      saveDetailRequestSeq.set(saveId, nextSeq);
      const controller = saveDetailControllers.get(saveId);
      if (controller) {
        saveDetailControllers.delete(saveId);
        controller.abort();
      }
    };

    return {
      saves: [],
      savesLoading: false,
      savesError: null,
      saveDetails: {},
      saveDetailLoading: {},
      saveDetailErrors: {},
      busyScopes: { session: false, saves: false },
      actionBusy: false,
      actionError: null,
      appExited: false,
      canQuitApp: null,

      clearActionError: () => set({ actionError: null }),
      clearSavesError: () => set({ savesError: null }),

      refreshCapabilities: async () => {
        try {
          const capabilities = await fetchAppCapabilities();
          set({ canQuitApp: capabilities.can_quit });
        } catch {
          set({ canQuitApp: false });
        }
      },

      refreshSaves: async () => {
        const seq = ++savesRequestSeq;
        set({ savesLoading: true, savesError: null });
        try {
          const saves = await fetchGameSaves();
          if (seq !== savesRequestSeq) return;
          set({ saves, savesLoading: false });
        } catch (err) {
          if (seq !== savesRequestSeq) return;
          set({
            savesLoading: false,
            savesError:
              err instanceof Error && err.message
                ? err.message
                : '读取存档列表失败',
          });
        }
      },

      loadSaveDetail: async (saveId) => {
        invalidateSaveDetail(saveId);
        const seq = saveDetailRequestSeq.get(saveId) ?? 1;
        const controller = new AbortController();
        saveDetailControllers.set(saveId, controller);

        set((s) => ({
          saveDetailLoading: { ...s.saveDetailLoading, [saveId]: true },
          saveDetailErrors: omitKey(s.saveDetailErrors, saveId),
        }));
        try {
          const detail = await fetchGameSaveDetail(saveId, controller.signal);
          if (saveDetailRequestSeq.get(saveId) !== seq) return null;
          saveDetailControllers.delete(saveId);
          set((s) => ({
            saveDetails: { ...s.saveDetails, [saveId]: detail },
            saveDetailLoading: { ...s.saveDetailLoading, [saveId]: false },
            saveDetailErrors: omitKey(s.saveDetailErrors, saveId),
          }));
          return detail;
        } catch (err) {
          if (saveDetailRequestSeq.get(saveId) !== seq) return null;
          saveDetailControllers.delete(saveId);
          set((s) => ({
            saveDetailLoading: { ...s.saveDetailLoading, [saveId]: false },
            saveDetailErrors: {
              ...s.saveDetailErrors,
              [saveId]:
                err instanceof Error ? err.message : '读取保存点列表失败',
            },
          }));
          return null;
        }
      },

      createAndOpenSave: async (req) =>
        withBusyScope('session', async () => {
          set({ actionError: null });
          try {
            const created = await createGameSave({ ...req, load: true });
            if (created.session) {
              internals.applySessionLayout(created.session, false);
            }
            await get().refreshSaves();
            set({
              warehouseOpen: false,
              notice: '已创建并进入新存档',
            });
            return true;
          } catch (err) {
            set({
              actionError: err instanceof Error ? err.message : '创建存档失败',
            });
            return false;
          }
        }),

      openSave: async (saveId, snapshotId) =>
        withBusyScope('session', async () => {
          set({ actionError: null });
          try {
            const sessionLayout = await loadGameSession({
              save_id: saveId,
              snapshot_id: snapshotId,
              paused: false,
            });
            internals.applySessionLayout(sessionLayout, false);
            set({
              warehouseOpen: false,
              notice: snapshotId ? '已加载所选保存记录' : '已加载存档',
            });
            return true;
          } catch (err) {
            set({
              actionError: err instanceof Error ? err.message : '加载存档失败',
            });
            return false;
          }
        }),

      saveCurrent: async (opts) =>
        withBusyScope('session', async () => {
          set({ actionError: null });
          try {
            const res = await saveGameSession({ label: opts?.label });
            set((s) => {
              // 仅当响应会话标识仍匹配当前活跃会话时才回写，防止迟到响应污染切档后的新会话
              if (!s.session || s.session.session_id !== res.session_id) {
                return {};
              }
              return {
                session: {
                  ...s.session,
                  save_id: res.slot.id,
                  save_name: res.slot.name,
                },
              };
            });
            await get().refreshSaves();
            await get().loadSaveDetail(res.slot.id);
            return true;
          } catch (err) {
            set({
              actionError: err instanceof Error ? err.message : '保存存档失败',
            });
            return false;
          }
        }),

      renameSave: async (saveId, name) =>
        withBusyScope('saves', async () => {
          set({ actionError: null });
          try {
            const updated = await renameGameSave(saveId, name);
            set((s) => ({
              session:
                s.session && s.session.save_id === saveId
                  ? { ...s.session, save_name: updated.name }
                  : s.session,
            }));
            await get().refreshSaves();
            if (get().saveDetails[saveId]) {
              await get().loadSaveDetail(saveId);
            }
          } catch (err) {
            set({
              actionError:
                err instanceof Error ? err.message : '重命名存档失败',
            });
          }
        }),

      removeSave: async (saveId) =>
        withBusyScope('saves', async () => {
          set({ actionError: null });
          invalidateSaveDetail(saveId);
          try {
            await deleteGameSave(saveId);
            invalidateSaveDetail(saveId);
            set((s) => ({
              saveDetails: omitKey(s.saveDetails, saveId),
              saveDetailLoading: omitKey(s.saveDetailLoading, saveId),
              saveDetailErrors: omitKey(s.saveDetailErrors, saveId),
            }));
            await get().refreshSaves();
          } catch (err) {
            set({
              actionError: err instanceof Error ? err.message : '删除存档失败',
            });
          }
        }),

      removeSnapshot: async (saveId, snapshotId) =>
        withBusyScope('saves', async () => {
          set({ actionError: null });
          invalidateSaveDetail(saveId);
          try {
            await deleteGameSnapshot(saveId, snapshotId);
            await get().refreshSaves();
            await get().loadSaveDetail(saveId);
          } catch (err) {
            set({
              actionError:
                err instanceof Error ? err.message : '删除保存点失败',
            });
          }
        }),

      exitSession: async () =>
        withBusyScope('session', async () => {
          set({ actionError: null });
          try {
            await closeGameSession();
            clearSimFrameBuffer();
            set({
              warehouseOpen: false,
              session: null,
              viewRegion: null,
              viewZone: null,
              layout: null,
              topology: null,
              validation: null,
            });
            await get().refreshSaves();
            return true;
          } catch (err) {
            set({
              actionError: err instanceof Error ? err.message : '退出游戏失败',
            });
            return false;
          }
        }),

      quitApp: async () => {
        if (get().canQuitApp !== true) return false;
        return withBusyScope('session', async () => {
          set({ actionError: null });
          try {
            await quitGameApp();
            get().disconnect();
            set({
              warehouseOpen: false,
              session: null,
              viewRegion: null,
              viewZone: null,
              layout: null,
              topology: null,
              validation: null,
              appExited: true,
            });
            return true;
          } catch (err) {
            set({
              actionError: err instanceof Error ? err.message : '结束游戏失败',
            });
            return false;
          }
        });
      },

      relaunchApp: () => {
        set({ appExited: false, actionError: null });
        get().connect();
        void get().refreshSaves();
      },
    };
  };
}
