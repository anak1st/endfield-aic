/**
 * 面向 2Hz 实时仿真的非响应式高频帧缓冲区。
 *
 * 每秒 2 拍的全图传送带/管道在途物品与设备状态摘要直接写入本缓冲区，
 * 由 PixiJS 8 渲染循环按 `version` 增量读取并绘制，不经过 React / Zustand 重渲染。
 */

import type {
  CellItemFrame,
  DepartedItemFrame,
  DeviceStatusFrame,
  FormationFrame,
  SimFrame,
} from '@/domain/model/game';
import { SIM_TICK_MS } from '@/domain/layout/simMotion';

export interface SimFrameBuffer {
  /** 是否处于实时游戏渲染激活态。 */
  active: boolean;
  /** 帧写入代次（每次写入递增，渲染层据此判断是否需要重绘动态层）。 */
  version: number;
  /** 当前帧所属地区标识。 */
  region: string;
  /** 当前帧所属基地 `zone`。 */
  zone: string;
  /** 当前统一世界拍号。 */
  tick: number;
  /** 本帧写入本地时钟时间戳（毫秒）。 */
  receivedAtMs: number;
  /** 最新一帧是否处于暂停态；暂停时在途物品动画停在当前相位。 */
  paused: boolean;
  /** 最新一帧的播放倍速（1 / 2 / 4），用于把本地流逝时间换算成视觉拍。 */
  speed: number;
  /** 视觉拍锚点（可含小数），由帧拍号与同拍续接的进度组成。 */
  visualTick: number;
  /** 视觉拍锚点对应的本地时钟时间戳（毫秒）。 */
  visualAtMs: number;
  /** 当前基地非空物流格槽在途物品列表。 */
  cellItems: CellItemFrame[];
  /** 当前基地本拍刚离开连续路径段尾格的物品事件列表。 */
  departedItems: DepartedItemFrame[];
  /** 当前基地状态设备运行状态摘要。 */
  deviceStatuses: DeviceStatusFrame[];
  /** 当前基地的 5×5 阵列虚拟设备状态。 */
  formations: FormationFrame[];
}

export const simFrameBuffer: SimFrameBuffer = {
  active: false,
  version: 0,
  region: '',
  zone: '',
  tick: 0,
  receivedAtMs: 0,
  paused: false,
  speed: 1,
  visualTick: 0,
  visualAtMs: 0,
  cellItems: [],
  departedItems: [],
  deviceStatuses: [],
  formations: [],
};

/** 读取当前本地时钟时间戳（毫秒）。 */
function clockNow(): number {
  return typeof performance !== 'undefined' ? performance.now() : Date.now();
}

/** 写入最新一帧服务端推送的 2Hz 实时动态帧。 */
export function writeSimFrameBuffer(frame: SimFrame, nowMs = clockNow()): void {
  const sameView =
    simFrameBuffer.active &&
    simFrameBuffer.region === frame.region &&
    simFrameBuffer.zone === frame.zone;
  // 同一拍内可能收到多条帧（暂停、倍速、命令回执），保留已经走过的分数拍进度，避免回跳
  const carriedTicks =
    sameView && frame.tick === simFrameBuffer.tick
      ? sampleSimElapsedTicks(nowMs)
      : 0;

  simFrameBuffer.active = true;
  simFrameBuffer.version += 1;
  simFrameBuffer.region = frame.region;
  simFrameBuffer.zone = frame.zone;
  simFrameBuffer.tick = frame.tick;
  simFrameBuffer.receivedAtMs = nowMs;
  simFrameBuffer.paused = frame.paused;
  simFrameBuffer.speed = frame.speed;
  simFrameBuffer.visualTick = frame.tick + carriedTicks;
  simFrameBuffer.visualAtMs = nowMs;
  simFrameBuffer.cellItems = frame.cell_items;
  simFrameBuffer.departedItems = frame.departed_items ?? [];
  simFrameBuffer.deviceStatuses = frame.device_statuses;
  simFrameBuffer.formations = frame.formations;
}

/** 运行态下允许本地插值外推的最大帧龄（毫秒）；超时视为同步陈旧并冻结插值。 */
export const SIM_FRAME_STALE_MS = 2500;

/** 判断当前实时帧在运行态下是否仍处于有效新鲜窗口内。 */
export function isSimFrameFresh(
  nowMs: number,
  maxAgeMs = SIM_FRAME_STALE_MS,
): boolean {
  if (!simFrameBuffer.active) return false;
  if (simFrameBuffer.paused) return true;
  return nowMs - simFrameBuffer.receivedAtMs <= maxAgeMs;
}

/**
 * 当前视觉拍相对最近一帧权威拍号已推进的拍数（可含小数）。
 *
 * 暂停时返回同拍续接留下的分数进度；帧流中断时由格内进度函数把进度钳到离开边界。
 */
export function sampleSimElapsedTicks(nowMs: number): number {
  if (!simFrameBuffer.active) return 0;
  const carriedTicks = simFrameBuffer.visualTick - simFrameBuffer.tick;
  if (simFrameBuffer.paused) return Math.max(0, carriedTicks);
  const elapsedTicks =
    ((nowMs - simFrameBuffer.visualAtMs) / SIM_TICK_MS) * simFrameBuffer.speed;
  return Math.max(0, carriedTicks + elapsedTicks);
}

/** 退出游戏或切换到静态蓝图预览时清空高频帧缓冲区。 */
export function clearSimFrameBuffer(): void {
  if (!simFrameBuffer.active && simFrameBuffer.cellItems.length === 0) return;
  simFrameBuffer.active = false;
  simFrameBuffer.version += 1;
  simFrameBuffer.region = '';
  simFrameBuffer.zone = '';
  simFrameBuffer.tick = 0;
  simFrameBuffer.paused = false;
  simFrameBuffer.speed = 1;
  simFrameBuffer.visualTick = 0;
  simFrameBuffer.visualAtMs = 0;
  simFrameBuffer.cellItems = [];
  simFrameBuffer.departedItems = [];
  simFrameBuffer.deviceStatuses = [];
  simFrameBuffer.formations = [];
}
