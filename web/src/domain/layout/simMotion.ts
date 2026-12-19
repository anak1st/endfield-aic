/**
 * 在途物品的连续运动：把 2Hz 帧的格槽冷却换算成格内进度、中心线位置与行进朝向。
 *
 * 仿真每拍把物品瞬时推进一格并重置冷却。显示整体延后一个移动周期：冷却为整周期时
 * 显示在上一格的锚点，冷却为 0 时停在当前格锚点（直行格即格心）。物品沿传送带/管道
 * 中心线行进：直行格穿过格心，转弯格按与带面相同的圆角半径平滑转向，朝向随切线一起旋转。
 * 阻塞与恢复移动都只在相邻锚点间连续过渡，因此不需要跨帧匹配物品身份。
 */

import { BELT_CAPACITY_PER_MIN, PIPE_CAPACITY_PER_MIN } from '@/domain/catalog/data';
import { SIM_TICKS_PER_SEC } from '@/domain/model/game';
import { directionDelta } from '@/domain/layout/geometry';
import type { Direction } from '@/domain/model/catalog';

/** 一拍对应的真实时长（毫秒）。 */
export const SIM_TICK_MS = 1000 / SIM_TICKS_PER_SEC;

/**
 * 二次贝塞尔 90° 圆角段的弧长系数：弧长 = 系数 × 半径。
 *
 * 对应入口与出口切线互相垂直、控制点位于格心的圆角。
 */
const CORNER_ARC_LENGTH_FACTOR = 1.623225240139991;

/** 物流通道的单格移动周期（拍），由每分钟理论吞吐换算。 */
export function channelMovePeriodTicks(channel: 'belt' | 'pipe'): number {
  const capacityPerMin =
    channel === 'pipe' ? PIPE_CAPACITY_PER_MIN : BELT_CAPACITY_PER_MIN;
  return Math.max(1, Math.round((SIM_TICKS_PER_SEC * 60) / capacityPerMin));
}

/**
 * 物品在本格内的视觉进度：0 为进入边界，1 为离开边界。
 *
 * `elapsedTicks` 是自本帧以来已流逝的视觉拍数（可含小数）；阻塞时冷却为 0，
 * 进度恰好停在 1（离开边界），与恢复移动后的下一格起始进度衔接。
 */
export function itemCellPhase(
  cooldown: number,
  periodTicks: number,
  elapsedTicks: number,
): number {
  if (periodTicks <= 0) return 1;
  const phase = 1 - cooldown / periodTicks + elapsedTicks / periodTicks;
  return Math.min(1, Math.max(0, phase));
}

/** 单格内中心线轨迹：入口边界 →（转弯时圆角）格心 → 出口边界。 */
export interface ItemCellTrack {
  /** 格心坐标（像素）。 */
  centerX: number;
  centerY: number;
  /** 进入侧单位向量（格心指向入口边界）。 */
  inX: number;
  inY: number;
  /** 离开侧单位向量（格心指向出口边界）。 */
  outX: number;
  outY: number;
  /** 圆角半径（像素）；直行格为 0。 */
  cornerRadius: number;
  /** 圆角前、后各一段直行的长度（像素）。 */
  straightLength: number;
  /** 圆角段弧长（像素）；直行格为 0。 */
  curveLength: number;
  /** 格内中心线总长（像素）。 */
  length: number;
}

/** 物品在当前格内的中心线位置与行进朝向。 */
export interface ItemCellPose {
  x: number;
  y: number;
  /** 行进切线方向（弧度，正东为 0，顺时针为正），可直接用作 Pixi 旋转。 */
  angle: number;
}

