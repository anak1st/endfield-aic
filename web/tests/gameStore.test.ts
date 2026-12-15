/**
 * 实时游戏状态中心（WS 消息驱动、`simFrameBuffer` 写入与坐标查找、世界时钟格式化）单元测试。
 */

import { beforeEach, describe, expect, it } from 'vitest';
import type { SessionSnapshot, SimFrame } from '@/domain/gameTypes';
import {
  clearSimFrameBuffer,
  findCellItemsAt,
  simFrameBuffer,
} from '@/domain/simBuffer';
import { formatWorldClock, useGameStore } from '@/store/gameStore';

function makeSnapshot(): SessionSnapshot {
  return {
    session_id: 'sess-test',
    save_id: 'save-1',
    save_name: '测试存档',
    latest_snapshot_id: 'snap-1',
    dirty: false,
    layout_rev: 1,
    default_region: 'valley_iv',
    default_zone: 'hub',
    paused: false,
    speed: 1,
    tick: 10,
    world_secs: 5,
    regions: {
      valley_iv: {
        region: 'valley_iv',
        region_name: '四号谷地',
        default_zone: 'hub',
        ordered_zones: ['hub'],
        bases: {
          hub: { buildings: [], belts: [], pipes: [], conduits: [] },
        },
        validations: [],
      },
      wuling: {
        region: 'wuling',
        region_name: '武陵',
        default_zone: 'city',
        ordered_zones: ['city'],
        bases: {
          city: { buildings: [], belts: [], pipes: [], conduits: [] },
        },
        validations: [],
      },
    },
  };
}

function makeFrame(overrides: Partial<SimFrame> = {}): SimFrame {
  return {
    session_id: 'sess-test',
    tick: 24,
    world_secs: 12,
    layout_rev: 1,
    paused: false,
    speed: 2,
    region: 'valley_iv',
    zone: 'hub',
    power_generation_w: 6800,
    power_demand_w: 3960,
    power_outage: false,
    cell_items: [
      { channel: 'belt', x: 5, y: 6, item_id: 'originium_ore', cooldown: 2 },
    ],
    device_statuses: [],
    warehouse: { originium_ore: 1200 },
    warehouse_cap: 80000,
    ...overrides,
  };
}

describe('gameStore 实时消息状态机与 simFrameBuffer', () => {
  beforeEach(() => {
    clearSimFrameBuffer();
    useGameStore.getState().applyServerMessage({ type: 'idle' });
  });

  it('将世界秒数格式化为固定宽度的 HH:MM:SS', () => {
    expect(formatWorldClock(0)).toBe('00:00:00');
    expect(formatWorldClock(65)).toBe('00:01:05');
    expect(formatWorldClock(3661)).toBe('01:01:01');
  });

  it('收到 snapshot 与 frame 后正确展开画布布局并写入高频帧缓冲', () => {
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'snapshot', ...makeSnapshot() });

    let state = useGameStore.getState();
    expect(state.viewRegion).toBe('valley_iv');
    expect(state.viewZone).toBe('hub');
    expect(state.layout).not.toBeNull();
    expect(state.topology).not.toBeNull();

    store.applyServerMessage({ type: 'frame', ...makeFrame() });
    state = useGameStore.getState();
    expect(state.tick).toBe(24);
    expect(state.speed).toBe(2);
    expect(state.powerGenW).toBe(6800);
    expect(state.warehouse.originium_ore).toBe(1200);
    expect(state.inTransitCount).toBe(1);

    expect(simFrameBuffer.active).toBe(true);
    const hits = findCellItemsAt('valley_iv', 'hub', 5, 6);
    expect(hits).toHaveLength(1);
    expect(hits[0].item_id).toBe('originium_ore');
    expect(findCellItemsAt('wuling', 'city', 5, 6)).toHaveLength(0);
  });

  it('收到 idle 时清空会话与高频帧缓冲', () => {
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'snapshot', ...makeSnapshot() });
    store.applyServerMessage({ type: 'frame', ...makeFrame() });
    store.applyServerMessage({ type: 'idle' });

    const state = useGameStore.getState();
    expect(state.session).toBeNull();
    expect(state.layout).toBeNull();
    expect(simFrameBuffer.active).toBe(false);
    expect(simFrameBuffer.cellItems).toHaveLength(0);
  });
});
