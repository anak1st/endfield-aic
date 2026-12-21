/**
 * 实时游戏模式状态中心（单人单连接模型）：
 *
 * - 传输生命周期委托给 `GameSessionTransport`（连接代次隔离、`4001 superseded` 停重连与命令回执）；
 * - 持有整局静态布局骨架（`SessionLayout`）与当前查看基地的几何/拓扑展开缓存；
 * - 高频在途物品数组直接写入 `simFrameBuffer`，仅将低频 HUD 标量、权威保存版本与总仓库存同步进 store；
 * - 管理本地多存档列表、时间线存档详情以及局内仓库弹窗状态。
 */

import { create } from 'zustand';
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
import { BUILDING_MAP, REGION_MAP } from '@/domain/catalog/data';
import {
  GameSessionTransport,
  type WsConnectionStatus,
} from '@/services/gameTransport';
import {
  type CreateSaveRequest,
  type DeviceRuntimeDetail,
  type GameSaveDetail,
  type GameSaveSummary,
  SIM_TICKS_PER_SEC,
  type ServerMessage,
  type SessionLayout,
  type SimFrame,
} from '@/domain/model/game';
import { type ResolvedBaseLayout, resolveBaseLayout } from '@/domain/layout/geometry';
import {
  DEFAULT_LAYERS,
  defaultLayersFor,
  type LayerCapabilities,
  normalizeLayers,
  toggleLayerVisibility,
} from '@/domain/layout/layers';
import {
  clearSimFrameBuffer,
  writeSimFrameBuffer,
} from '@/engine/simBuffer';
import { type StaticTopology, buildStaticTopology } from '@/domain/layout/topology';
import type {
  CameraCommand,
  LayerVisibility,
  ValidationReport,
} from '@/domain/model/catalog';

export type { WsConnectionStatus };

/** 打开对象检视后等待详情帧的最长时间（毫秒）。 */
export const INSPECT_DETAIL_TIMEOUT_MS = 5000;

/** 当前检视对象的加载状态；只有 `loading` 表示仍在等待服务端详情。 */
export type InspectionState =
  | { status: 'idle' }
  | { status: 'loading'; pos: [number, number] }
  | { status: 'ready'; pos: [number, number]; detail: DeviceRuntimeDetail }
  | { status: 'unsupported'; pos: [number, number]; message: string }
  | { status: 'error'; pos: [number, number]; message: string };

/** 判断两个网格坐标是否相同。 */
function samePos(
  left: readonly [number, number] | null,
  right: readonly [number, number] | null,
): boolean {
  return left !== null && right !== null && left[0] === right[0] && left[1] === right[1];
}

/** 读取地区能力；未知地区按支持处理，避免错误地隐藏可选图层。 */
function layerCapabilitiesFor(regionId: string): LayerCapabilities {
  const region = REGION_MAP.get(regionId);
  return {
    pipes: region?.supports_pipes ?? true,
    gas: region?.supports_gas_environment ?? true,
    formation: region?.supports_formations ?? true,
  };
}

