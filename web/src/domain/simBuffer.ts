/**
 * 面向 2Hz 实时仿真的非响应式高频帧缓冲区。
 *
 * 每秒 2 拍的全图传送带/管道在途物品与设备状态摘要直接写入本缓冲区，
 * 由 PixiJS 8 渲染循环按 `version` 增量读取并绘制，不经过 React / Zustand 重渲染。
 */

import type {
  CellItemFrame,
  DeviceStatusFrame,
  SimFrame,
} from '@/domain/gameTypes';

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
  /** 当前基地非空物流格槽在途物品列表。 */
  cellItems: CellItemFrame[];
  /** 当前基地状态设备运行状态摘要。 */
  deviceStatuses: DeviceStatusFrame[];
}

export const simFrameBuffer: SimFrameBuffer = {
  active: false,
  version: 0,
  region: '',
  zone: '',
  tick: 0,
  receivedAtMs: 0,
  cellItems: [],
  deviceStatuses: [],
};

/** 写入最新一帧服务端推送的 2Hz 实时动态帧。 */
export function writeSimFrameBuffer(frame: SimFrame): void {
  simFrameBuffer.active = true;
  simFrameBuffer.version += 1;
  simFrameBuffer.region = frame.region;
  simFrameBuffer.zone = frame.zone;
  simFrameBuffer.tick = frame.tick;
  simFrameBuffer.receivedAtMs =
    typeof performance !== 'undefined' ? performance.now() : Date.now();
  simFrameBuffer.cellItems = frame.cell_items;
  simFrameBuffer.deviceStatuses = frame.device_statuses;
}

/** 退出游戏或切换到静态蓝图预览时清空高频帧缓冲区。 */
export function clearSimFrameBuffer(): void {
  if (!simFrameBuffer.active && simFrameBuffer.cellItems.length === 0) return;
  simFrameBuffer.active = false;
  simFrameBuffer.version += 1;
  simFrameBuffer.region = '';
  simFrameBuffer.zone = '';
  simFrameBuffer.tick = 0;
  simFrameBuffer.cellItems = [];
  simFrameBuffer.deviceStatuses = [];
}
