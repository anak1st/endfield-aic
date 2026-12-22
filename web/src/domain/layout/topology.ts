/**
 * 静态面贴合端口连通性分析与上下游链路追踪（纯 TS，供 2D / 3D 视图共用）。
 *
 * 严格对齐 `aic-sim::compiler::wiring` 拓扑语义：
 * - 十字桥接器（`belt_connector` / `pipe_connector`）拆分为南北（NS）与东西（EW）两条独立直通通道，
 *   经不动点传播推导各通道实际流向，杜绝正交交叉带线串流；
 * - 分流器（1 入 3 出）、汇流器（3 入 1 出）、准入口（1 入 1 出）按真实物理端口单向导通；
 * - 仓库存取线（`warehouse_bus_source` / `warehouse_bus_segment`）与贴合的存货口/取货口建立有向联动，
 *   点击存取线时穿透存取口直达对应传送带与终端设备。
 */

import {
  type ResolvedBaseLayout,
  type ResolvedBuilding,
  directionDelta,
  oppositeDirection,
  } from '@/domain/layout/geometry';
import type { Direction,
  PortKind,
} from '@/domain/model/catalog';
import { SelectionRef } from '@/domain/model/viewport';

export type NodeRefKey = string;

export interface PortConnectionInfo {
  portIndex: number;
  connected: boolean;
  peer: SelectionRef | null;
  peerLabel: string | null;
}

export interface PathConnectionInfo {
  index: number;
  inConnected: boolean;
  outConnected: boolean;
  upstream: SelectionRef | null;
  downstream: SelectionRef | null;
}

export interface StaticTopology {
  /** 按 `buildingIndex` 索引的各物理端口连通详情。 */
  buildingPorts: Map<number, PortConnectionInfo[]>;
  beltLinks: Map<number, PathConnectionInfo>;
  pipeLinks: Map<number, PathConnectionInfo>;
  /** 逻辑节点有向邻接表（含桥接器 `connector_ns:*` / `connector_ew:*` 独立通道节点）。 */
  upstreamOf: Map<NodeRefKey, Set<NodeRefKey>>;
  downstreamOf: Map<NodeRefKey, Set<NodeRefKey>>;
}

interface EndpointSlot {
  /** 拓扑图内部节点键（桥接器按 NS / EW 通道拆分，常规实体同 `selectionToKey`）。 */
  nodeKey: NodeRefKey;
  /** 面向 UI 与跳转的可选中实体引用。 */
  ref: SelectionRef;
  label: string;
}

interface ConnectorChannelState {
  building: ResolvedBuilding;
  channel: PortKind;
  nsKey: NodeRefKey;
  ewKey: NodeRefKey;
  /** 南北通道出口方向（`south` 表示北入南出，`north` 表示南入北出）。 */
  nsOut: 'north' | 'south' | null;
  /** 东西通道出口方向（`east` 表示西入东出，`west` 表示东入西出）。 */
  ewOut: 'east' | 'west' | null;
}

export function selectionToKey(ref: SelectionRef): NodeRefKey {
  return `${ref.type}:${ref.index}`;
}

export function parseSelectionKey(key: NodeRefKey): SelectionRef {
  const [type, idx] = key.split(':');
  if (type === 'connector_ns' || type === 'connector_ew') {
    return { type: 'building', index: Number(idx) };
  }
  return {
    type: type as SelectionRef['type'],
    index: Number(idx),
  };
}

function normalizeDisplayKey(key: NodeRefKey): NodeRefKey {
  if (key.startsWith('connector_ns:') || key.startsWith('connector_ew:')) {
    return `building:${key.split(':')[1]}`;
  }
  return key;
}

function faceKey(channel: PortKind, x: number, y: number, dir: Direction): string {
  return `${channel}:${x},${y}:${dir}`;
}

function parseFaceKey(
  key: string,
): { channel: PortKind; x: number; y: number; dir: Direction } {
  const [channel, coord, dir] = key.split(':');
  const [xs, ys] = coord.split(',');
  return {
    channel: channel as PortKind,
    x: Number(xs),
    y: Number(ys),
    dir: dir as Direction,
  };
}