/** 按指定地区与基地从 `SessionLayout` 展开 2D 几何、拓扑与静态校验报告。 */
function resolveViewData(
  session: SessionLayout,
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

let cameraSeq = 0;

export interface GameState {
  // —— WebSocket 连接与实时会话骨架 ——
  wsStatus: WsConnectionStatus;
  session: SessionLayout | null;
  /** 是否已完成本轮连接的首个会话同步（收到快照或空闲通知）。 */
  sessionReady: boolean;
  viewRegion: string | null;
  viewZone: string | null;
  layout: ResolvedBaseLayout | null;
  topology: StaticTopology | null;
  validation: ValidationReport | null;
  /** 当前检视设备的左上角坐标；`null` 表示未检视。 */
  inspectPos: [number, number] | null;
  /** 当前检视对象的加载/就绪/不支持/失败状态。 */
  inspection: InspectionState;

  // —— 低频实时 HUD 状态（每拍 2Hz 更新，仅标量与仓库表） ——
  tick: number;
  worldSecs: number;
  paused: boolean;
  speed: 1 | 2 | 4;
  powerGenW: number;
  powerDemandW: number;
  powerOutage: boolean;
  warehouse: Record<string, number>;
  warehouseCap: number;
  /** 当前存档收藏的物品 ID。 */
  favoriteItems: string[];
  inTransitCount: number;
  notice: string | null;

  // —— 画布图层与相机 ——
  layers: LayerVisibility;
  cameraCommand: CameraCommand | null;

  // —— 局内仓库弹窗与存档列表 ——
  warehouseOpen: boolean;
  /** 最近一次仓库调节的错误；在仓库弹窗内展示，不受遮罩影响。 */
  warehouseError: string | null;
  /** 是否有一条仓库调节命令正在等待服务端回执。 */
  warehouseBusy: boolean;
  saves: GameSaveSummary[];
  savesLoading: boolean;
  savesError: string | null;
  saveDetails: Record<string, GameSaveDetail>;
  /** 各存档详情请求的加载状态，用于区分“读取中”和“读取失败”。 */
  saveDetailLoading: Record<string, boolean>;
  /** 各存档详情最近一次失败原因；重新请求或成功时清除。 */
  saveDetailErrors: Record<string, string>;
  actionBusy: boolean;
  actionError: string | null;
  appExited: boolean;
  /** 是否允许结束宿主应用；`null` 表示能力尚未加载完成，按不可用处理。 */
  canQuitApp: boolean | null;

  // —— 连接与生命周期动作 ——
  connect: () => void;
  disconnect: () => void;
  clearNotice: () => void;
  clearActionError: () => void;
  clearSavesError: () => void;
  setWarehouseOpen: (open: boolean) => void;
  toggleWarehouse: () => void;

  // —— 多存档管理（HTTP） ——
  refreshSaves: () => Promise<void>;
  loadSaveDetail: (saveId: string) => Promise<GameSaveDetail | null>;
  createAndOpenSave: (req: CreateSaveRequest) => Promise<boolean>;
  openSave: (saveId: string, snapshotId?: string) => Promise<boolean>;
  saveCurrent: (opts?: { label?: string }) => Promise<boolean>;
  renameSave: (saveId: string, name: string) => Promise<void>;
  removeSave: (saveId: string) => Promise<void>;
  removeSnapshot: (saveId: string, snapshotId: string) => Promise<void>;
  exitSession: () => Promise<boolean>;
  quitApp: () => Promise<boolean>;
  relaunchApp: () => void;
  refreshCapabilities: () => Promise<void>;

  // —— 局内实时控制（WS） ——
  selectView: (region: string, zone?: string) => void;
  setInspect: (pos: [number, number] | null) => void;
  setPlayback: (paused?: boolean, speed?: 1 | 2 | 4) => Promise<void>;
  stepTicks: (ticks: number) => Promise<void>;
  adjustWarehouse: (
    item: string,
    payload: { set?: number; delta?: number; region?: string },
  ) => Promise<void>;
  setFavoriteItem: (item: string, favorite: boolean) => Promise<void>;

  // —— 画布控制 ——
  toggleLayer: (key: keyof LayerVisibility) => void;
  setLayers: (layers: LayerVisibility) => void;
  requestFit: () => void;

  // —— 内部消息应用（亦供单测直接驱动验证） ——
  applyServerMessage: (msg: ServerMessage) => void;
}

export const useGameStore = create<GameState>((set, get) => {
  /** 存档列表请求代次；只让最后一次请求更新列表。 */
  let savesRequestSeq = 0;
  /** 每个存档详情请求代次；只让最后一次请求更新对应详情与错误态。 */
  const saveDetailRequestSeq = new Map<string, number>();
  const transport = new GameSessionTransport({
    onStatusChange: (wsStatus) => set({ wsStatus }),
    onMessage: (msg) => get().applyServerMessage(msg),
    onSuperseded: () => {
      clearSimFrameBuffer();
    },
  });
  let inspectSeq = 0;
  let inspectAckedSeq = 0;
  let inspectTimer: ReturnType<typeof setTimeout> | null = null;

  /** 取消尚未到期的详情等待计时器。 */
  const clearInspectTimer = () => {
    if (inspectTimer !== null) {
      clearTimeout(inspectTimer);
      inspectTimer = null;
    }
  };

  /** 进入一次新的检视请求并启动超时保护；`null` 表示关闭检视。 */
  const beginInspect = (pos: [number, number] | null): number => {
    clearInspectTimer();
    const seq = ++inspectSeq;
    inspectAckedSeq = 0;
    set({
      inspectPos: pos,
      inspection: pos ? { status: 'loading', pos } : { status: 'idle' },
    });
    if (pos) {
      inspectTimer = setTimeout(() => {
        inspectTimer = null;
        if (seq !== inspectSeq || !samePos(get().inspectPos, pos)) return;
        set({ inspection: { status: 'error', pos, message: '读取对象运行状态超时，请重试' } });
      }, INSPECT_DETAIL_TIMEOUT_MS);
    }
    return seq;
  };

  /** 仅在仍是当前请求时写入检视失败终态。 */
  const failInspect = (seq: number, pos: [number, number], message: string) => {
    if (seq !== inspectSeq || !samePos(get().inspectPos, pos)) return;
    clearInspectTimer();
    set({ inspection: { status: 'error', pos, message } });
  };

  /** 将来自 HTTP 加载或 WS 推送的 `SessionLayout` 统一落入权威会话状态。 */
  const applySessionLayout = (
    sessionLayout: SessionLayout,
    syncViewOnMismatch: boolean,
  ) => {
    const prev = get();
    // 整局静态骨架是新的权威状态：旧会话或旧布局缓存的动态帧不能再参与渲染。
    clearSimFrameBuffer();
    const keepView =
      prev.session?.session_id === sessionLayout.session_id &&
      prev.viewRegion !== null &&
      Boolean(sessionLayout.regions[prev.viewRegion]);
    const nextRegion = keepView ? prev.viewRegion! : sessionLayout.default_region;
    const regLayout = sessionLayout.regions[nextRegion];
    const nextZone =
      keepView &&
      prev.viewZone &&
      regLayout?.ordered_zones.includes(prev.viewZone)
        ? prev.viewZone
        : (regLayout?.default_zone ?? sessionLayout.default_zone);
    const keepInspect =
      keepView && nextZone === prev.viewZone ? prev.inspectPos : null;
    const keptInspection: InspectionState =
      keepInspect === null
        ? { status: 'idle' }
        : prev.inspection.status !== 'idle' && samePos(prev.inspection.pos, keepInspect)
          ? prev.inspection
          : { status: 'loading', pos: keepInspect };

    const { layout, topology, validation } = resolveViewData(
      sessionLayout,
      nextRegion,
      nextZone,
    );
    const capabilities = layerCapabilitiesFor(nextRegion);
    const resetLayers =
      prev.session?.session_id !== sessionLayout.session_id ||
      prev.viewRegion !== nextRegion;
    set((s) => ({
      session: sessionLayout,
      sessionReady: true,
      viewRegion: nextRegion,
      viewZone: nextZone,
      layout,
      topology,
      validation,
      inspectPos: keepInspect,
      inspection: keptInspection,
      tick: sessionLayout.tick,
      worldSecs: sessionLayout.world_secs,
      paused: sessionLayout.paused,
      speed: sessionLayout.speed,
      favoriteItems: sessionLayout.favorite_items ?? [],
      layers: resetLayers
        ? defaultLayersFor(capabilities)
        : normalizeLayers({
            ...s.layers,
            pipe: capabilities.pipes && s.layers.pipe,
            gas: capabilities.gas && s.layers.gas,
            formation: capabilities.formation && s.layers.formation,
          }),
      cameraCommand: keepView
        ? s.cameraCommand
        : { id: ++cameraSeq, kind: 'fit' },
    }));

    // 重连后若视角或设备检视与默认值不一致，主动重新订阅以恢复帧投影。
    if (
      syncViewOnMismatch &&
      transport.isOpen() &&
      (keepInspect !== null ||
        (keepView &&
          (nextRegion !== sessionLayout.default_region ||
            nextZone !== sessionLayout.default_zone)))
    ) {
      const seq = beginInspect(keepInspect);
      void transport
        .send({
          type: 'subscribe',
          region: nextRegion,
          zone: nextZone,
          inspect: keepInspect,
        })
        .then(() => {
          if (seq !== inspectSeq) return;
          inspectAckedSeq = seq;
        })
        .catch((err: unknown) => {
          if (keepInspect) {
            failInspect(
              seq,
              keepInspect,
              err instanceof Error ? err.message : '读取对象运行状态失败',
            );
          }
        });
    }
  };

  return {
    wsStatus: 'idle',
    session: null,
    sessionReady: false,
    viewRegion: null,
    viewZone: null,
    layout: null,
    topology: null,
    validation: null,
    inspectPos: null,
    inspection: { status: 'idle' },

    tick: 0,
    worldSecs: 0,
    paused: false,
    speed: 1,
    powerGenW: 0,
    powerDemandW: 0,
    powerOutage: false,
    warehouse: {},
    warehouseCap: 0,
    favoriteItems: [],
    inTransitCount: 0,
    notice: null,

    layers: { ...DEFAULT_LAYERS },
    cameraCommand: null,

    warehouseOpen: false,
    warehouseError: null,
    warehouseBusy: false,
    saves: [],
    savesLoading: false,
    savesError: null,
    saveDetails: {},
    saveDetailLoading: {},
    saveDetailErrors: {},
    actionBusy: false,
    actionError: null,
    appExited: false,
    canQuitApp: null,

    connect: () => {
      transport.connect();
    },

    disconnect: () => {
      inspectSeq += 1;
      inspectAckedSeq = 0;
      clearInspectTimer();
      transport.disconnect();
      clearSimFrameBuffer();
    },

    clearNotice: () => set({ notice: null }),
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

    setWarehouseOpen: (open) =>
      set((s) => ({
        warehouseOpen: open,
        warehouseError: open ? null : s.warehouseError,
      })),
    toggleWarehouse: () =>
      set((s) => {
        const open = !s.warehouseOpen;
        return { warehouseOpen: open, warehouseError: open ? null : s.warehouseError };
      }),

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
      const seq = (saveDetailRequestSeq.get(saveId) ?? 0) + 1;
      saveDetailRequestSeq.set(saveId, seq);
      set((s) => {
        const saveDetailErrors = { ...s.saveDetailErrors };
        delete saveDetailErrors[saveId];
        return {
          saveDetailLoading: { ...s.saveDetailLoading, [saveId]: true },
          saveDetailErrors,
        };
      });
      try {
        const detail = await fetchGameSaveDetail(saveId);
        if (saveDetailRequestSeq.get(saveId) !== seq) return null;
        set((s) => ({
          saveDetails: { ...s.saveDetails, [saveId]: detail },
          saveDetailLoading: { ...s.saveDetailLoading, [saveId]: false },
          saveDetailErrors: Object.fromEntries(
            Object.entries(s.saveDetailErrors).filter(([id]) => id !== saveId),
          ),
        }));
        return detail;
      } catch (err) {
        if (saveDetailRequestSeq.get(saveId) !== seq) return null;
        set((s) => {
          const saveDetailErrors = { ...s.saveDetailErrors };
          saveDetailErrors[saveId] =
            err instanceof Error ? err.message : '读取保存点列表失败';
          return {
            saveDetailLoading: { ...s.saveDetailLoading, [saveId]: false },
            saveDetailErrors,
          };
        });
        return null;
      }
    },

    createAndOpenSave: async (req) => {
      set({ actionBusy: true, actionError: null });
      try {
        const created = await createGameSave({ ...req, load: true });
        if (created.session) {
          applySessionLayout(created.session, false);
        }
        await get().refreshSaves();
        set({
          actionBusy: false,
          warehouseOpen: false,
          notice: '已创建并进入新存档',
        });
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
        const sessionLayout = await loadGameSession({
          save_id: saveId,
          snapshot_id: snapshotId,
          paused: false,
        });
        applySessionLayout(sessionLayout, false);
        set({
          actionBusy: false,
          warehouseOpen: false,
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
        const res = await saveGameSession({ label: opts?.label });
        set((s) => {
          // 仅当响应会话标识仍匹配当前活跃会话时才回写，防止迟到响应污染切档后的新会话
          if (!s.session || s.session.session_id !== res.session_id) {
            return { actionBusy: false };
          }
          return {
            actionBusy: false,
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
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '保存存档失败',
        });
        return false;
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
          actionError: err instanceof Error ? err.message : '删除保存点失败',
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
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '退出游戏失败',
        });
        return false;
      }
    },

    quitApp: async () => {
      if (get().canQuitApp !== true) return false;
      set({ actionBusy: true, actionError: null });
      try {
        await quitGameApp();
        get().disconnect();
        set({
          actionBusy: false,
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
          actionBusy: false,
          actionError: err instanceof Error ? err.message : '结束游戏失败',
        });
        return false;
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
      const capabilities = layerCapabilitiesFor(region);
      const regionChanged = get().viewRegion !== region;

      clearInspectTimer();
      inspectSeq += 1;
      inspectAckedSeq = 0;
      set((s) => ({
        viewRegion: region,
        viewZone: nextZone,
        layout,
        topology,
        validation,
        inspectPos: null,
        inspection: { status: 'idle' },
        layers: regionChanged
          ? defaultLayersFor(capabilities)
          : normalizeLayers({
              ...s.layers,
              pipe: capabilities.pipes && s.layers.pipe,
              gas: capabilities.gas && s.layers.gas,
              formation: capabilities.formation && s.layers.formation,
            }),
        cameraCommand: { id: ++cameraSeq, kind: 'fit' },
      }));

      void transport
        .send({
          type: 'subscribe',
          region,
          zone: nextZone,
          inspect: null,
        })
        .catch((err: unknown) => {
          set({
            actionError: err instanceof Error ? err.message : '切换视图失败',
          });
        });
    },

    setInspect: (pos) => {
      const state = get();
      const same =
        (state.inspectPos === null && pos === null) ||
        (pos !== null && samePos(state.inspectPos, pos));
      if (same) {
        if (pos === null) return;
        if (state.inspection.status === 'loading' || state.inspection.status === 'ready') {
          return;
        }
      }

      const seq = beginInspect(pos);
      if (pos === null) {
        if (state.viewRegion && state.viewZone && transport.isOpen()) {
          void transport
            .send({
              type: 'subscribe',
              region: state.viewRegion,
              zone: state.viewZone,
              inspect: null,
            })
            .catch(() => {});
        }
        return;
      }
      if (!state.viewRegion || !state.viewZone) {
        failInspect(seq, pos, '当前未打开可检视的基地');
        return;
      }
      if (!transport.isOpen()) {
        failInspect(seq, pos, '实时连接未就绪，请稍后重试');
        return;
      }
      void transport
        .send({
          type: 'subscribe',
          region: state.viewRegion,
          zone: state.viewZone,
          inspect: pos,
        })
        .then(() => {
          if (seq !== inspectSeq || !samePos(get().inspectPos, pos)) return;
          inspectAckedSeq = seq;
        })
        .catch((err: unknown) => {
          failInspect(
            seq,
            pos,
            err instanceof Error ? err.message : '读取对象运行状态失败',
          );
        });
    },

    setPlayback: async (paused, speed) => {
      try {
        await transport.send({ type: 'playback', paused, speed });
      } catch (err) {
        set({
          actionError: err instanceof Error ? err.message : '播放控制失败',
        });
      }
    },

    stepTicks: async (ticks) => {
      try {
        await transport.send({ type: 'step', ticks });
      } catch (err) {
        set({
          actionError: err instanceof Error ? err.message : '手动步进失败',
        });
      }
    },

    adjustWarehouse: async (item, payload) => {
      set({ warehouseBusy: true, warehouseError: null });
      try {
        await transport.send({
          type: 'adjust_warehouse',
          region: payload.region ?? get().viewRegion ?? undefined,
          item,
          set: payload.set,
          delta: payload.delta,
        });
        set({ warehouseBusy: false });
      } catch (err) {
        const message =
          err instanceof Error ? err.message : '调节仓库库存失败';
        set({ warehouseBusy: false, warehouseError: message, actionError: message });
      }
    },

    setFavoriteItem: async (item, favorite) => {
      try {
        await transport.send({
          type: 'set_favorite_item',
          item,
          favorite,
        });
      } catch (err) {
        set({
          actionError:
            err instanceof Error ? err.message : '收藏操作失败',
        });
      }
    },

    toggleLayer: (key) =>
      set((s) => ({ layers: toggleLayerVisibility(s.layers, key) })),

    setLayers: (layers) => set({ layers: normalizeLayers(layers) }),

    requestFit: () =>
      set({ cameraCommand: { id: ++cameraSeq, kind: 'fit' } }),

    applyServerMessage: (msg) => {
      switch (msg.type) {
        case 'idle': {
          clearSimFrameBuffer();
          clearInspectTimer();
          inspectSeq += 1;
          inspectAckedSeq = 0;
          set({
            session: null,
            sessionReady: true,
            viewRegion: null,
            viewZone: null,
            layout: null,
            topology: null,
            validation: null,
            inspectPos: null,
            inspection: { status: 'idle' },
            inTransitCount: 0,
            warehouse: {},
            favoriteItems: [],
          });
          return;
        }
        case 'layout': {
          applySessionLayout(msg, true);
          return;
        }
        case 'frame': {
          const simFrame: SimFrame = msg;
          const current = get().session;
          if (
            !current ||
            current.session_id !== simFrame.session_id ||
            current.layout_rev !== simFrame.layout_rev
          ) {
            return;
          }
          writeSimFrameBuffer(simFrame);
          const target = get().inspectPos;
          const detail = simFrame.inspected;
          let inspection: InspectionState | undefined;
          if (target) {
            if (
              detail &&
              detail.region === simFrame.region &&
              detail.zone === simFrame.zone &&
              samePos(detail.pos, target)
            ) {
              clearInspectTimer();
              inspection = { status: 'ready', pos: target, detail };
            } else if (
              inspectAckedSeq === inspectSeq &&
              (get().inspection.status === 'loading' || get().inspection.status === 'ready')
            ) {
              clearInspectTimer();
              inspection = {
                status: 'unsupported',
                pos: target,
                message: '该对象没有可展示的实时运行详情',
              };
            }
          }
          set({
            tick: simFrame.tick,
            worldSecs: simFrame.world_secs,
            paused: simFrame.paused,
            speed: simFrame.speed,
            powerGenW: simFrame.power_generation_w,
            powerDemandW: simFrame.power_demand_w,
            powerOutage: simFrame.power_outage,
            warehouse: simFrame.warehouse,
            warehouseCap: simFrame.warehouse_cap,
            inTransitCount: simFrame.cell_items.length,
            ...(inspection ? { inspection } : {}),
          });
          return;
        }
        case 'ack': {
          if (!transport.resolveAck(msg.req_id, msg.ok, msg.error)) {
            if (!msg.ok && msg.error) {
              set({ actionError: msg.error });
            }
          }
          return;
        }
        case 'auto_saved': {
          set((s) =>
            s.session?.save_id === msg.save_id
              ? {
                  notice: `自动存档完成（${formatWorldClock(Math.floor(msg.tick / SIM_TICKS_PER_SEC))}）`,
                }
              : {},
          );
          void get().refreshSaves();
          if (get().saveDetails[msg.save_id]) {
            void get().loadSaveDetail(msg.save_id);
          }
          return;
        }
        case 'favorite_items': {
          set({ favoriteItems: msg.items });
          return;
        }
        case 'pong':
          return;
      }
    },
  };
});
