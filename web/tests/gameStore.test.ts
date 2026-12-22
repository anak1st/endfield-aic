/**
 * 实时游戏状态中心（WS 消息驱动、`simFrameBuffer` 写入与坐标查找、世界时钟格式化）单元测试。
 */

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type {
  DeviceRuntimeDetail,
  GameSaveDetail,
  GameSaveSummary,
  LogisticsRuntimeDetail,
  MachineRuntimeDetail,
  SessionLayout,
  SimFrame,
} from '@/domain/model/game';
import {
  clearSimFrameBuffer,
  simFrameBuffer,
} from '@/engine/simBuffer';
import { DEFAULT_LAYERS } from '@/domain/layout/layers';
import { useGameStore } from '@/store/gameStore';

function makeSessionLayout(): SessionLayout {
  return {
    session_id: 'sess-test',
    save_id: 'save-1',
    save_name: '测试存档',
    layout_rev: 1,
    default_region: 'valley_iv',
    default_zone: 'hub',
    paused: false,
    speed: 1,
    favorite_items: [],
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
      { channel: 'belt', x: 5, y: 6, item: 'originium_ore', cooldown: 2 },
    ],
    device_statuses: [],
    formations: [],
    warehouse: { originium_ore: 1200 },
    warehouse_cap: 80000,
    ...overrides,
  };
}

function makeDeviceDetail(
  overrides: Partial<MachineRuntimeDetail> = {},
): MachineRuntimeDetail {
  return {
    detail_kind: 'device',
    region: 'valley_iv',
    zone: 'hub',
    pos: [5, 6],
    kind: 'forge_of_the_sky',
    status: 'working',
    activated: false,
    inputs: [{ item: 'originium_ore', count: 12 }],
    outputs: [{ item: 'originium_ingot', count: 3 }],
    environments: [],
    activation_speed_per_min: null,
    channels: [
      {
        recipe: 'forge_originium_ingot',
        remaining_ticks: 3,
        total_ticks: 4,
        halt: null,
        missing_inputs: [],
      },
    ],
    ...overrides,
  };
}

const LOGISTICS_FITTINGS: Array<{
  kind: string;
  channel: 'belt' | 'pipe';
  nodeKinds: LogisticsRuntimeDetail['channels'][number]['kind'][];
}> = [
  { kind: 'belt_splitter', channel: 'belt', nodeKinds: ['splitter'] },
  { kind: 'belt_converger', channel: 'belt', nodeKinds: ['converger'] },
  { kind: 'belt_connector', channel: 'belt', nodeKinds: ['connector_ns', 'connector_ew'] },
  { kind: 'belt_admission', channel: 'belt', nodeKinds: ['admission'] },
  { kind: 'pipe_splitter', channel: 'pipe', nodeKinds: ['splitter'] },
  { kind: 'pipe_converger', channel: 'pipe', nodeKinds: ['converger'] },
  { kind: 'pipe_connector', channel: 'pipe', nodeKinds: ['connector_ns', 'connector_ew'] },
  { kind: 'pipe_admission', channel: 'pipe', nodeKinds: ['admission'] },
];

function makeLogisticsDetail(
  kind: string,
  channel: 'belt' | 'pipe',
  nodeKinds: LogisticsRuntimeDetail['channels'][number]['kind'][],
  pos: [number, number] = [5, 6],
): LogisticsRuntimeDetail {
  return {
    detail_kind: 'logistics',
    region: 'valley_iv',
    zone: 'hub',
    pos,
    kind,
    channel,
    channels: nodeKinds.map((nodeKind, index) => ({
      kind: nodeKind,
      item: index === 0 ? 'originium_ore' : null,
    })),
  };
}

function makeSaveDetail(id: string, name: string): GameSaveDetail {
  return {
    slot: {
      version: 4,
      id,
      name,
      created_at_ms: 1,
      updated_at_ms: 2,
    },
    snapshots: [],
  };
}

