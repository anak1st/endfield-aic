/**
 * 在途物品连续运动：冷却进度、中心线位置、转弯朝向与视觉拍时钟单元测试。
 */

import { afterEach, describe, expect, it } from 'vitest';
import type { SimFrame } from '@/domain/model/game';
import {
  clearSimFrameBuffer,
  sampleSimElapsedTicks,
  simFrameBuffer,
  writeSimFrameBuffer,
} from '@/store/simBuffer';
import {
  buildItemCellTrack,
  channelMovePeriodTicks,
  itemCellPhase,
  sampleDepartingCellPose,
  sampleLaggedCellPose,
  sampleItemCellPose,
} from '@/domain/layout/simMotion';

function makeFrame(overrides: Partial<SimFrame> = {}): SimFrame {
  return {
    session_id: 'sess-test',
    tick: 10,
    world_secs: 5,
    layout_rev: 1,
    paused: false,
    speed: 1,
    region: 'valley_iv',
    zone: 'hub',
    power_generation_w: 0,
    power_demand_w: 0,
    power_outage: false,
    cell_items: [],
    device_statuses: [],
    formations: [],
    warehouse: {},
    warehouse_cap: 0,
    ...overrides,
  };
}

const CELL = 32;
const BELT_RADIUS = 6;

describe('在途物品格内进度', () => {
  it('传送带与管道的移动周期由每分钟吞吐换算', () => {
    expect(channelMovePeriodTicks('belt')).toBe(4);
    expect(channelMovePeriodTicks('pipe')).toBe(1);
  });

  it('冷却减少时进度从进入边界均匀走向离开边界', () => {
    const period = channelMovePeriodTicks('belt');
    expect(itemCellPhase(period, period, 0)).toBe(0);
    expect(itemCellPhase(period - 1, period, 0)).toBeCloseTo(0.25);
    expect(itemCellPhase(1, period, 0)).toBeCloseTo(0.75);
    expect(itemCellPhase(0, period, 0)).toBe(1);
  });

  it('按已流逝的视觉拍继续推进并钳制在离开边界', () => {
    const period = channelMovePeriodTicks('belt');
    expect(itemCellPhase(period, period, 2)).toBeCloseTo(0.5);
    expect(itemCellPhase(period, period, period * 3)).toBe(1);
    expect(itemCellPhase(0, 0, 0)).toBe(1);
  });
});

describe('格内中心线轨迹与朝向', () => {
  it('直行格从进入边界穿过格心走向离开边界，朝向不变', () => {
    const track = buildItemCellTrack(5, 6, 'west', 'east', CELL, BELT_RADIUS);
    const centerX = 5.5 * CELL;
    const centerY = 6.5 * CELL;

    expect(sampleItemCellPose(track, 0)).toEqual({
      x: 5 * CELL,
      y: centerY,
      angle: 0,
    });
    expect(sampleItemCellPose(track, 0.5)).toEqual({
      x: centerX,
      y: centerY,
      angle: 0,
    });
    expect(sampleItemCellPose(track, 1)).toEqual({
      x: 6 * CELL,
      y: centerY,
      angle: 0,
    });
  });

  it('转弯格沿圆角从进入边界转到离开边界，切线朝向随之旋转', () => {
    // 从北侧进入、向东离开：入口边界在格子上沿，出口边界在格子右沿
    const track = buildItemCellTrack(5, 6, 'north', 'east', CELL, BELT_RADIUS);
    const centerX = 5.5 * CELL;
    const centerY = 6.5 * CELL;

    const start = sampleItemCellPose(track, 0);
    expect(start.x).toBeCloseTo(centerX);
    expect(start.y).toBeCloseTo(6 * CELL);
    expect(start.angle).toBeCloseTo(Math.PI / 2);

    const end = sampleItemCellPose(track, 1);
    expect(end.x).toBeCloseTo(6 * CELL);
    expect(end.y).toBeCloseTo(centerY);
    expect(end.angle).toBeCloseTo(0);

    const middle = sampleItemCellPose(track, 0.5);
    expect(middle.x).toBeCloseTo(centerX + 1.5);
    expect(middle.y).toBeCloseTo(centerY - 1.5);
    expect(middle.angle).toBeCloseTo(Math.PI / 4);
    // 圆角段始终位于以格心为圆心、半径 6 的转角内侧
    expect(Math.hypot(middle.x - centerX, middle.y - centerY)).toBeLessThan(
      BELT_RADIUS,
    );
  });

  it('跨格时位置与朝向连续：上一格离开边界即下一格进入边界', () => {
    const corner = buildItemCellTrack(5, 6, 'north', 'east', CELL, BELT_RADIUS);
    const straight = buildItemCellTrack(6, 6, 'west', 'east', CELL, BELT_RADIUS);
    const cornerEnd = sampleItemCellPose(corner, 1);
    const straightStart = sampleItemCellPose(straight, 0);
    expect(straightStart.x).toBeCloseTo(cornerEnd.x);
    expect(straightStart.y).toBeCloseTo(cornerEnd.y);
    expect(straightStart.angle).toBeCloseTo(cornerEnd.angle);

    const next = buildItemCellTrack(7, 6, 'west', 'east', CELL, BELT_RADIUS);
    const straightEnd = sampleItemCellPose(straight, 1);
    expect(sampleItemCellPose(next, 0).x).toBeCloseTo(straightEnd.x);
  });

});