function peerFaceKey(
  channel: PortKind,
  x: number,
  y: number,
  dir: Direction,
): string {
  const [dx, dy] = directionDelta(dir);
  return faceKey(channel, x + dx, y + dy, oppositeDirection(dir));
}

function addEdgeKey(
  upstreamOf: Map<NodeRefKey, Set<NodeRefKey>>,
  downstreamOf: Map<NodeRefKey, Set<NodeRefKey>>,
  fromKey: NodeRefKey,
  toKey: NodeRefKey,
): void {
  if (fromKey === toKey) return;
  if (!downstreamOf.has(fromKey)) downstreamOf.set(fromKey, new Set());
  downstreamOf.get(fromKey)!.add(toKey);
  if (!upstreamOf.has(toKey)) upstreamOf.set(toKey, new Set());
  upstreamOf.get(toKey)!.add(fromKey);
}

function isWarehouseBus(def: ResolvedBuilding['def']): boolean {
  return (
    typeof def.role === 'object' &&
    'warehouse' in def.role &&
    (def.role.warehouse === 'bus_source' ||
      def.role.warehouse === 'bus_segment')
  );
}

function getWarehouseIoRole(
  def: ResolvedBuilding['def'],
): 'loader' | 'unloader' | null {
  if (typeof def.role === 'object' && 'warehouse' in def.role) {
    if (def.role.warehouse === 'loader' || def.role.warehouse === 'unloader') {
      return def.role.warehouse;
    }
  }
  return null;
}

/**
 * 迭代推导所有十字桥接器南北/东西双通道的实际流向，并向端口表注册各自独立的进出面。
 * 采用多轮不动点传播，支持连续紧邻串联的多个桥接器依次推导。
 */
function resolveConnectorChannels(
  connectors: ConnectorChannelState[],
  inMap: Map<string, EndpointSlot>,
  outMap: Map<string, EndpointSlot>,
): void {
  if (connectors.length === 0) return;

  for (let round = 0; round <= connectors.length; round++) {
    let changed = false;
    for (const c of connectors) {
      const { x, y } = c.building;
      const ch = c.channel;
      const ref: SelectionRef = { type: 'building', index: c.building.index };

      // 南北通道推导：北侧有来料或南侧有接料 -> 向南；反之向北
      if (c.nsOut === null) {
        const fromN =
          outMap.has(faceKey(ch, x, y - 1, 'south')) ||
          inMap.has(faceKey(ch, x, y + 1, 'north'));
        const fromS =
          outMap.has(faceKey(ch, x, y + 1, 'north')) ||
          inMap.has(faceKey(ch, x, y - 1, 'south'));
        const resolved: 'north' | 'south' | null =
          fromN && !fromS ? 'south' : fromS && !fromN ? 'north' : null;
        if (resolved) {
          c.nsOut = resolved;
          const slot: EndpointSlot = {
            nodeKey: c.nsKey,
            ref,
            label: c.building.def.name,
          };
          inMap.set(faceKey(ch, x, y, oppositeDirection(resolved)), slot);
          outMap.set(faceKey(ch, x, y, resolved), slot);
          changed = true;
        }
      }

      // 东西通道推导：西侧有来料或东侧有接料 -> 向东；反之向西
      if (c.ewOut === null) {
        const fromW =
          outMap.has(faceKey(ch, x - 1, y, 'east')) ||
          inMap.has(faceKey(ch, x + 1, y, 'west'));
        const fromE =
          outMap.has(faceKey(ch, x + 1, y, 'west')) ||
          inMap.has(faceKey(ch, x - 1, y, 'east'));
        const resolved: 'east' | 'west' | null =
          fromW && !fromE ? 'east' : fromE && !fromW ? 'west' : null;
        if (resolved) {
          c.ewOut = resolved;
          const slot: EndpointSlot = {
            nodeKey: c.ewKey,
            ref,
            label: c.building.def.name,
          };
          inMap.set(faceKey(ch, x, y, oppositeDirection(resolved)), slot);
          outMap.set(faceKey(ch, x, y, resolved), slot);
          changed = true;
        }
      }
    }
    if (!changed) break;
  }
}

