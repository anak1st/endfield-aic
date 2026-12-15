/**
 * 实时游戏模式状态中心：
 *
 * - 维护与 `/api/session/ws` 的单实例全双工连接（自动重连 + 有序命令回执）；
 * - 持有整局静态骨架（`SessionSnapshot`）与当前查看基地的几何/拓扑展开缓存；
 * - 高频在途物品数组直接写入 `simFrameBuffer` 绕过 React，仅将低频 HUD 标量与共享总仓库存同步进 store；
 * - 管理本地三层多存档列表、时间线快照详情、以及主舞台右侧抽屉（仓库 / 存档）。
 */

import { create } from 'zustand';
import {
  closeGameSession,
  createGameSave,
  deleteGameSave,
  deleteGameSnapshot,
  fetchGameSaveDetail,
  fetchGameSaves,
  loadGameSession,
  quitGameApp,
  renameGameSave,
  saveGameSession,
} from '@/domain/api';
import { BUILDING_MAP, REGION_MAP } from '@/domain/catalogData';
import type {
  ClientMessage,
  CreateSaveRequest,
  GameSaveDetail,
  GameSaveSummary,
  SaveSnapshotKind,
  ServerMessage,
  SessionSnapshot,
  SimFrame,
} from '@/domain/gameTypes';
import { type ResolvedBaseLayout, resolveBaseLayout } from '@/domain/geometry';
import { DEFAULT_LAYERS } from '@/domain/layers';
import {
  clearSimFrameBuffer,
  writeSimFrameBuffer,
} from '@/domain/simBuffer';
import { type StaticTopology, buildStaticTopology } from '@/domain/topology';
import type {
  CameraCommand,
  LayerVisibility,
  ValidationReport,
} from '@/domain/types';

export type WsConnectionStatus = 'idle' | 'connecting' | 'connected' | 'reconnecting';
export type GameDrawerTab = 'warehouse' | null;

interface PendingCommand {
  resolve: () => void;
  reject: (err: Error) => void;
  timer: ReturnType<typeof setTimeout>;
}

/** 构造指向当前站点同源的 `/api/session/ws` 地址。 */
function buildSessionWsUrl(): string {
  const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  return `${proto}//${window.location.host}/api/session/ws`;
}

/** 按指定地区与基地从 `SessionSnapshot` 展开 2D 几何、拓扑与静态校验报告。 */
function resolveViewData(
  session: SessionSnapshot,
  regionId: string,
  zone: string,
): {
  layout: ResolvedBaseLayout | null;
  topology: StaticTopology | null;
  validation: ValidationReport | null;
} {
  const regSnap = session.regions[regionId];
  const regDef = REGION_MAP.get(regionId);
  if (!regSnap || !regDef) {
    return { layout: null, topology: null, validation: null };
  }
  const baseDef = regDef.bases.find((b) => b.zone === zone);
  const factory = regSnap.bases[zone];
  if (!baseDef || !factory) {
    return { layout: null, topology: null, validation: null };
  }
  const validation =
    regSnap.validations.find((v) => v.zone === zone) ?? null;
  const layout = resolveBaseLayout(baseDef, factory, BUILDING_MAP);
  const topology = buildStaticTopology(layout);
  return { layout, topology, validation };
}