function makeSaveSummary(id: string, name: string): GameSaveSummary {
  return {
    id,
    name,
    created_at_ms: 1,
    updated_at_ms: 2,
    snapshot_count: 0,
    valid: true,
  };
}

/** 统一测试用假 WebSocket 连接与桩环境安装器。 */
interface FakeSocketInstance {
  readyState: number;
  onopen: (() => void) | null;
  onmessage: ((ev: { data: string }) => void) | null;
  onclose: ((ev?: { code?: number; reason?: string }) => void) | null;
  onerror: (() => void) | null;
  send(data: string): void;
  close(): void;
}

function installFakeWebSocket() {
  const sent: Array<Record<string, unknown>> = [];
  const sockets: FakeSocketInstance[] = [];
  class FakeSocket implements FakeSocketInstance {
    static CONNECTING = 0;
    static OPEN = 1;
    static CLOSING = 2;
    static CLOSED = 3;
    readyState = FakeSocket.CONNECTING;
    onopen: (() => void) | null = null;
    onmessage: ((ev: { data: string }) => void) | null = null;
    onclose: ((ev?: { code?: number; reason?: string }) => void) | null = null;
    onerror: (() => void) | null = null;
    constructor() {
      sockets.push(this);
    }
    send(data: string) {
      sent.push(JSON.parse(data) as Record<string, unknown>);
    }
    close() {
      this.readyState = FakeSocket.CLOSED;
    }
  }
  vi.stubGlobal('window', {
    location: { protocol: 'http:', host: '127.0.0.1:3001' },
    close: vi.fn(),
  });
  vi.stubGlobal('WebSocket', FakeSocket);
  const openSocket = (socket: FakeSocketInstance) => {
    socket.readyState = FakeSocket.OPEN;
    socket.onopen?.();
  };
  return { sent, sockets, openSocket };
}

/** 建立并打开一条可手动回执/推送的假 WebSocket 连接。 */
function openFakeGameSocket() {
  const env = installFakeWebSocket();
  useGameStore.getState().connect();
  env.openSocket(env.sockets[0]);
  return env;
}

/** 为当前检视订阅返回回执，并等待 Promise 回调落定。 */
async function ackLastSubscribe(
  sent: Array<Record<string, unknown>>,
  ok = true,
  error?: string,
) {
  const last = sent.at(-1)!;
  useGameStore.getState().applyServerMessage({
    type: 'ack',
    req_id: last.req_id as string,
    ok,
    error,
  });
  await Promise.resolve();
  await Promise.resolve();
}

