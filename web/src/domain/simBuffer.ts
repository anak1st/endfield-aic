/**
 * 面向 2Hz 实时仿真的非响应式高频帧缓冲区。
 *
 * 设计目的：
 * - 每秒 2 拍的全图传送带/管道在途物品与设备状态摘要直接写入本缓冲区，
 *   由 PixiJS 8 渲染循环按 `version` 增量读取并绘制，彻底绕过 React / Zustand 重渲染；
 * - 同时提供按格坐标查询在途物品的轻接口，供画布悬停遥测条实时展示格内物料。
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

const listeners = new Set<() => void>();

function emitSimFrameBuffer(): void {
  for (const listener of listeners) {
    listener();
  }
}

/** 订阅高频帧缓冲区版本变化（供 React `useSyncExternalStore` 按需消费）。 */
export function subscribeSimFrameBuffer(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** 读取当前高频帧缓冲区写入版本号快照。 */
export function getSimFrameBufferVersion(): number {
  return simFrameBuffer.version;
}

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
  emitSimFrameBuffer();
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
  emitSimFrameBuffer();
}

/** 按网格坐标查询当前帧中该格的在途物品（同格双层共存时返回全部命中项）。 */
export function findCellItemsAt(
  region: string,
  zone: string,
  x: number,
  y: number,
): CellItemFrame[] {
  if (
    !simFrameBuffer.active ||
    simFrameBuffer.region !== region ||
    simFrameBuffer.zone !== zone
  ) {
    return [];
  }
  const hits: CellItemFrame[] = [];
  for (const item of simFrameBuffer.cellItems) {
    if (item.x === x && item.y === y) {
      hits.push(item);
    }
  }
  return hits;
}
