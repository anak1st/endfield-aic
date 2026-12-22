/**
 * 实时游戏模式跨边界类型定义（对应 `aic-server` 多存档与正交 WS 协议）。
 */

import type {
  BuildingMode,
  Direction,
  EnvironmentKind,
  FormationKind,
  FormationPolarity,
  PortKind,
} from '@/domain/model/catalog';
import type { BaseFactory, ValidationReport } from '@/domain/model/factory';

/** 仿真引擎固定步长（每拍 0.5 秒，对应 `aic_sim::TICKS_PER_SEC`）。 */
export const SIM_TICKS_PER_SEC = 2;

/** 单次保存记录来源：手动保存永久保留，自动存档每 10 分钟触发、上限 10 份滚动清理。 */
export type SaveSnapshotKind = 'manual' | 'auto';

/** 新建存档时单个地区的初始化来源。 */
export type SaveSeedMode = 'blank' | 'blueprint';

/** 第一层：游戏存档槽位元信息。 */
export interface SaveSlotMeta {
  version: number;
  id: string;
  name: string;
  created_at_ms: number;
  updated_at_ms: number;
}

/** 单个地区在快照元数据中的轻量概况。 */
export interface SnapshotRegionSummary {
  region_name: string;
  base_count: number;
  building_count: number;
  warehouse_item_kinds: number;
}

/** 第二层：单次时间线保存点元信息。 */
export interface SnapshotMeta {
  version: number;
  id: string;
  seq: number;
  kind: SaveSnapshotKind;
  label?: string;
  created_at_ms: number;
  tick: number;
  world_secs: number;
  active_region: string;
  active_zones: Record<string, string>;
  regions: Record<string, SnapshotRegionSummary>;
}

/** 第一层存档槽位列表摘要条目（支持单条损坏目录隔离）。 */
export interface GameSaveSummary {
  id: string;
  name: string;
  created_at_ms: number;
  updated_at_ms: number;
  snapshot_count: number;
  latest?: SnapshotMeta;
  valid: boolean;
  error?: string;
}

/** 单个游戏存档详情（槽位元信息 + 全部第二层时间线快照列表）。 */
export interface GameSaveDetail {
  slot: SaveSlotMeta;
  snapshots: SnapshotMeta[];
}

/** `POST /api/saves` 创建整游存档请求体。 */
export interface CreateSaveRequest {
  name?: string;
  active_region?: string;
  seed?: SaveSeedMode;
  region_seeds?: Record<string, SaveSeedMode>;
  load?: boolean;
  paused?: boolean;
}

/** `POST /api/saves` 创建整游存档响应体。 */
export interface CreateSaveResponse {
  slot: SaveSlotMeta;
  snapshot: SnapshotMeta;
  session?: SessionLayout;
}

/** `POST /api/session/save` 响应体。 */
export interface SaveSessionResponse {
  session_id: string;
  slot: SaveSlotMeta;
  snapshot: SnapshotMeta;
}

/** 单个设备在当前拍的实时视觉运行状态。 */
export type DeviceRunStatus =
  | 'working'
  | 'idle'
  | 'blocked'
  | 'unpowered'
  | 'disabled'
  | 'passive';

/** 单个非空物流格槽（传送带或管道）的 2Hz 帧条目。 */
export interface CellItemFrame {
  channel: 'belt' | 'pipe';
  x: number;
  y: number;
  item: string;
  cooldown: number;
}

/** 刚离开连续路径段尾格进入下游设备或功能件的物品事件。 */
export interface DepartedItemFrame {
  channel: 'belt' | 'pipe';
  x: number;
  y: number;
  item: string;
}

/** 当前订阅基地内单台设备的简明状态摘要。 */
export interface DeviceStatusFrame {
  pos: [number, number];
  kind: string;
  status: DeviceRunStatus;
}

/** 设备内部单个物品槽的实时数量。 */
export interface SlotItemFrame {
  item: string;
  count: number;
}

/** 配方通道停滞或未推进时的精确根因（按唯一优先级判定）。 */
export type ChannelHaltReason =
  | 'disabled'
  | 'unpowered'
  | 'output_blocked'
  | 'missing_activation'
  | 'missing_environment'
  | 'missing_inputs';

/** 设备内部单条加工或发电通道的实时进度。 */
export interface ChannelProgressFrame {
  recipe: string;
  remaining_ticks: number;
  total_ticks: number;
  /** 停滞原因；`null` 或省略表示正在正常推进。 */
  halt?: ChannelHaltReason | null;
  /** 当 `halt === 'missing_inputs'` 时列出具体数量不足的原料标识。 */
  missing_inputs?: string[];
}

/** 设备可受环境影响的类别与当前环境状态。 */
export interface DeviceEnvironmentFrame {
  /** 环境类别。 */
  kind: EnvironmentKind;
  /** 当前是否处于该环境。 */
  active: boolean;
}