/** 为单个物流格构建中心线轨迹；直行格退化为穿过格心的直线。 */
export function buildItemCellTrack(
  cellX: number,
  cellY: number,
  dirIn: Direction,
  dirOut: Direction,
  cellSize: number,
  cornerRadius: number,
): ItemCellTrack {
  const [inX, inY] = directionDelta(dirIn);
  const [outX, outY] = directionDelta(dirOut);
  const centerX = (cellX + 0.5) * cellSize;
  const centerY = (cellY + 0.5) * cellSize;
  const half = cellSize / 2;

  if (inX === -outX && inY === -outY) {
    return {
      centerX,
      centerY,
      inX,
      inY,
      outX,
      outY,
      cornerRadius: 0,
      straightLength: half,
      curveLength: 0,
      length: cellSize,
    };
  }

  const radius = Math.min(cornerRadius, half * 0.45);
  const straightLength = half - radius;
  const curveLength = radius * CORNER_ARC_LENGTH_FACTOR;
  return {
    centerX,
    centerY,
    inX,
    inY,
    outX,
    outY,
    cornerRadius: radius,
    straightLength,
    curveLength,
    length: straightLength * 2 + curveLength,
  };
}

/** 按格内进度采样中心线位置与切线朝向（直线段匀速，圆角段沿二次贝塞尔）。 */
export function sampleItemCellPose(
  track: ItemCellTrack,
  phase: number,
): ItemCellPose {
  const progress = Math.min(1, Math.max(0, phase));
  const distance = progress * track.length;
  const { centerX, centerY, inX, inY, outX, outY } = track;

  if (track.curveLength === 0) {
    // 直行格：沿离开方向穿过格心，两端恰好落在进入 / 离开边界
    const along = distance - track.straightLength;
    return {
      x: centerX + outX * along,
      y: centerY + outY * along,
      angle: Math.atan2(outY, outX),
    };
  }

  if (distance <= track.straightLength) {
    // 进入边界 → 圆角起点：沿进入方向的反向走向格心
    const fromCenter = track.straightLength + track.cornerRadius - distance;
    return {
      x: centerX + inX * fromCenter,
      y: centerY + inY * fromCenter,
      angle: Math.atan2(-inY, -inX),
    };
  }

  if (distance <= track.straightLength + track.curveLength) {
    // 圆角段：控制点位于格心的二次贝塞尔，切线由进入方向平滑转到离开方向
    const t =
      (distance - track.straightLength) / track.curveLength;
    const startWeight = (1 - t) * (1 - t);
    const endWeight = t * t;
    const tangentX = -(1 - t) * inX + t * outX;
    const tangentY = -(1 - t) * inY + t * outY;
    return {
      x: centerX + track.cornerRadius * (startWeight * inX + endWeight * outX),
      y: centerY + track.cornerRadius * (startWeight * inY + endWeight * outY),
      angle: Math.atan2(tangentY, tangentX),
    };
  }

  // 圆角终点 → 离开边界：沿离开方向走出本格
  const afterCurve =
    distance - track.straightLength - track.curveLength;
  return {
    x: centerX + outX * (track.cornerRadius + afterCurve),
    y: centerY + outY * (track.cornerRadius + afterCurve),
    angle: Math.atan2(outY, outX),
  };
}

/**
 * 显示延后一拍时的格内位置。
 *
 * 进度 0..0.5 走上一格中心线的后半段（上一格锚点 → 两格边界），
 * 0.5..1 走当前格中心线的前半段（两格边界 → 当前格锚点）。
 * 两端恰好落在相邻两格的锚点上，所以跨格、阻塞与恢复移动都保持连续。
 */
export function sampleLaggedCellPose(
  current: ItemCellTrack,
  previous: ItemCellTrack,
  phase: number,
): ItemCellPose {
  const progress = Math.min(1, Math.max(0, phase));
  if (progress < 0.5) {
    return sampleItemCellPose(previous, progress + 0.5);
  }
  return sampleItemCellPose(current, progress - 0.5);
}

/**
 * 物品离开路径末格后的尾段位置。
 *
 * 进度 0.5..1 走完当前格的后半段（锚点 → 离开边界），
 * 1..1.5 沿虚拟下一格继续滑到下游设备中心。
 */
export function sampleDepartingCellPose(
  track: ItemCellTrack,
  nextTrack: ItemCellTrack,
  progress: number,
): ItemCellPose {
  if (progress <= 1) return sampleItemCellPose(track, progress);
  return sampleItemCellPose(nextTrack, progress - 1);
}
