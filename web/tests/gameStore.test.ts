/**
 * 实时游戏状态中心（WS 消息驱动、`simFrameBuffer` 写入与坐标查找、世界时钟格式化）单元测试。
 */

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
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
    state_rev: 0,
    saved_rev: 0,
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
    state_rev: 14,
    saved_rev: 0,
    dirty: true,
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
    useGameStore.getState().disconnect();
    useGameStore.getState().applyServerMessage({ type: 'idle' });
    useGameStore.setState({ appExited: false, actionError: null });
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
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

  it('未保存状态严格遵循服务端权威 state_rev / saved_rev / dirty，不再由 tick 推算', () => {
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'snapshot', ...makeSnapshot() });

    // 即便 tick 大于加载时的 session.tick，若服务端声明 dirty=false（已保存至当前版本），前端也保持未脏
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ tick: 50, state_rev: 5, saved_rev: 5, dirty: false }),
    });
    expect(useGameStore.getState().dirty).toBe(false);
    expect(useGameStore.getState().stateRev).toBe(5);
    expect(useGameStore.getState().savedRev).toBe(5);

    // 暂停态修改仓库（tick 未变但 state_rev 递增）应正确反映 dirty=true
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ tick: 50, state_rev: 6, saved_rev: 5, dirty: true }),
    });
    expect(useGameStore.getState().dirty).toBe(true);

    // 不匹配的 save_id 的 auto_saved 不得清除当前会话 dirty
    store.applyServerMessage({
      type: 'auto_saved',
      save_id: 'other-save',
      snapshot_id: 'snap-other',
      tick: 50,
      saved_rev: 6,
      dirty: false,
    });
    expect(useGameStore.getState().dirty).toBe(true);

    // 匹配 save_id 的 auto_saved 正确同步 saved_rev 与 dirty
    store.applyServerMessage({
      type: 'auto_saved',
      save_id: 'save-1',
      snapshot_id: 'snap-auto-2',
      tick: 50,
      saved_rev: 6,
      dirty: false,
    });
    expect(useGameStore.getState().dirty).toBe(false);
    expect(useGameStore.getState().savedRev).toBe(6);
  });

  it('保存并结束在保存失败时中止退出，保留会话且不置 appExited', async () => {
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'snapshot', ...makeSnapshot() });
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ state_rev: 3, saved_rev: 0, dirty: true }),
    });

    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify({ error: '磁盘空间不足' }), {
          status: 500,
          headers: { 'content-type': 'application/json' },
        }),
      ),
    );

    const exited = await useGameStore.getState().quitApp({ saveFirst: true });
    expect(exited).toBe(false);
    const state = useGameStore.getState();
    expect(state.appExited).toBe(false);
    expect(state.session).not.toBeNull();
    expect(state.actionError).toContain('磁盘空间不足');
  });

  it('旧 WebSocket 的延迟 onclose 不会污染新连接的已连接状态', () => {
    const sockets: FakeSocket[] = [];
    class FakeSocket {
      static CONNECTING = 0;
      static OPEN = 1;
      static CLOSING = 2;
      static CLOSED = 3;
      readyState = FakeSocket.CONNECTING;
      onopen: (() => void) | null = null;
      onmessage: ((ev: { data: string }) => void) | null = null;
      onclose: (() => void) | null = null;
      onerror: (() => void) | null = null;
      constructor() {
        sockets.push(this);
      }
      send() {}
      close() {
        this.readyState = FakeSocket.CLOSED;
      }
    }

    vi.stubGlobal('window', {
      location: { protocol: 'http:', host: '127.0.0.1:3001' },
      close: vi.fn(),
    });
    vi.stubGlobal('WebSocket', FakeSocket);

    useGameStore.getState().connect();
    expect(sockets).toHaveLength(1);
    const first = sockets[0];
    first.readyState = FakeSocket.OPEN;
    first.onopen?.();
    expect(useGameStore.getState().wsStatus).toBe('connected');

    // 断开并立即重新建立新连接；旧 socket 的 onclose 随后才迟到触发
    useGameStore.getState().disconnect();
    useGameStore.getState().connect();
    expect(sockets).toHaveLength(2);
    const second = sockets[1];
    second.readyState = FakeSocket.OPEN;
    second.onopen?.();
    expect(useGameStore.getState().wsStatus).toBe('connected');

    first.onclose?.();
    expect(useGameStore.getState().wsStatus).toBe('connected');
  });
});
