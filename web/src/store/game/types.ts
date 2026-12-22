/**
 * 游戏状态中心共享类型定义与无副作用辅助函数（供会话、存档、视口切片共用）。
 */

import { BUILDING_MAP, REGION_MAP } from '@/domain/catalog/data';
import {
  type ResolvedBaseLayout,
  resolveBaseLayout,
} from '@/domain/layout/geometry';
import type { LayerCapabilities } from '@/domain/layout/layers';
import {
  type StaticTopology,
  buildStaticTopology,
} from '@/domain/layout/topology';
import type { Direction, PortKind } from '@/domain/model/catalog';
import type { ValidationReport } from '@/domain/model/factory';
import type {
  BuildingConfigPatch,
  CreateSaveRequest,
  DeviceBufferPool,
  DeviceItemTransferOp,
  DeviceRuntimeDetail,
  GameSaveDetail,
  GameSaveSummary,
  ServerMessage,
  SessionLayout,
} from '@/domain/model/game';
import type { CameraCommand, LayerVisibility } from '@/domain/model/viewport';
import type { WsConnectionStatus } from '@/services/gameTransport';

export type { WsConnectionStatus };

/** 打开对象检视后等待详情帧的最长时间（毫秒）。 */
export const INSPECT_DETAIL_TIMEOUT_MS = 5000;

/** 异步写操作作用域：用于避免并发动作互相提前清零 busy 态。 */
export type ActionBusyScope = 'session' | 'saves';

/** 当前检视对象的加载状态；只有 `loading` 表示仍在等待服务端详情。 */
export type InspectionState =
  | { status: 'idle' }
  | { status: 'loading'; pos: [number, number] }
  | { status: 'ready'; pos: [number, number]; detail: DeviceRuntimeDetail }
  | { status: 'unsupported'; pos: [number, number]; message: string }
  | { status: 'error'; pos: [number, number]; message: string };

/** 实时会话与 WebSocket 同步切片。 */
export interface GameSessionSlice {
  wsStatus: WsConnectionStatus;
  session: SessionLayout | null;
  /** 是否已完成本轮连接的首个会话同步（收到布局或空闲通知）。 */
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

  connect: () => void;
  disconnect: () => void;
  clearNotice: () => void;
  selectView: (region: string, zone?: string) => void;
  setInspect: (pos: [number, number] | null) => void;
  setPlayback: (paused?: boolean, speed?: 1 | 2 | 4) => Promise<void>;
  stepTicks: (ticks: number) => Promise<void>;
  adjustWarehouse: (
    item: string,
    payload: { set?: number; delta?: number; region?: string },
  ) => Promise<void>;
  setFavoriteItem: (item: string, favorite: boolean) => Promise<void>;
  placeBuilding: (params: {
    kind: string;
    pos: [number, number];
    rot: number;
  }) => Promise<boolean>;
  moveBuilding: (params: {
    pos: [number, number];
    kind?: string;
    newPos: [number, number];
    newRot: number;
  }) => Promise<boolean>;
  deleteBuilding: (params: {
    pos: [number, number];
    kind?: string;
  }) => Promise<boolean>;
  updateBuildingConfig: (params: {
    pos: [number, number];
    kind?: string;
    patch: BuildingConfigPatch;
  }) => Promise<boolean>;
  transferDeviceItem: (params: {
    pos: [number, number];
    pool: DeviceBufferPool;
    op: DeviceItemTransferOp;
  }) => Promise<boolean>;
  placePath: (params: {
    channel: PortKind;
    dirIn: Direction;
    dirOut: Direction;
    pts: [number, number][];
  }) => Promise<boolean>;
  deletePathCell: (params: {
    channel: PortKind;
    cell: [number, number];
  }) => Promise<boolean>;
  deletePathSegment: (params: {
    channel: PortKind;
    cell: [number, number];
  }) => Promise<boolean>;
  setConduitLink: (params: {
    inletPos: [number, number];
    outletPos: [number, number];
  }) => Promise<boolean>;
  removeConduitLink: (pos: [number, number]) => Promise<boolean>;
  applyServerMessage: (msg: ServerMessage) => void;
}

/** 视口图层、相机控制与局内仓库弹窗切片。 */
export interface GameViewportSlice {
  layers: LayerVisibility;
  cameraCommand: CameraCommand | null;
  warehouseOpen: boolean;
  /** 最近一次仓库调节的错误；在仓库弹窗内展示，不受遮罩影响。 */
  warehouseError: string | null;
  /** 是否有一条仓库调节命令正在等待服务端回执。 */
  warehouseBusy: boolean;

  setWarehouseOpen: (open: boolean) => void;
  toggleWarehouse: () => void;
  toggleLayer: (key: keyof LayerVisibility) => void;
  setLayers: (layers: LayerVisibility) => void;
  requestFit: () => void;
}

/** 多存档管理与宿主生命周期切片。 */
export interface GameSavesSlice {
  saves: GameSaveSummary[];
  savesLoading: boolean;
  savesError: string | null;
  saveDetails: Record<string, GameSaveDetail>;
  /** 各存档详情请求的加载状态，用于区分「读取中」和「读取失败」。 */
  saveDetailLoading: Record<string, boolean>;
  /** 各存档详情最近一次失败原因；重新请求或成功时清除。 */
  saveDetailErrors: Record<string, string>;
  /** 按作用域隔离的写操作忙碌态。 */
  busyScopes: Record<ActionBusyScope, boolean>;
  /** 是否有任意写操作处于进行中（由 `busyScopes` 汇总）。 */
  actionBusy: boolean;
  actionError: string | null;
  appExited: boolean;
  /** 是否允许结束宿主应用；`null` 表示能力尚未加载完成，按不可用处理。 */
  canQuitApp: boolean | null;

  clearActionError: () => void;
  clearSavesError: () => void;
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
}

export type GameState = GameSessionSlice & GameViewportSlice & GameSavesSlice;

/** 切片间的内部协作回调（不暴露为公开状态）。 */
export interface GameStoreInternals {
  nextCameraSeq: () => number;
  applySessionLayout: (
    sessionLayout: SessionLayout,
    syncViewOnMismatch: boolean,
  ) => void;
}

/** 判断两个网格坐标是否相同。 */
export function samePos(
  left: readonly [number, number] | null,
  right: readonly [number, number] | null,
): boolean {
  return (
    left !== null &&
    right !== null &&
    left[0] === right[0] &&
    left[1] === right[1]
  );
}

/** 读取地区能力；未知地区按支持处理，避免错误地隐藏可选图层。 */
export function layerCapabilitiesFor(regionId: string): LayerCapabilities {
  const region = REGION_MAP.get(regionId);
  return {
    pipes: region?.supports_pipes ?? true,
    gas: region?.supports_gas_environment ?? true,
    formation: region?.supports_formations ?? true,
  };
}

/** 按指定地区与基地从 `SessionLayout` 展开 2D 几何、拓扑与静态校验报告。 */
export function resolveViewData(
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
  const validation = regSnap.validations.find((v) => v.zone === zone) ?? null;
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