describe('gameStore 实时消息状态机与 simFrameBuffer', () => {
  beforeEach(() => {
    clearSimFrameBuffer();
    useGameStore.getState().disconnect();
    useGameStore.getState().applyServerMessage({ type: 'idle' });
    useGameStore.setState({
      appExited: false,
      actionError: null,
      canQuitApp: null,
      saves: [],
      savesError: null,
      savesLoading: false,
      saveDetails: {},
      saveDetailLoading: {},
      saveDetailErrors: {},
      warehouseOpen: false,
      warehouseError: null,
      warehouseBusy: false,
    });
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it('收到 snapshot 与 frame 后正确展开画布布局并写入高频帧缓冲', () => {
    const store = useGameStore.getState();
    const v0 = simFrameBuffer.version;
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });

    let state = useGameStore.getState();
    expect(state.viewRegion).toBe('valley_iv');
    expect(state.viewZone).toBe('hub');
    expect(state.layout).not.toBeNull();
    expect(state.topology).not.toBeNull();

    store.applyServerMessage({ type: 'frame', ...makeFrame() });
    expect(simFrameBuffer.version).toBe(v0 + 1);
    state = useGameStore.getState();
    expect(state.tick).toBe(24);
    expect(state.speed).toBe(2);
    expect(state.powerGenW).toBe(6800);
    expect(state.warehouse.originium_ore).toBe(1200);
    expect(state.inTransitCount).toBe(1);

    expect(simFrameBuffer.active).toBe(true);
    expect(simFrameBuffer.region).toBe('valley_iv');
    expect(simFrameBuffer.zone).toBe('hub');
    const hits = simFrameBuffer.cellItems.filter(
      (item) => item.x === 5 && item.y === 6,
    );
    expect(hits).toHaveLength(1);
    expect(hits[0].item).toBe('originium_ore');
  });

  it('收到 idle 时清空会话与高频帧缓冲', () => {
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });
    store.applyServerMessage({ type: 'frame', ...makeFrame() });
    store.applyServerMessage({ type: 'idle' });

    const state = useGameStore.getState();
    expect(state.session).toBeNull();
    expect(state.layout).toBeNull();
    expect(simFrameBuffer.active).toBe(false);
    expect(simFrameBuffer.cellItems).toHaveLength(0);
  });

  it('结束游戏请求失败时不置 appExited 并保留会话', async () => {
    const store = useGameStore.getState();
    useGameStore.setState({ canQuitApp: true });
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify({ error: '磁盘空间不足' }), {
          status: 500,
          headers: { 'content-type': 'application/json' },
        }),
      ),
    );

    const exited = await useGameStore.getState().quitApp();
    expect(exited).toBe(false);
    const state = useGameStore.getState();
    expect(state.appExited).toBe(false);
    expect(state.session).not.toBeNull();
    expect(state.actionError).toContain('磁盘空间不足');
  });

  it('纯前端模式不允许结束应用：动作直接拒绝且不发起退出请求', async () => {
    const store = useGameStore.getState();
    useGameStore.setState({ canQuitApp: false });
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });
    const fetchSpy = vi.fn();
    vi.stubGlobal('fetch', fetchSpy);

    const exited = await useGameStore.getState().quitApp();

    expect(exited).toBe(false);
    expect(fetchSpy).not.toHaveBeenCalled();
    const state = useGameStore.getState();
    expect(state.appExited).toBe(false);
    expect(state.session).not.toBeNull();
  });

  it('能力刷新读取服务端宿主声明，失败时回落为不可结束应用', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify({ can_quit: true }), {
          status: 200,
          headers: { 'content-type': 'application/json' },
        }),
      ),
    );
    await useGameStore.getState().refreshCapabilities();
    expect(useGameStore.getState().canQuitApp).toBe(true);

    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new Error('网络不可用')));
    await useGameStore.getState().refreshCapabilities();
    expect(useGameStore.getState().canQuitApp).toBe(false);
  });

  it('旧 WebSocket 的延迟 onclose 不会污染新连接的已连接状态', () => {
    const { sockets, openSocket } = installFakeWebSocket();

    useGameStore.getState().connect();
    expect(sockets).toHaveLength(1);
    const first = sockets[0];
    openSocket(first);
    expect(useGameStore.getState().wsStatus).toBe('connected');

    // 断开并立即重新建立新连接；旧 socket 的 onclose 随后才迟到触发
    useGameStore.getState().disconnect();
    useGameStore.getState().connect();
    expect(sockets).toHaveLength(2);
    openSocket(sockets[1]);
    expect(useGameStore.getState().wsStatus).toBe('connected');

    first.onclose?.();
    expect(useGameStore.getState().wsStatus).toBe('connected');
  });

  it('收到 4001 (superseded) 关闭码后进入接管态并停止自动重连，手动 connect 可重新接管', () => {
    vi.useFakeTimers();
    const { sockets, openSocket } = installFakeWebSocket();

    useGameStore.getState().connect();
    expect(sockets).toHaveLength(1);
    const first = sockets[0];
    openSocket(first);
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
    openSocket(sockets[1]);
    expect(useGameStore.getState().wsStatus).toBe('connected');

    vi.useRealTimers();
  });

  it('迟到的保存 HTTP 响应若 session_id 不匹配当前活跃会话，不得覆盖当前会话绑定', async () => {
    const store = useGameStore.getState();
    const snapA = makeSessionLayout();
    store.applyServerMessage({ type: 'layout', ...snapA });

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

    // 保存途中已切换到会话 B（save-2）
    const snapB: SessionLayout = {
      ...makeSessionLayout(),
      session_id: 'sess-b',
      save_id: 'save-2',
      save_name: '存档 B',
    };
    useGameStore.getState().applyServerMessage({ type: 'layout', ...snapB });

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
          },
          snapshot: {
            version: 5,
            id: 'snap-a-2',
            seq: 2,
            kind: 'manual',
            created_at_ms: 2,
            tick: 10,
            world_secs: 5,
            active_region: 'valley_iv',
            active_zones: { valley_iv: 'hub' },
            regions: {},
          },
        }),
        { status: 200, headers: { 'content-type': 'application/json' } },
      ),
    );
    await inflight;

    // 当前活跃会话必须仍保持为 B。
    const current = useGameStore.getState();
    expect(current.session?.session_id).toBe('sess-b');
    expect(current.session?.save_id).toBe('save-2');
    expect(current.session?.save_name).toBe('存档 B');
  });

  it('丢弃不匹配当前会话或布局的迟到帧，并在新快照到达时清空旧帧缓存', () => {
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });
    store.applyServerMessage({ type: 'frame', ...makeFrame() });
    expect(simFrameBuffer.active).toBe(true);
    expect(useGameStore.getState().tick).toBe(24);
    const version = simFrameBuffer.version;

    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ session_id: 'sess-old', tick: 99 }),
    });
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ layout_rev: 2, tick: 100 }),
    });
    expect(useGameStore.getState().tick).toBe(24);
    expect(simFrameBuffer.version).toBe(version);

    store.applyServerMessage({
      type: 'layout',
      ...makeSessionLayout(),
      session_id: 'sess-next',
    });
    expect(useGameStore.getState().session?.session_id).toBe('sess-next');
    expect(simFrameBuffer.active).toBe(false);
  });

  it('切换地区会重置为当地默认模式：四号谷地关闭管道，武陵默认开启管道', () => {
    const store = useGameStore.getState();
    store.setLayers({ ...DEFAULT_LAYERS });
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });

    let state = useGameStore.getState();
    expect(state.viewRegion).toBe('valley_iv');
    expect(state.layers.pipe).toBe(false);
    expect(state.layers.gas).toBe(false);
    expect(state.layers.formation).toBe(false);
    expect(state.layers.pipeFocus).toBe(false);

    store.setLayers({ ...DEFAULT_LAYERS, power: true });
    store.selectView('wuling', 'city');
    state = useGameStore.getState();
    expect(state.viewRegion).toBe('wuling');
    expect(state.layers.pipe).toBe(true);
    expect(state.layers.gas).toBe(true);
    expect(state.layers.formation).toBe(true);
    expect(state.layers.pipeFocus).toBe(false);
    expect(state.layers.power).toBe(false);

    store.toggleLayer('pipeFocus');
    expect(useGameStore.getState().layers.pipeFocus).toBe(true);
    store.selectView('valley_iv', 'hub');
    state = useGameStore.getState();
    expect(state.viewRegion).toBe('valley_iv');
    expect(state.layers.pipe).toBe(false);
    expect(state.layers.pipeFocus).toBe(false);
  });

  it('存档详情读取失败后记录错误，重试成功会清除错误并回填详情', async () => {
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValueOnce(
          new Response(JSON.stringify({ error: '时间线文件损坏' }), {
            status: 500,
            headers: { 'content-type': 'application/json' },
          }),
        )
        .mockResolvedValueOnce(
          new Response(
            JSON.stringify(makeSaveDetail('save-1', '恢复后的存档')),
            {
              status: 200,
              headers: { 'content-type': 'application/json' },
            },
          ),
        ),
    );

    expect(
      await useGameStore.getState().loadSaveDetail('save-1'),
    ).toBeNull();
    let state = useGameStore.getState();
    expect(state.saveDetailErrors['save-1']).toContain('时间线文件损坏');
    expect(state.saveDetailLoading['save-1']).toBe(false);

    const detail = await useGameStore
      .getState()
      .loadSaveDetail('save-1');
    expect(detail?.slot.name).toBe('恢复后的存档');
    state = useGameStore.getState();
    expect(state.saveDetailErrors['save-1']).toBeUndefined();
    expect(state.saveDetailLoading['save-1']).toBe(false);
    expect(state.saveDetails['save-1']?.slot.name).toBe('恢复后的存档');
  });

  it('同一存档后发放的详情响应先到，较早响应迟到也不覆盖', async () => {
    const resolvers: Array<(response: Response) => void> = [];
    vi.stubGlobal(
      'fetch',
      vi.fn(
        () =>
          new Promise<Response>((resolve) => {
            resolvers.push(resolve);
          }),
      ),
    );

    const earlier = useGameStore.getState().loadSaveDetail('save-1');
    const later = useGameStore.getState().loadSaveDetail('save-1');
    expect(resolvers).toHaveLength(2);

    resolvers[1](
      new Response(JSON.stringify(makeSaveDetail('save-1', '后发结果')), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    );
    await later;
    expect(useGameStore.getState().saveDetails['save-1']?.slot.name).toBe(
      '后发结果',
    );

    resolvers[0](
      new Response(JSON.stringify(makeSaveDetail('save-1', '迟到结果')), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    );
    await earlier;
    expect(useGameStore.getState().saveDetails['save-1']?.slot.name).toBe(
      '后发结果',
    );
  });

  it('刷新存档列表时较早响应迟到，不覆盖后发请求的列表', async () => {
    const resolvers: Array<(response: Response) => void> = [];
    vi.stubGlobal(
      'fetch',
      vi.fn(
        () =>
          new Promise<Response>((resolve) => {
            resolvers.push(resolve);
          }),
      ),
    );

    const earlier = useGameStore.getState().refreshSaves();
    const later = useGameStore.getState().refreshSaves();
    resolvers[1](
      new Response(JSON.stringify([makeSaveSummary('save-2', '后发列表')]), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    );
    await later;
    resolvers[0](
      new Response(JSON.stringify([makeSaveSummary('save-1', '迟到列表')]), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    );
    await earlier;

    const state = useGameStore.getState();
    expect(state.saves.map((save) => save.name)).toEqual(['后发列表']);
    expect(state.savesLoading).toBe(false);
  });

  it('仓库调节失败进入弹窗内错误态，打开弹窗时清空；回执前保持 busy', async () => {
    const { sent } = openFakeGameSocket();

    const pending = useGameStore
      .getState()
      .adjustWarehouse('originium_ore', { delta: 1 });
    expect(sent).toHaveLength(1);
    expect(useGameStore.getState().warehouseBusy).toBe(true);

    useGameStore.getState().applyServerMessage({
      type: 'ack',
      req_id: sent[0].req_id as string,
      ok: false,
      error: '单格超出上限',
    });
    await pending;

    let state = useGameStore.getState();
    expect(state.warehouseBusy).toBe(false);
    expect(state.warehouseError).toBe('单格超出上限');
    expect(state.actionError).toBe('单格超出上限');

    state.setWarehouseOpen(true);
    state = useGameStore.getState();
    expect(state.warehouseOpen).toBe(true);
    expect(state.warehouseError).toBeNull();
  });
  it('设备详情只按当前坐标进入 ready，错误坐标不串入且 idle 时清空', async () => {
    const { sent } = openFakeGameSocket();
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });
    store.setInspect([5, 6]);
    await ackLastSubscribe(sent);

    expect(useGameStore.getState().inspection).toEqual({ status: 'loading', pos: [5, 6] });
    const detail = makeDeviceDetail();
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ inspected: detail }),
    });
    expect(useGameStore.getState().inspection).toEqual({
      status: 'ready',
      pos: [5, 6],
      detail,
    });

    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ inspected: makeDeviceDetail({ pos: [7, 8] }) }),
    });
    expect(useGameStore.getState().inspection).toMatchObject({
      status: 'unsupported',
      pos: [5, 6],
    });

    store.applyServerMessage({ type: 'idle' });
    expect(useGameStore.getState().inspectPos).toBeNull();
    expect(useGameStore.getState().inspection).toEqual({ status: 'idle' });
  });

  it('8 类 1×1 物流功能件逐一选中都能顺序进入 ready，桥接器保留两条通道', async () => {
    const { sent } = openFakeGameSocket();
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });

    for (const [index, fitting] of LOGISTICS_FITTINGS.entries()) {
      const pos: [number, number] = [5 + index * 2, 6];
      store.setInspect(pos);
      expect(sent.at(-1)).toMatchObject({ type: 'subscribe', inspect: pos });
      await ackLastSubscribe(sent);
      const detail: DeviceRuntimeDetail = makeLogisticsDetail(
        fitting.kind,
        fitting.channel,
        fitting.nodeKinds,
        pos,
      );
      store.applyServerMessage({
        type: 'frame',
        ...makeFrame({ inspected: detail }),
      });
      expect(useGameStore.getState().inspection).toEqual({
        status: 'ready',
        pos,
        detail,
      });
      if (fitting.nodeKinds.length === 2) {
        expect((detail as LogisticsRuntimeDetail).channels.map((ch) => ch.kind)).toEqual([
          'connector_ns',
          'connector_ew',
        ]);
      }
    }
  });

  it('服务端确认订阅但没有详情时退出 loading，同坐标可重新订阅重试', async () => {
    const { sent } = openFakeGameSocket();
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });

    store.setInspect([5, 6]);
    await ackLastSubscribe(sent);
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ inspected: undefined }),
    });
    expect(useGameStore.getState().inspection).toEqual({
      status: 'unsupported',
      pos: [5, 6],
      message: '该对象没有可展示的实时运行详情',
    });

    const count = sent.length;
    store.setInspect([5, 6]);
    expect(sent).toHaveLength(count + 1);
    expect(sent.at(-1)).toMatchObject({ type: 'subscribe', inspect: [5, 6] });
    await ackLastSubscribe(sent);
    const detail = makeLogisticsDetail('belt_admission', 'belt', ['admission']);
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ inspected: detail }),
    });
    expect(useGameStore.getState().inspection.status).toBe('ready');
  });

  it('收到详情帧前超过等待时限转为 error，同坐标重试后恢复 ready', async () => {
    vi.useFakeTimers();
    const { sent } = openFakeGameSocket();
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });

    store.setInspect([5, 6]);
    await ackLastSubscribe(sent);
    vi.advanceTimersByTime(4999);
    expect(useGameStore.getState().inspection.status).toBe('loading');
    vi.advanceTimersByTime(1);
    expect(useGameStore.getState().inspection).toEqual({
      status: 'error',
      pos: [5, 6],
      message: '读取对象运行状态超时，请重试',
    });

    const count = sent.length;
    store.setInspect([5, 6]);
    expect(sent).toHaveLength(count + 1);
    await ackLastSubscribe(sent);
    const detail = makeLogisticsDetail('belt_connector', 'belt', ['connector_ns', 'connector_ew']);
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ inspected: detail }),
    });
    expect(useGameStore.getState().inspection).toEqual({
      status: 'ready',
      pos: [5, 6],
      detail,
    });
    store.disconnect();
  });

  it('订阅失败转为 error 并保留具体原因，同坐标可重试成功', async () => {
    const { sent } = openFakeGameSocket();
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });

    store.setInspect([5, 6]);
    await ackLastSubscribe(sent, false, '检视目标非法');
    expect(useGameStore.getState().inspection).toEqual({
      status: 'error',
      pos: [5, 6],
      message: '检视目标非法',
    });

    const count = sent.length;
    store.setInspect([5, 6]);
    expect(sent).toHaveLength(count + 1);
    await ackLastSubscribe(sent);
    const detail = makeLogisticsDetail('pipe_converger', 'pipe', ['converger']);
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({ inspected: detail }),
    });
    expect(useGameStore.getState().inspection.status).toBe('ready');
  });

  it('setInspect 通过 subscribe 携带坐标，重复选择不重复发送，关闭时复位', async () => {
    const { sent } = openFakeGameSocket();
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });

    store.setInspect([5, 6]);
    const first = sent.at(-1)!;
    expect(first).toMatchObject({
      type: 'subscribe',
      region: 'valley_iv',
      zone: 'hub',
      inspect: [5, 6],
    });
    await ackLastSubscribe(sent);
    expect(useGameStore.getState().inspectPos).toEqual([5, 6]);
    expect(useGameStore.getState().inspection.status).toBe('loading');

    const countAfterSelect = sent.length;
    store.setInspect([5, 6]);
    expect(sent).toHaveLength(countAfterSelect);

    store.setInspect(null);
    const cleared = sent.at(-1)!;
    expect(cleared).toMatchObject({ type: 'subscribe', inspect: null });
    await ackLastSubscribe(sent);
    expect(useGameStore.getState().inspectPos).toBeNull();
    expect(useGameStore.getState().inspection).toEqual({ status: 'idle' });
  });

  it('丢弃错地区/错基地与切换订阅窗口期内的帧，且 selectView 被拒时回滚至原视角', async () => {
    const { sent } = openFakeGameSocket();
    const store = useGameStore.getState();
    store.applyServerMessage({ type: 'layout', ...makeSessionLayout() });
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({
        region: 'valley_iv',
        zone: 'hub',
        tick: 24,
        warehouse: { originium_ore: 1200 },
      }),
    });
    expect(useGameStore.getState().warehouse.originium_ore).toBe(1200);

    // 错地区帧必须直接丢弃，不污染当前地区总仓与帧缓冲。
    const versionBeforeWrong = simFrameBuffer.version;
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({
        region: 'wuling',
        zone: 'city',
        tick: 99,
        warehouse: { originium_ore: 9999 },
      }),
    });
    expect(useGameStore.getState().tick).toBe(24);
    expect(useGameStore.getState().warehouse.originium_ore).toBe(1200);
    expect(simFrameBuffer.version).toBe(versionBeforeWrong);

    // 切换至武陵城：未收到 subscribe ack 前，窗口期内到达的帧均不得写入。
    store.selectView('wuling', 'city');
    expect(useGameStore.getState().viewRegion).toBe('wuling');
    expect(simFrameBuffer.active).toBe(false);
    const versionWhilePending = simFrameBuffer.version;
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({
        region: 'wuling',
        zone: 'city',
        tick: 25,
        warehouse: { originium_ore: 555 },
      }),
    });
    expect(simFrameBuffer.version).toBe(versionWhilePending);
    expect(useGameStore.getState().warehouse.originium_ore).toBe(1200);

    // 若本次视角切换被服务端拒绝，视角应回滚回原四号谷地枢纽区并记录错误。
    await ackLastSubscribe(sent, false, '目标基地不可用');
    let state = useGameStore.getState();
    expect(state.viewRegion).toBe('valley_iv');
    expect(state.viewZone).toBe('hub');
    expect(state.actionError).toBe('目标基地不可用');

    // 重新切换并确认 ack 后，武陵帧正常生效。
    store.selectView('wuling', 'city');
    await ackLastSubscribe(sent, true);
    store.applyServerMessage({
      type: 'frame',
      ...makeFrame({
        region: 'wuling',
        zone: 'city',
        tick: 30,
        warehouse: { originium_ore: 777 },
      }),
    });
    state = useGameStore.getState();
    expect(state.viewRegion).toBe('wuling');
    expect(state.tick).toBe(30);
    expect(state.warehouse.originium_ore).toBe(777);
  });

  it('删除存档立即失效在途详情请求，迟到响应不回写；并发写操作不互相提前清零 busy', async () => {
    let resolveDetail!: (res: Response) => void;
    let resolveRename!: (res: Response) => void;
    let resolveSave!: (res: Response) => void;
    const detailPromise = new Promise<Response>((resolve) => {
      resolveDetail = resolve;
    });
    const renamePromise = new Promise<Response>((resolve) => {
      resolveRename = resolve;
    });
    const savePromise = new Promise<Response>((resolve) => {
      resolveSave = resolve;
    });

    vi.stubGlobal(
      'fetch',
      vi.fn((url: string, init?: RequestInit) => {
        if (url === '/api/saves/save-del' && (!init?.method || init.method === 'GET')) {
          return detailPromise;
        }
        if (url === '/api/saves/save-del' && init?.method === 'DELETE') {
          return Promise.resolve(
            new Response(JSON.stringify({ deleted_id: 'save-del' }), {
              status: 200,
              headers: { 'content-type': 'application/json' },
            }),
          );
        }
        if (url === '/api/saves/save-keep' && init?.method === 'PATCH') {
          return renamePromise;
        }
        if (url === '/api/session/save' && init?.method === 'POST') {
          return savePromise;
        }
        return Promise.resolve(
          new Response(JSON.stringify([]), {
            status: 200,
            headers: { 'content-type': 'application/json' },
          }),
        );
      }),
    );

    // 1. 先发起详情请求，请求未完成时删除该存档，随后旧详情响应迟到不得回写。
    const inflightDetail = useGameStore.getState().loadSaveDetail('save-del');
    expect(useGameStore.getState().saveDetailLoading['save-del']).toBe(true);
    await useGameStore.getState().removeSave('save-del');
    expect(useGameStore.getState().saveDetailLoading['save-del']).toBeUndefined();
    expect(useGameStore.getState().saveDetailErrors['save-del']).toBeUndefined();

    resolveDetail(
      new Response(JSON.stringify(makeSaveDetail('save-del', '已删存档')), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    );
    expect(await inflightDetail).toBeNull();
    expect(useGameStore.getState().saveDetails['save-del']).toBeUndefined();
    expect(useGameStore.getState().saveDetailLoading['save-del']).toBeUndefined();

    // 2. 并发执行 session 与 saves 两个写操作：先结束一个时 actionBusy 仍应保持 true。
    const pSave = useGameStore.getState().saveCurrent({ label: '手动' });
    const pRename = useGameStore.getState().renameSave('save-keep', '新名字');
    expect(useGameStore.getState().busyScopes).toEqual({ session: true, saves: true });
    expect(useGameStore.getState().actionBusy).toBe(true);

    resolveRename(
      new Response(
        JSON.stringify({
          version: 4,
          id: 'save-keep',
          name: '新名字',
          created_at_ms: 1,
          updated_at_ms: 2,
        }),
        { status: 200, headers: { 'content-type': 'application/json' } },
      ),
    );
    await pRename;
    expect(useGameStore.getState().busyScopes).toEqual({ session: true, saves: false });
    expect(useGameStore.getState().actionBusy).toBe(true);

    resolveSave(
      new Response(JSON.stringify({ error: '测试中断' }), {
        status: 500,
        headers: { 'content-type': 'application/json' },
      }),
    );
    await pSave;
    expect(useGameStore.getState().busyScopes).toEqual({ session: false, saves: false });
    expect(useGameStore.getState().actionBusy).toBe(false);
  });

});