describe('慢一拍的显示位置', () => {
  const previous = buildItemCellTrack(4, 6, 'west', 'east', CELL, BELT_RADIUS);
  const current = buildItemCellTrack(5, 6, 'west', 'east', CELL, BELT_RADIUS);

  it('整周期冷却时停在上一格锚点，冷却归零时停在当前格锚点', () => {
    const period = channelMovePeriodTicks('belt');
    const start = sampleLaggedCellPose(
      current,
      previous,
      itemCellPhase(period, period, 0),
    );
    expect(start.x).toBeCloseTo(4.5 * CELL);
    expect(start.y).toBeCloseTo(6.5 * CELL);

    const blocked = sampleLaggedCellPose(
      current,
      previous,
      itemCellPhase(0, period, 0),
    );
    expect(blocked.x).toBeCloseTo(5.5 * CELL);
    expect(blocked.y).toBeCloseTo(6.5 * CELL);

    const boundary = sampleLaggedCellPose(current, previous, 0.5);
    expect(boundary.x).toBeCloseTo(5 * CELL);
  });

  it('跨格衔接连续：上一格进度 1 等于下一格进度 0', () => {
    const next = buildItemCellTrack(6, 6, 'west', 'east', CELL, BELT_RADIUS);
    const end = sampleLaggedCellPose(current, previous, 1);
    const start = sampleLaggedCellPose(next, current, 0);
    expect(start.x).toBeCloseTo(end.x);
    expect(start.y).toBeCloseTo(end.y);
    expect(start.angle).toBeCloseTo(end.angle);
  });

  it('转弯格从上一格锚点转入圆角，朝向随切线旋转', () => {
    // 上一格是向南直行格 (5,5)，当前格从北侧进入、向东离开
    const previousCorner = buildItemCellTrack(
      5,
      5,
      'north',
      'south',
      CELL,
      BELT_RADIUS,
    );
    const corner = buildItemCellTrack(5, 6, 'north', 'east', CELL, BELT_RADIUS);
    const start = sampleLaggedCellPose(corner, previousCorner, 0);
    expect(start.x).toBeCloseTo(5.5 * CELL);
    expect(start.y).toBeCloseTo(5.5 * CELL);
    expect(start.angle).toBeCloseTo(Math.PI / 2);

    const blocked = sampleLaggedCellPose(corner, previousCorner, 1);
    expect(blocked.x).toBeCloseTo(5.5 * CELL + 1.5);
    expect(blocked.y).toBeCloseTo(6.5 * CELL - 1.5);
    expect(blocked.angle).toBeCloseTo(Math.PI / 4);
  });

  it('离开路径末格后继续滑入下游设备中心再消失', () => {
    const next = buildItemCellTrack(6, 6, 'west', 'east', CELL, BELT_RADIUS);
    const atAnchor = sampleDepartingCellPose(current, next, 0.5);
    expect(atAnchor.x).toBeCloseTo(5.5 * CELL);
    const atBoundary = sampleDepartingCellPose(current, next, 1);
    expect(atBoundary.x).toBeCloseTo(6 * CELL);
    const atDeviceCenter = sampleDepartingCellPose(current, next, 1.5);
    expect(atDeviceCenter.x).toBeCloseTo(6.5 * CELL);
  });
});

describe('实时帧缓冲的视觉拍时钟', () => {
  afterEach(() => {
    clearSimFrameBuffer();
  });

  it('按本地流逝时间推进，倍速加快', () => {
    writeSimFrameBuffer(makeFrame({ tick: 10, speed: 1 }), 1000);
    expect(sampleSimElapsedTicks(1000)).toBe(0);
    expect(sampleSimElapsedTicks(1250)).toBeCloseTo(0.5);

    writeSimFrameBuffer(makeFrame({ tick: 10, speed: 2 }), 1250);
    expect(sampleSimElapsedTicks(1250)).toBeCloseTo(0.5);
    expect(sampleSimElapsedTicks(1500)).toBeCloseTo(1.5);
  });

  it('暂停冻结当前进度，恢复后从冻结处继续', () => {
    writeSimFrameBuffer(makeFrame({ tick: 10 }), 1000);
    expect(sampleSimElapsedTicks(1200)).toBeCloseTo(0.4);

    writeSimFrameBuffer(makeFrame({ tick: 10, paused: true }), 1200);
    expect(sampleSimElapsedTicks(5000)).toBeCloseTo(0.4);

    writeSimFrameBuffer(makeFrame({ tick: 10, paused: false }), 5000);
    expect(sampleSimElapsedTicks(5000)).toBeCloseTo(0.4);
    expect(sampleSimElapsedTicks(5250)).toBeCloseTo(0.9);
  });

  it('跨拍到新拍号时按权威拍号重新锚定', () => {
    writeSimFrameBuffer(makeFrame({ tick: 10 }), 1000);
    expect(sampleSimElapsedTicks(1700)).toBeCloseTo(1.4);

    writeSimFrameBuffer(makeFrame({ tick: 11 }), 1700);
    expect(sampleSimElapsedTicks(1700)).toBe(0);
    expect(sampleSimElapsedTicks(1950)).toBeCloseTo(0.5);
  });

  it('切换基地或清空缓冲时重置视觉拍与离队事件', () => {
    writeSimFrameBuffer(
      makeFrame({
        tick: 10,
        zone: 'hub',
        departed_items: [
          { channel: 'belt', x: 5, y: 6, item_id: 'originium_ore' },
        ],
      }),
      1000,
    );
    expect(simFrameBuffer.departedItems).toHaveLength(1);
    expect(sampleSimElapsedTicks(1250)).toBeCloseTo(0.5);

    writeSimFrameBuffer(makeFrame({ tick: 10, zone: 'other' }), 1250);
    expect(simFrameBuffer.departedItems).toHaveLength(0);
    expect(sampleSimElapsedTicks(1250)).toBe(0);

    clearSimFrameBuffer();
    expect(simFrameBuffer.active).toBe(false);
    expect(simFrameBuffer.departedItems).toHaveLength(0);
    expect(sampleSimElapsedTicks(2000)).toBe(0);
  });
});