/** 阵列的类型与有效阶数。 */
export interface FormationStateFrame {
  kind: FormationKind;
  layers: number;
}

/** 一片 5×5 阵列虚拟设备的实时状态。 */
export interface FormationFrame {
  /** 阵列区矩形 `[x, y, width, height]`。 */
  rect: [number, number, number, number];
  /** 全部已放置来源决定的理论状态。 */
  theoretical: FormationStateFrame;
  /** 当前未关闭且已激活的来源决定的实际状态；未运行为 `null`。 */
  actual: FormationStateFrame | null;
  /** 落入阵列区的地面传送带格数量。 */
  belt_cell_count: number;
  /** 该阵列区当前或最近缓存过的转化通道列表。 */
  channels?: ChannelProgressFrame[];
}

/** 所有设备实时详情的公共身份信息。 */
interface DeviceRuntimeDetailBase {
  region: string;
  zone: string;
  pos: [number, number];
  kind: string;
}

/** 有状态生产、发电、仓储或静态设备的完整实时内部详情。 */
export interface MachineRuntimeDetail extends DeviceRuntimeDetailBase {
  detail_kind: 'device';
  status: DeviceRunStatus;
  activated: boolean;
  inputs: SlotItemFrame[];
  outputs: SlotItemFrame[];
  channels: ChannelProgressFrame[];
  environments: DeviceEnvironmentFrame[];
  /** 最近 10 秒实际激活消耗换算速度（6/min 步进）；无激活槽位为 `null`。 */
  activation_speed_per_min: number | null;
}

/** 1×1 物流节点功能类别。 */
export type LogisticsNodeKind =
  | 'belt_segment'
  | 'pipe_segment'
  | 'splitter'
  | 'converger'
  | 'connector_ns'
  | 'connector_ew'
  | 'admission';

/** 单条 1×1 物流功能件通道的实时运行态。 */
export interface LogisticsChannelRuntimeDetail {
  kind: LogisticsNodeKind;
  /** 当前位于该单格槽位的物品；空格为 `null`。 */
  item: string | null;
  /** 配有定量上限时，累计已放行件数。 */
  total_passed?: number;
}

/** 1×1 物流功能件的完整实时内部详情（桥接器包含两条独立通道）。 */
export interface LogisticsRuntimeDetail extends DeviceRuntimeDetailBase {
  detail_kind: 'logistics';
  channel: 'belt' | 'pipe';
  channels: LogisticsChannelRuntimeDetail[];
}

/** 全部设备（含有状态设备与 1×1 物流功能件）的统一实时详情。 */
export type DeviceRuntimeDetail =
  | MachineRuntimeDetail
  | LogisticsRuntimeDetail;

/** 按当前视角投影的轻量化 2Hz 实时动态帧。 */
export interface SimFrame {
  session_id: string;
  tick: number;
  world_secs: number;
  layout_rev: number;
  paused: boolean;
  speed: 1 | 2 | 4;
  region: string;
  zone: string;
  power_generation_w: number;
  power_demand_w: number;
  power_outage: boolean;
  cell_items: CellItemFrame[];
  departed_items?: DepartedItemFrame[];
  device_statuses: DeviceStatusFrame[];
  formations: FormationFrame[];
  warehouse: Record<string, number>;
  warehouse_cap: number;
  inspected?: DeviceRuntimeDetail;
}

/** 单个物品一分钟内的实际生产、消耗速率（件/分钟）。 */
export interface ProductionRate {
  produced_per_min: number;
  consumed_per_min: number;
}

/** 一档生产消耗历史曲线，三个数组逐点对齐。 */
export interface ProductionSeries {
  end_ticks: number[];
  produced_per_min: number[];
  consumed_per_min: number[];
}

/** 单个物品在现状、理论与三档历史中的产耗速率。 */
export interface ProductionItemReport {
  item: string;
  /** 最近一个已结算的一分钟桶内的实际产耗。 */
  actual: ProductionRate;
  /** 设备近期配方缓存、外部供源与配额、特殊终端及阵列共享池的满速折算。 */
  theoretical: ProductionRate;
  series_60m: ProductionSeries;
  series_24h: ProductionSeries;
  series_7d: ProductionSeries;
}

/** 当前会话某地区的生产报表。 */
export interface ProductionReport {
  session_id: string;
  region: string;
  region_name: string;
  tick: number;
  paused: boolean;
  completed_minutes: number;
  items: ProductionItemReport[];
}

/** 单个地区在会话静态布局骨架中的布局与校验视图。 */
export interface SessionRegionLayout {
  region: string;
  region_name: string;
  default_zone: string;
  ordered_zones: string[];
  bases: Record<string, BaseFactory>;
  validations: ValidationReport[];
}

