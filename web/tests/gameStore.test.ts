/**
 * 实时游戏状态中心（WS 消息驱动、`simFrameBuffer` 写入与坐标查找、世界时钟格式化）单元测试。
 */

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionSnapshot, SimFrame } from '@/domain/gameTypes';
import {
  clearSimFrameBuffer,
  findCellItemsAt,
  getSimFrameBufferVersion,
  simFrameBuffer,
  subscribeSimFrameBuffer,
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
    const onBufferChange = vi.fn();
    const unsubscribe = subscribeSimFrameBuffer(onBufferChange);
    const v0 = getSimFrameBufferVersion();
    store.applyServerMessage({ type: 'snapshot', ...makeSnapshot() });

    let state = useGameStore.getState();
    expect(state.viewRegion).toBe('valley_iv');
    expect(state.viewZone).toBe('hub');
    expect(state.layout).not.toBeNull();
    expect(state.topology).not.toBeNull();

    store.applyServerMessage({ type: 'frame', ...makeFrame() });
    expect(onBufferChange).toHaveBeenCalledTimes(1);
    expect(getSimFrameBufferVersion()).toBe(v0 + 1);
    unsubscribe();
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

  it('收到 4001 (superseded) 关闭码后进入接管态并停止自动重连，手动 connect 可重新接管', () => {
    vi.useFakeTimers();
    const sockets: FakeSocket[] = [];
    class FakeSocket {
      static CONNECTING = 0;
      static OPEN = 1;
      static CLOSING = 2;
      static CLOSED = 3;
      readyState = FakeSocket.CONNECTING;
      onopen: (() => void) | null = null;
      onmessage: ((ev: { data: string }) => void) | null = null;
      onclose: ((ev?: { code?: number; reason?: string }) => void) | null =
        null;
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

    // 模拟被另一标签页接管，服务端下发 4001 关闭码
    first.onclose?.({ code: 4001, reason: 'superseded' });
    expect(useGameStore.getState().wsStatus).toBe('superseded');

    // 推进定时 10 秒也不应触发任何自动重连（防止双标签页无限互踢）
    vi.advanceTimersByTime(10_000);
    expect(sockets).toHaveLength(1);
    expect(useGameStore.getState().wsStatus).toBe('superseded');

    // 用户点击「重新接管」后建立新连接
    useGameStore.getState().connect();
    expect(sockets).toHaveLength(2);
    sockets[1].readyState = FakeSocket.OPEN;
    sockets[1].onopen?.();
    expect(useGameStore.getState().wsStatus).toBe('connected');

    vi.useRealTimers();
  });

  it('迟到的保存 HTTP 响应若 session_id 不匹配当前活跃会话，不得覆盖当前会话绑定', async () => {
    const store = useGameStore.getState();
    const snapA = makeSnapshot();
    store.applyServerMessage({ type: 'snapshot', ...snapA });

    let resolveSave!: (res: Response) => void;
    const savePromise = new Promise<Response>((resolve) => {
      resolveSave = resolve;
    });

    vi.stubGlobal(
      'fetch',
      vi.fn((url: string) => {
        if (url === '/api/session/save') return savePromise;
        return Promise.resolve(
          new Response(JSON.stringify([]), {
            status: 200,
            headers: { 'content-type': 'application/json' },
          }),
        );
      }),
    );

    // 发起保存 A（尚未返回）
    const inflight = useGameStore.getState().saveCurrent({ label: '保存A' });

    // 保存途中已切换到会话 B（save-2，且存在未保存修改）
    const snapB: SessionSnapshot = {
      ...makeSnapshot(),
      session_id: 'sess-b',
      save_id: 'save-2',
      save_name: '存档 B',
      latest_snapshot_id: 'snap-b-1',
      state_rev: 9,
      saved_rev: 0,
      dirty: true,
    };
    useGameStore.getState().applyServerMessage({ type: 'snapshot', ...snapB });

    // A 的旧保存响应迟到返回
    resolveSave(
      new Response(
        JSON.stringify({
          session_id: 'sess-test',
          slot: {
            version: 2,
            id: 'save-1',
            name: '测试存档',
            created_at_ms: 1,
            updated_at_ms: 2,
            latest_snapshot_id: 'snap-a-2',
          },
          snapshot: {
            version: 2,
            id: 'snap-a-2',
            kind: 'manual',
            created_at_ms: 2,
            tick: 10,
            world_secs: 5,
            active_region: 'valley_iv',
            active_zones: { valley_iv: 'hub' },
            regions: {},
          },
          became_latest: true,
          state_rev: 3,
          saved_rev: 3,
          dirty: false,
        }),
        { status: 200, headers: { 'content-type': 'application/json' } },
      ),
    );
    await inflight;

    // 当前活跃会话必须仍保持为 B，且 dirty 仍为 true
    const current = useGameStore.getState();
    expect(current.session?.session_id).toBe('sess-b');
    expect(current.session?.save_id).toBe('save-2');
    expect(current.session?.save_name).toBe('存档 B');
    expect(current.session?.latest_snapshot_id).toBe('snap-b-1');
    expect(current.dirty).toBe(true);
  });
});