/** 将世界秒数格式化为紧凑的 `HH:MM:SS` 时钟字符串。 */
export function formatWorldClock(totalSecs: number): string {
  const secs = Math.max(0, Math.floor(totalSecs));
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

let activeSocket: WebSocket | null = null;
let reconnectTimer: ReturnType<typeof setTimeout> | null = null;
let reconnectAttempt = 0;
let manualDisconnected = true;
let reqSeq = 0;
let cameraSeq = 0;
const pendingCommands = new Map<string, PendingCommand>();

function rejectAllPending(reason: string): void {
  for (const [, entry] of pendingCommands) {
    clearTimeout(entry.timer);
    entry.reject(new Error(reason));
  }
  pendingCommands.clear();
}

function sendWsMessage(msg: ClientMessage): Promise<void> {
  const sock = activeSocket;
  if (!sock || sock.readyState !== WebSocket.OPEN) {
    return Promise.reject(new Error('实时会话通道尚未连接'));
  }
  const reqId = `req-${++reqSeq}`;
  const payload =
    msg.type === 'ping' ? msg : { ...msg, req_id: msg.req_id ?? reqId };
  const id = 'req_id' in payload ? payload.req_id : undefined;

  if (!id) {
    sock.send(JSON.stringify(payload));
    return Promise.resolve();
  }

  return new Promise<void>((resolve, reject) => {
    const timer = setTimeout(() => {
      pendingCommands.delete(id);
      reject(new Error('操作响应超时'));
    }, 8000);
    pendingCommands.set(id, { resolve, reject, timer });
    sock.send(JSON.stringify(payload));
  });
}

export interface GameState {
  // —— WebSocket 连接与实时会话骨架 ——
  wsStatus: WsConnectionStatus;
  session: SessionSnapshot | null;
  viewRegion: string | null;
  viewZone: string | null;
  layout: ResolvedBaseLayout | null;
  topology: StaticTopology | null;
  validation: ValidationReport | null;

  // —— 低频实时 HUD 状态（每拍 2Hz 更新，仅标量与仓库表） ——
  tick: number;
  worldSecs: number;
  paused: boolean;
  speed: 1 | 2 | 4;
  dirty: boolean;
  powerGenW: number;
  powerDemandW: number;
  powerOutage: boolean;
  warehouse: Record<string, number>;
  warehouseCap: number;
  inTransitCount: number;
  notice: string | null;

  // —— 画布图层与相机 ——
  layers: LayerVisibility;
  cameraCommand: CameraCommand | null;

  // —— 主舞台抽屉与存档列表 ——
  drawer: GameDrawerTab;
  saves: GameSaveSummary[];
  savesLoading: boolean;
  savesError: string | null;
  saveDetails: Record<string, GameSaveDetail>;
  actionBusy: boolean;
  actionError: string | null;
  appExited: boolean;

  // —— 连接与生命周期动作 ——
  connect: () => void;
  disconnect: () => void;
  clearNotice: () => void;
  clearActionError: () => void;
  setDrawer: (tab: GameDrawerTab) => void;
  toggleDrawer: (tab: Exclude<GameDrawerTab, null>) => void;

  // —— 多存档管理（HTTP） ——
  refreshSaves: () => Promise<void>;
  loadSaveDetail: (saveId: string) => Promise<GameSaveDetail | null>;
  createAndOpenSave: (req: CreateSaveRequest) => Promise<boolean>;
  openSave: (saveId: string, snapshotId?: string) => Promise<boolean>;
  saveCurrent: (opts?: {
    label?: string;
    kind?: SaveSnapshotKind;
  }) => Promise<void>;
  renameSave: (saveId: string, name: string) => Promise<void>;
  removeSave: (saveId: string) => Promise<void>;
  removeSnapshot: (saveId: string, snapshotId: string) => Promise<void>;
  exitSession: () => Promise<void>;
  quitApp: (opts?: { saveFirst?: boolean }) => Promise<void>;
  relaunchApp: () => void;

  // —— 局内实时控制（WS） ——
  selectView: (region: string, zone?: string) => void;
  setPlayback: (paused?: boolean, speed?: 1 | 2 | 4) => Promise<void>;
  stepTicks: (ticks: number) => Promise<void>;
  adjustWarehouse: (
    item: string,
    payload: { set?: number; delta?: number; region?: string },
  ) => Promise<void>;

  // —— 画布控制 ——
  toggleLayer: (key: keyof LayerVisibility) => void;
  setLayers: (layers: LayerVisibility) => void;
  requestFit: () => void;

  // —— 内部消息应用（亦供单测直接驱动验证） ——
  applyServerMessage: (msg: ServerMessage) => void;
}

export const useGameStore = create<GameState>((set, get) => {
  const scheduleReconnect = () => {
    if (manualDisconnected) return;
    if (reconnectTimer !== null) return;
    const delay = Math.min(500 * 2 ** reconnectAttempt, 4000);
    reconnectAttempt += 1;
    set({ wsStatus: 'reconnecting' });
    reconnectTimer = setTimeout(() => {
      reconnectTimer = null;
      openSocket();
    }, delay);
  };

  const openSocket = () => {
    if (manualDisconnected || typeof WebSocket === 'undefined') return;
    if (
      activeSocket &&
      (activeSocket.readyState === WebSocket.OPEN ||
        activeSocket.readyState === WebSocket.CONNECTING)
    ) {
      return;
    }

    set({
      wsStatus: reconnectAttempt === 0 ? 'connecting' : 'reconnecting',
    });
    const sock = new WebSocket(buildSessionWsUrl());
    activeSocket = sock;

    sock.onopen = () => {
      reconnectAttempt = 0;
      set({ wsStatus: 'connected' });
    };

    sock.onmessage = (ev) => {
      if (typeof ev.data !== 'string') return;
      try {
        const msg = JSON.parse(ev.data) as ServerMessage;
        get().applyServerMessage(msg);
      } catch {
        // 忽略非法 JSON 帧
      }
    };

    sock.onclose = () => {
      if (activeSocket === sock) {
        activeSocket = null;
      }
      rejectAllPending('实时连接已断开');
      if (!manualDisconnected) {
        scheduleReconnect();
      } else {
        set({ wsStatus: 'idle' });
      }
    };

    sock.onerror = () => {
      // 由 onclose 统一触发重连
    };
  };

  return {
    wsStatus: 'idle',
    session: null,
    viewRegion: null,
    viewZone: null,
    layout: null,
    topology: null,
    validation: null,

    tick: 0,
    worldSecs: 0,
    paused: false,
    speed: 1,
    dirty: false,
    powerGenW: 0,
    powerDemandW: 0,
    powerOutage: false,
    warehouse: {},
    warehouseCap: 0,
    inTransitCount: 0,
    notice: null,

    layers: { ...DEFAULT_LAYERS },
    cameraCommand: null,

    drawer: null,
    saves: [],
    savesLoading: false,
    savesError: null,
    saveDetails: {},
    actionBusy: false,
    actionError: null,
    appExited: false,

    connect: () => {
      manualDisconnected = false;
      openSocket();
    },

    disconnect: () => {
      manualDisconnected = true;
      if (reconnectTimer !== null) {
        clearTimeout(reconnectTimer);
        reconnectTimer = null;
      }
      reconnectAttempt = 0;
      if (activeSocket) {
        activeSocket.close();
        activeSocket = null;
      }
      rejectAllPending('已主动断开连接');
      clearSimFrameBuffer();
      set({ wsStatus: 'idle' });
    },

    clearNotice: () => set({ notice: null }),
    clearActionError: () => set({ actionError: null }),

    setDrawer: (tab) => set({ drawer: tab }),
    toggleDrawer: (tab) =>
      set((s) => ({ drawer: s.drawer === tab ? null : tab })),

    refreshSaves: async () => {
      set({ savesLoading: true, savesError: null });
      try {
        const saves = await fetchGameSaves();
        set({ saves, savesLoading: false });
      } catch (err) {
        set({
          savesLoading: false,
          savesError:
            err instanceof Error ? err.message : '读取存档列表失败',
        });
      }
    },

    loadSaveDetail: async (saveId) => {
      try {
        const detail = await fetchGameSaveDetail(saveId);
        set((s) => ({
          saveDetails: { ...s.saveDetails, [saveId]: detail },
        }));
        return detail;
      } catch (err) {
        set({
          actionError:
            err instanceof Error ? err.message : '读取存档时间线失败',
        });
        return null;
      }
    },

    createAndOpenSave: async (req) => {
      set({ actionBusy: true, actionError: null });
      try {
        await createGameSave({ ...req, load: true });
        await get().refreshSaves();
        set({ actionBusy: false, drawer: null, notice: '已创建并进入新存档' });
        return true;
      } catch (err) {
        set({
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '创建存档失败',
        });
        return false;
      }
    },

    openSave: async (saveId, snapshotId) => {
      set({ actionBusy: true, actionError: null });
      try {
        await loadGameSession({
          save_id: saveId,
          snapshot_id: snapshotId,
          paused: false,
        });
        set({
          actionBusy: false,
          drawer: null,
          notice: snapshotId ? '已加载所选保存记录' : '已加载存档',
        });
        return true;
      } catch (err) {
        set({
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '加载存档失败',
        });
        return false;
      }
    },

    saveCurrent: async (opts) => {
      set({ actionBusy: true, actionError: null });
      try {
        const res = await saveGameSession({
          label: opts?.label,
          kind: opts?.kind,
        });
        set((s) => ({
          actionBusy: false,
          dirty: false,
          session: s.session
            ? {
                ...s.session,
                save_id: res.slot.id,
                save_name: res.slot.name,
                latest_snapshot_id: res.snapshot.id,
                dirty: false,
              }
            : null,
        }));
        await get().refreshSaves();
        await get().loadSaveDetail(res.slot.id);
      } catch (err) {
        set({
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '保存存档失败',
        });
      }
    },

    renameSave: async (saveId, name) => {
      set({ actionBusy: true, actionError: null });
      try {
        const updated = await renameGameSave(saveId, name);
        set((s) => ({
          actionBusy: false,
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
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '重命名存档失败',
        });
      }
    },

    removeSave: async (saveId) => {
      set({ actionBusy: true, actionError: null });
      try {
        await deleteGameSave(saveId);
        set((s) => {
          const nextDetails = { ...s.saveDetails };
          delete nextDetails[saveId];
          return {
            actionBusy: false,
            saveDetails: nextDetails,
            session:
              s.session && s.session.save_id === saveId
                ? { ...s.session, save_id: undefined, dirty: true }
                : s.session,
            dirty:
              s.session && s.session.save_id === saveId ? true : s.dirty,
          };
        });
        await get().refreshSaves();
      } catch (err) {
        set({
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '删除存档失败',
        });
      }
    },

    removeSnapshot: async (saveId, snapshotId) => {
      set({ actionBusy: true, actionError: null });
      try {
        await deleteGameSnapshot(saveId, snapshotId);
        set({ actionBusy: false });
        await get().refreshSaves();
        await get().loadSaveDetail(saveId);
      } catch (err) {
        set({
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '删除历史快照失败',
        });
      }
    },

    exitSession: async () => {
      set({ actionBusy: true, actionError: null });
      try {
        await closeGameSession();
        clearSimFrameBuffer();
        set({
          actionBusy: false,
          drawer: null,
          session: null,
          viewRegion: null,
          viewZone: null,
          layout: null,
          topology: null,
          validation: null,
        });
        await get().refreshSaves();
      } catch (err) {
        set({
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '退出会话失败',
        });
      }
    },

    quitApp: async (opts) => {
      set({ actionBusy: true, actionError: null });
      try {
        if (opts?.saveFirst && get().session) {
          await get().saveCurrent();
        }
        await quitGameApp().catch(() => null);
      } finally {
        get().disconnect();
        set({
          actionBusy: false,
          drawer: null,
          session: null,
          viewRegion: null,
          viewZone: null,
          layout: null,
          topology: null,
          validation: null,
          appExited: true,
        });
        if (typeof window !== 'undefined') {
          window.close();
        }
      }
    },

    relaunchApp: () => {
      set({ appExited: false, actionError: null });
      get().connect();
      void get().refreshSaves();
    },

    selectView: (region, zone) => {
      const session = get().session;
      if (!session) return;
      const regSnap = session.regions[region];
      if (!regSnap) return;
      const nextZone =
        zone && regSnap.ordered_zones.includes(zone)
          ? zone
          : regSnap.default_zone;
      const { layout, topology, validation } = resolveViewData(
        session,
        region,
        nextZone,
      );
      const supportsPipes = REGION_MAP.get(region)?.supports_pipes ?? true;

      set((s) => ({
        viewRegion: region,
        viewZone: nextZone,
        layout,
        topology,
        validation,
        layers: supportsPipes
          ? s.layers
          : { ...s.layers, pipe: false, pipeFocus: false },
        cameraCommand: { id: ++cameraSeq, kind: 'fit' },
      }));

      void sendWsMessage({
        type: 'subscribe',
        region,
        zone: nextZone,
        inspect: null,
      }).catch((err: unknown) => {
        set({
          actionError: err instanceof Error ? err.message : '切换视图失败',
        });
      });
    },

    setPlayback: async (paused, speed) => {
      try {
        await sendWsMessage({ type: 'playback', paused, speed });
      } catch (err) {
        set({
          actionError: err instanceof Error ? err.message : '播放控制失败',
        });
      }
    },

    stepTicks: async (ticks) => {
      try {
        await sendWsMessage({ type: 'step', ticks });
      } catch (err) {
        set({
          actionError: err instanceof Error ? err.message : '手动步进失败',
        });
      }
    },

    adjustWarehouse: async (item, payload) => {
      try {
        await sendWsMessage({
          type: 'adjust_warehouse',
          region: payload.region ?? get().viewRegion ?? undefined,
          item,
          set: payload.set,
          delta: payload.delta,
        });
      } catch (err) {
        set({
          actionError: err instanceof Error ? err.message : '调节仓库库存失败',
        });
      }
    },

    toggleLayer: (key) =>
      set((s) => ({
        layers: { ...s.layers, [key]: !s.layers[key] },
      })),

    setLayers: (layers) => set({ layers }),

    requestFit: () =>
      set({ cameraCommand: { id: ++cameraSeq, kind: 'fit' } }),

    applyServerMessage: (msg) => {
      switch (msg.type) {
        case 'idle': {
          clearSimFrameBuffer();
          set({
            session: null,
            viewRegion: null,
            viewZone: null,
            layout: null,
            topology: null,
            validation: null,
            inTransitCount: 0,
            warehouse: {},
          });
          return;
        }
        case 'snapshot': {
          const { type: droppedType, ...snapshot } = msg;
          void droppedType;
          const prev = get();
          const keepView =
            prev.session?.session_id === snapshot.session_id &&
            prev.viewRegion &&
            snapshot.regions[prev.viewRegion];
          const nextRegion = keepView
            ? prev.viewRegion!
            : snapshot.default_region;
          const regSnap = snapshot.regions[nextRegion];
          const nextZone =
            keepView &&
            prev.viewZone &&
            regSnap?.ordered_zones.includes(prev.viewZone)
              ? prev.viewZone
              : (regSnap?.default_zone ?? snapshot.default_zone);

          const { layout, topology, validation } = resolveViewData(
            snapshot,
            nextRegion,
            nextZone,
          );
          const supportsPipes =
            REGION_MAP.get(nextRegion)?.supports_pipes ?? true;

          set((s) => ({
            session: snapshot,
            viewRegion: nextRegion,
            viewZone: nextZone,
            layout,
            topology,
            validation,
            tick: snapshot.tick,
            worldSecs: snapshot.world_secs,
            paused: snapshot.paused,
            speed: snapshot.speed,
            dirty: snapshot.dirty,
            layers: supportsPipes
              ? s.layers
              : { ...s.layers, pipe: false, pipeFocus: false },
            cameraCommand: keepView
              ? s.cameraCommand
              : { id: ++cameraSeq, kind: 'fit' },
          }));
          return;
        }
        case 'frame': {
          const { type: droppedType, ...frame } = msg;
          void droppedType;
          const simFrame: SimFrame = frame;
          writeSimFrameBuffer(simFrame);
          set((s) => ({
            tick: simFrame.tick,
            worldSecs: simFrame.world_secs,
            paused: simFrame.paused,
            speed: simFrame.speed,
            dirty:
              s.dirty ||
              (s.session !== null && simFrame.tick > s.session.tick),
            powerGenW: simFrame.power_generation_w,
            powerDemandW: simFrame.power_demand_w,
            powerOutage: simFrame.power_outage,
            warehouse: simFrame.warehouse,
            warehouseCap: simFrame.warehouse_cap,
            inTransitCount: simFrame.cell_items.length,
          }));
          return;
        }
        case 'ack': {
          if (msg.req_id) {
            const pending = pendingCommands.get(msg.req_id);
            if (pending) {
              clearTimeout(pending.timer);
              pendingCommands.delete(msg.req_id);
              if (msg.ok) {
                pending.resolve();
              } else {
                pending.reject(new Error(msg.error ?? '操作执行失败'));
              }
            }
          } else if (!msg.ok && msg.error) {
            set({ actionError: msg.error });
          }
          return;
        }
        case 'auto_saved': {
          set((s) => ({
            dirty: false,
            notice: `自动存档完成（${formatWorldClock(Math.floor(msg.tick / 2))}）`,
            session:
              s.session && s.session.save_id === msg.save_id
                ? {
                    ...s.session,
                    latest_snapshot_id: msg.snapshot_id,
                    dirty: false,
                  }
                : s.session,
          }));
          void get().refreshSaves();
          return;
        }
        case 'pong':
          return;
      }
    },
  };
});
