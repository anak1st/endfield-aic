/**
 * 面向后续 2Hz 离散模拟预留的非响应式高频帧缓冲区。
 *
 * 设计目的：
 * - 未来开启实时模拟时，每秒 2 拍的全图传送带/管道格槽物品与设备进度写入本缓冲区，
 *   由 PixiJS 8（及未来 3D 渲染器）的 `requestAnimationFrame` 循环直读并做 60fps 帧间插值；
 * - 彻底绕过 React / Zustand 重渲染路径，避免上千个移动物品导致 UI 卡顿。
 */

export interface SimCellItemFrame {
  /** 所在基地标识。 */
  zone: string;
  /** 通道类型（传送带周期 4 tick，管道周期 1 tick）。 */
  channel: 'belt' | 'pipe';
  /** 格坐标。 */
  x: number;
  y: number;
  /** 物品内部标识。 */
  itemId: string;
  /** 距移出的剩余冷却 tick。 */
  cooldown: number;
}

export interface SimFrameBuffer {
  active: boolean;
  tick: number;
  receivedAtMs: number;
  cellItems: SimCellItemFrame[];
}

export const simFrameBuffer: SimFrameBuffer = {
  active: false,
  tick: 0,
  receivedAtMs: 0,
  cellItems: [],
};