/** 基于展开后的基地布局构建静态面贴合连通图。 */
export function buildStaticTopology(layout: ResolvedBaseLayout): StaticTopology {
  const inMap = new Map<string, EndpointSlot>();
  const outMap = new Map<string, EndpointSlot>();
  const connectors: ConnectorChannelState[] = [];
  const connectorByBuildingIndex = new Map<number, ConnectorChannelState>();

  // 1. 注册全部常规建筑与分流/汇流/准入物流件端口面（桥接器延后经不动点推导）
  for (const b of layout.buildings) {
    if (b.logisticsKind === 'connector' && b.logisticsChannel) {
      const state: ConnectorChannelState = {
        building: b,
        channel: b.logisticsChannel,
        nsKey: `connector_ns:${b.index}`,
        ewKey: `connector_ew:${b.index}`,
        nsOut: null,
        ewOut: null,
      };
      connectors.push(state);
      connectorByBuildingIndex.set(b.index, state);
      continue;
    }

    const ref: SelectionRef = { type: 'building', index: b.index };
    const slot: EndpointSlot = {
      nodeKey: selectionToKey(ref),
      ref,
      label: b.def.name,
    };
    for (const p of b.ports) {
      const k = faceKey(p.kind, p.x, p.y, p.dir);
      if (p.flow === 'output') {
        outMap.set(k, slot);
      } else {
        inMap.set(k, slot);
      }
    }
  }

  // 2. 注册全部传送带与高架管道的首尾面
  for (const seg of layout.belts) {
    if (seg.cells.length === 0) continue;
    const first = seg.cells[0];
    const last = seg.cells[seg.cells.length - 1];
    const ref: SelectionRef = { type: 'belt', index: seg.index };
    const slot: EndpointSlot = {
      nodeKey: selectionToKey(ref),
      ref,
      label: `传送带 #${seg.index}`,
    };
    inMap.set(faceKey('belt', first.x, first.y, first.dirIn), slot);
    outMap.set(faceKey('belt', last.x, last.y, last.dirOut), slot);
  }

  for (const seg of layout.pipes) {
    if (seg.cells.length === 0) continue;
    const first = seg.cells[0];
    const last = seg.cells[seg.cells.length - 1];
    const ref: SelectionRef = { type: 'pipe', index: seg.index };
    const slot: EndpointSlot = {
      nodeKey: selectionToKey(ref),
      ref,
      label: `管道 #${seg.index}`,
    };
    inMap.set(faceKey('pipe', first.x, first.y, first.dirIn), slot);
    outMap.set(faceKey('pipe', last.x, last.y, last.dirOut), slot);
  }

  // 3. 迭代推导所有十字桥接器的 NS / EW 独立流向并补注册端口面
  resolveConnectorChannels(connectors, inMap, outMap);

  // 4. 统一按全部 `outMap -> peer inMap` 建立严格有向的物理面贴合连边
  const upstreamOf = new Map<NodeRefKey, Set<NodeRefKey>>();
  const downstreamOf = new Map<NodeRefKey, Set<NodeRefKey>>();

  for (const [fKey, src] of outMap.entries()) {
    const { channel, x, y, dir } = parseFaceKey(fKey);
    const dst = inMap.get(peerFaceKey(channel, x, y, dir));
    if (dst) {
      addEdgeKey(upstreamOf, downstreamOf, src.nodeKey, dst.nodeKey);
    }
  }

  // 5. 生成各建筑物理端口连通明细表（供右侧检视器与端口诊断层展示）
  const buildingPorts = new Map<number, PortConnectionInfo[]>();
  for (const b of layout.buildings) {
    const connState = connectorByBuildingIndex.get(b.index);
    const infos: PortConnectionInfo[] = [];

    for (const p of b.ports) {
      // 桥接器原型列出了 8 个候选双向口，仅对已推导出实际流向的通道口做连通判定
      if (connState) {
        const isNs = p.dir === 'north' || p.dir === 'south';
        const resolvedOut = isNs ? connState.nsOut : connState.ewOut;
        const active =
          resolvedOut !== null &&
          ((p.flow === 'output' && p.dir === resolvedOut) ||
            (p.flow !== 'output' && p.dir === oppositeDirection(resolvedOut)));
        if (!active) {
          infos.push({
            portIndex: p.portIndex,
            connected: false,
            peer: null,
            peerLabel: null,
          });
          continue;
        }
      }

      const lookup = peerFaceKey(p.kind, p.x, p.y, p.dir);
      const peer =
        p.flow === 'output' ? inMap.get(lookup) : outMap.get(lookup);
      infos.push({
        portIndex: p.portIndex,
        connected: Boolean(peer),
        peer: peer?.ref ?? null,
        peerLabel: peer?.label ?? null,
      });
    }
    buildingPorts.set(b.index, infos);
  }

  // 6. 暗管配对连边
  const conduitByPos = new Map<string, number>();
  for (const b of layout.buildings) {
    if (typeof b.def.role === 'object' && 'conduit' in b.def.role) {
      conduitByPos.set(`${b.x},${b.y}`, b.index);
    }
  }
  for (const pair of layout.conduits) {
    const fromIdx = conduitByPos.get(`${pair.from[0]},${pair.from[1]}`);
    const toIdx = conduitByPos.get(`${pair.to[0]},${pair.to[1]}`);
    if (fromIdx !== undefined && toIdx !== undefined) {
      addEdgeKey(
        upstreamOf,
        downstreamOf,
        `building:${fromIdx}`,
        `building:${toIdx}`,
      );
    }
  }

  // 7. 仓库存取线（源桩 / 基段）与贴合的存货口 / 取货口建立有向联动
  const busCellOwner = new Map<string, number>();
  for (const b of layout.buildings) {
    if (!isWarehouseBus(b.def)) continue;
    for (let dy = 0; dy < b.height; dy++) {
      for (let dx = 0; dx < b.width; dx++) {
        busCellOwner.set(`${b.x + dx},${b.y + dy}`, b.index);
      }
    }
  }
  if (busCellOwner.size > 0) {
    const neighbors: [number, number][] = [
      [1, 0],
      [-1, 0],
      [0, 1],
      [0, -1],
    ];
    for (const b of layout.buildings) {
      const ioRole = getWarehouseIoRole(b.def);
      if (!ioRole) continue;
      const touchedBuses = new Set<number>();
      for (let dy = 0; dy < b.height; dy++) {
        for (let dx = 0; dx < b.width; dx++) {
          const cx = b.x + dx;
          const cy = b.y + dy;
          for (const [ox, oy] of neighbors) {
            const owner = busCellOwner.get(`${cx + ox},${cy + oy}`);
            if (owner !== undefined) touchedBuses.add(owner);
          }
        }
      }
      const ioKey = `building:${b.index}`;
      for (const busIdx of touchedBuses) {
        const busKey = `building:${busIdx}`;
        if (ioRole === 'loader') {
          // 仓库存货口将传送带来料送入存取线：存货口 -> 存取线
          addEdgeKey(upstreamOf, downstreamOf, ioKey, busKey);
        } else {
          // 仓库取货口从存取线抽料输出到传送带：存取线 -> 取货口
          addEdgeKey(upstreamOf, downstreamOf, busKey, ioKey);
        }
      }
    }
  }

  // 8. 传送带与管道首尾对接摘要
  const beltLinks = new Map<number, PathConnectionInfo>();
  for (const seg of layout.belts) {
    if (seg.cells.length === 0) continue;
    const first = seg.cells[0];
    const last = seg.cells[seg.cells.length - 1];
    const up = outMap.get(peerFaceKey('belt', first.x, first.y, first.dirIn));
    const down = inMap.get(peerFaceKey('belt', last.x, last.y, last.dirOut));
    beltLinks.set(seg.index, {
      index: seg.index,
      inConnected: Boolean(up),
      outConnected: Boolean(down),
      upstream: up?.ref ?? null,
      downstream: down?.ref ?? null,
    });
  }

  const pipeLinks = new Map<number, PathConnectionInfo>();
  for (const seg of layout.pipes) {
    if (seg.cells.length === 0) continue;
    const first = seg.cells[0];
    const last = seg.cells[seg.cells.length - 1];
    const up = outMap.get(peerFaceKey('pipe', first.x, first.y, first.dirIn));
    const down = inMap.get(peerFaceKey('pipe', last.x, last.y, last.dirOut));
    pipeLinks.set(seg.index, {
      index: seg.index,
      inConnected: Boolean(up),
      outConnected: Boolean(down),
      upstream: up?.ref ?? null,
      downstream: down?.ref ?? null,
    });
  }

  return {
    buildingPorts,
    beltLinks,
    pipeLinks,
    upstreamOf,
    downstreamOf,
  };
}