/** 当前活跃整游会话的静态布局骨架。 */
export interface SessionLayout {
  session_id: string;
  save_id?: string;
  save_name: string;
  layout_rev: number;
  default_region: string;
  default_zone: string;
  paused: boolean;
  speed: 1 | 2 | 4;
  tick: number;
  world_secs: number;
  regions: Record<string, SessionRegionLayout>;
  /** 当前存档收藏的物品。 */
  favorite_items: string[];
}

/** 单基地静态布局增量更新消息（局内实时编辑后推送，不重置视角与相机）。 */
export interface BaseLayoutUpdate {
  session_id: string;
  layout_rev: number;
  region: string;
  zone: string;
  factory: BaseFactory;
  validation: ValidationReport;
}

/** 设备内部可手动存取的缓存池目标。 */
export type DeviceBufferPool = 'input' | 'output';

/** 单台建筑配置增量补丁（省略字段不变，`null` 表示清空）。 */
export interface BuildingConfigPatch {
  disabled?: boolean;
  mode?: BuildingMode | null;
  item?: string | null;
  rate?: number | null;
  limit?: number | null;
  storage_mode?: boolean;
  auto_clear?: boolean;
  outputs?: Record<string, string | null>;
  source?: string | null;
  sink?: boolean;
  formations?: FormationPolarity[];
}

/** 在地区共享总仓与设备缓存槽之间手动塞料、取料或清空槽位的操作载荷。 */
export type DeviceItemTransferOp =
  | { action: 'deposit'; item: string; count: number }
  | { action: 'withdraw'; item: string; count: number }
  | { action: 'clear'; item: string };

/** 服务端经 WebSocket 下行发送的有序事件消息。 */
export type ServerMessage =
  | { type: 'idle' }
  | ({ type: 'layout' } & SessionLayout)
  | ({ type: 'layout_updated' } & BaseLayoutUpdate)
  | ({ type: 'frame' } & SimFrame)
  | {
      type: 'ack';
      req_id?: string;
      ok: boolean;
      error?: string;
      layout_rev?: number;
    }
  | {
      type: 'auto_saved';
      save_id: string;
      snapshot_id: string;
      tick: number;
    }
  | { type: 'favorite_items'; items: string[] }
  | { type: 'pong' };

/** 客户端经 WebSocket 上行发送的局内订阅与操作命令。 */
export type ClientMessage =
  | {
      type: 'subscribe';
      req_id?: string;
      region: string;
      zone?: string;
      inspect?: [number, number] | null;
    }
  | {
      type: 'playback';
      req_id?: string;
      paused?: boolean;
      speed?: 1 | 2 | 4;
    }
  | {
      type: 'step';
      req_id?: string;
      ticks: number;
    }
  | {
      type: 'adjust_warehouse';
      req_id?: string;
      region?: string;
      item: string;
      set?: number;
      delta?: number;
    }
  | {
      type: 'set_favorite_item';
      req_id?: string;
      item: string;
      favorite: boolean;
    }
  | {
      type: 'place_building';
      req_id?: string;
      region: string;
      zone: string;
      kind: string;
      pos: [number, number];
      rot: number;
    }
  | {
      type: 'move_building';
      req_id?: string;
      region: string;
      zone: string;
      pos: [number, number];
      kind?: string;
      new_pos: [number, number];
      new_rot: number;
    }
  | {
      type: 'delete_building';
      req_id?: string;
      region: string;
      zone: string;
      pos: [number, number];
      kind?: string;
    }
  | {
      type: 'update_building_config';
      req_id?: string;
      region: string;
      zone: string;
      pos: [number, number];
      kind?: string;
      patch: BuildingConfigPatch;
    }
  | ({
      type: 'transfer_device_item';
      req_id?: string;
      region: string;
      zone: string;
      pos: [number, number];
      pool: DeviceBufferPool;
    } & DeviceItemTransferOp)
  | {
      type: 'place_path';
      req_id?: string;
      region: string;
      zone: string;
      channel: PortKind;
      dir_in: Direction;
      dir_out: Direction;
      pts: [number, number][];
    }
  | {
      type: 'delete_path_cell';
      req_id?: string;
      region: string;
      zone: string;
      channel: PortKind;
      cell: [number, number];
    }
  | {
      type: 'delete_path_segment';
      req_id?: string;
      region: string;
      zone: string;
      channel: PortKind;
      cell: [number, number];
    }
  | {
      type: 'set_conduit_link';
      req_id?: string;
      region: string;
      zone: string;
      inlet_pos: [number, number];
      outlet_pos: [number, number];
    }
  | {
      type: 'remove_conduit_link';
      req_id?: string;
      region: string;
      zone: string;
      pos: [number, number];
    }
  | { type: 'ping' };