/**
 * 从选中实体出发，分别向外追踪直接相连的物流链路（遇到常规生产设备后停止继续穿透，避免全图炸亮）。
 *
 * 特殊规则：
 * - 选中十字桥接器时，同时从其 NS 与 EW 双独立通道出发追踪两条正交链路；
 * - 选中仓库存取线源桩/基段时，允许穿透贴合的存货口/取货口继续高亮对应的传送带与终端设备。
 */
export function traceConnectedChain(
  layout: ResolvedBaseLayout,
  topology: StaticTopology,
  origin: SelectionRef,
): { upstream: Set<NodeRefKey>; downstream: Set<NodeRefKey> } {
  const originBuilding =
    origin.type === 'building' ? layout.buildings[origin.index] : undefined;
  const originIsBus = Boolean(
    originBuilding && isWarehouseBus(originBuilding.def),
  );
  const originIsConnector = originBuilding?.logisticsKind === 'connector';
  const originDisplayKey = selectionToKey(origin);

  const startKeys: NodeRefKey[] = originIsConnector
    ? [`connector_ns:${origin.index}`, `connector_ew:${origin.index}`]
    : [originDisplayKey];
  const startSet = new Set<NodeRefKey>(startKeys);

  const isPassThrough = (key: NodeRefKey): boolean => {
    if (key.startsWith('connector_ns:') || key.startsWith('connector_ew:')) {
      return true;
    }
    const ref = parseSelectionKey(key);
    if (ref.type === 'belt' || ref.type === 'pipe') return true;
    const b = layout.buildings[ref.index];
    if (!b) return false;
    if (
      b.logisticsKind !== null ||
      (typeof b.def.role === 'object' && 'conduit' in b.def.role)
    ) {
      return true;
    }
    // 仅当起点本身是存取线源桩/基段时，穿透其贴合的存货口/取货口直达传送带与机器
    return originIsBus && getWarehouseIoRole(b.def) !== null;
  };

  const walk = (adj: Map<NodeRefKey, Set<NodeRefKey>>): Set<NodeRefKey> => {
    const visitedInternal = new Set<NodeRefKey>();
    const queue: NodeRefKey[] = [];

    for (const sk of startKeys) {
      for (const next of adj.get(sk) ?? []) {
        if (startSet.has(next) || visitedInternal.has(next)) continue;
        visitedInternal.add(next);
        if (isPassThrough(next)) queue.push(next);
      }
    }

    while (queue.length > 0) {
      const curr = queue.shift()!;
      for (const next of adj.get(curr) ?? []) {
        if (startSet.has(next) || visitedInternal.has(next)) continue;
        visitedInternal.add(next);
        if (isPassThrough(next)) {
          queue.push(next);
        }
      }
    }

    const displayResult = new Set<NodeRefKey>();
    for (const k of visitedInternal) {
      const normalized = normalizeDisplayKey(k);
      if (normalized !== originDisplayKey) {
        displayResult.add(normalized);
      }
    }
    return displayResult;
  };

  return {
    upstream: walk(topology.upstreamOf),
    downstream: walk(topology.downstreamOf),
  };
}
