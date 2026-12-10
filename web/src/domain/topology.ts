/**
 * 静态面贴合端口连通性分析与上下游链路追踪（纯 TS，供 2D / 3D 视图共用）。
 *
 * 用于在不运行离散仿真的静态观察阶段，立即标出：
 * - 每个建筑物理端口是否已与相邻传送带/管道/物流件成功面贴合对接；
 * - 点击任意建筑或管线时，快速追踪其上游来源与下游去向整条链路。
 */

import {
  type ResolvedBaseLayout,
  type ResolvedBuilding,
  directionDelta,
  oppositeDirection,
} from './geometry';
import type { Direction, PortKind, SelectionRef } from './types';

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
  /** 逻辑节点有向邻接表（用于上下游链路追踪）。 */
  upstreamOf: Map<NodeRefKey, Set<NodeRefKey>>;
  downstreamOf: Map<NodeRefKey, Set<NodeRefKey>>;
}

interface EndpointSlot {
  ref: SelectionRef;
  label: string;
}

export function selectionToKey(ref: SelectionRef): NodeRefKey {
  return `${ref.type}:${ref.index}`;
}

export function parseSelectionKey(key: NodeRefKey): SelectionRef {
  const [type, idx] = key.split(':');
  return {
    type: type as SelectionRef['type'],
    index: Number(idx),
  };
}

function faceKey(channel: PortKind, x: number, y: number, dir: Direction): string {
  return `${channel}:${x},${y}:${dir}`;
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

function addEdge(
  upstreamOf: Map<NodeRefKey, Set<NodeRefKey>>,
  downstreamOf: Map<NodeRefKey, Set<NodeRefKey>>,
  from: SelectionRef,
  to: SelectionRef,
): void {
  const fk = selectionToKey(from);
  const tk = selectionToKey(to);
  if (fk === tk) return;
  if (!downstreamOf.has(fk)) downstreamOf.set(fk, new Set());
  downstreamOf.get(fk)!.add(tk);
  if (!upstreamOf.has(tk)) upstreamOf.set(tk, new Set());
  upstreamOf.get(tk)!.add(fk);
}

function registerLogisticsConnector(
  b: ResolvedBuilding,
  inMap: Map<string, EndpointSlot>,
  outMap: Map<string, EndpointSlot>,
): void {
  const ch = b.logisticsChannel;
  if (!ch) return;
  const slot: EndpointSlot = {
    ref: { type: 'building', index: b.index },
    label: b.def.name,
  };
  const dirs: Direction[] = ['north', 'east', 'south', 'west'];
  for (const dir of dirs) {
    // 十字桥接器四个方向均可按对端角色双向导通，同时注册进出面供静态匹配。
    inMap.set(faceKey(ch, b.x, b.y, dir), slot);
    outMap.set(faceKey(ch, b.x, b.y, dir), slot);
  }
}

/** 基于展开后的基地布局构建静态面贴合连通图。 */
export function buildStaticTopology(layout: ResolvedBaseLayout): StaticTopology {
  const inMap = new Map<string, EndpointSlot>();
  const outMap = new Map<string, EndpointSlot>();

  // 1. 注册全部建筑与 1×1 物流件端口面
  for (const b of layout.buildings) {
    const slot: EndpointSlot = {
      ref: { type: 'building', index: b.index },
      label: b.def.name,
    };
    if (b.logisticsKind === 'connector') {
      registerLogisticsConnector(b, inMap, outMap);
      continue;
    }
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
    const slot: EndpointSlot = {
      ref: { type: 'belt', index: seg.index },
      label: `传送带 #${seg.index}`,
    };
    inMap.set(faceKey('belt', first.x, first.y, first.dirIn), slot);
    outMap.set(faceKey('belt', last.x, last.y, last.dirOut), slot);
  }

  for (const seg of layout.pipes) {
    if (seg.cells.length === 0) continue;
    const first = seg.cells[0];
    const last = seg.cells[seg.cells.length - 1];
    const slot: EndpointSlot = {
      ref: { type: 'pipe', index: seg.index },
      label: `管道 #${seg.index}`,
    };
    inMap.set(faceKey('pipe', first.x, first.y, first.dirIn), slot);
    outMap.set(faceKey('pipe', last.x, last.y, last.dirOut), slot);
  }

  // 3. 匹配端口并建立有向图
  const upstreamOf = new Map<NodeRefKey, Set<NodeRefKey>>();
  const downstreamOf = new Map<NodeRefKey, Set<NodeRefKey>>();
  const buildingPorts = new Map<number, PortConnectionInfo[]>();

  for (const b of layout.buildings) {
    const selfRef: SelectionRef = { type: 'building', index: b.index };
    const infos: PortConnectionInfo[] = [];
    for (const p of b.ports) {
      const lookup = peerFaceKey(p.kind, p.x, p.y, p.dir);
      const peer =
        p.flow === 'output' ? inMap.get(lookup) : outMap.get(lookup);
      infos.push({
        portIndex: p.portIndex,
        connected: Boolean(peer),
        peer: peer?.ref ?? null,
        peerLabel: peer?.label ?? null,
      });
      if (peer) {
        if (p.flow === 'output') {
          addEdge(upstreamOf, downstreamOf, selfRef, peer.ref);
        } else {
          addEdge(upstreamOf, downstreamOf, peer.ref, selfRef);
        }
      }
    }
    buildingPorts.set(b.index, infos);
  }

  // 暗管配对连边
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
      addEdge(
        upstreamOf,
        downstreamOf,
        { type: 'building', index: fromIdx },
        { type: 'building', index: toIdx },
      );
    }
  }

  // 传送带与管道连通摘要
  const beltLinks = new Map<number, PathConnectionInfo>();
  for (const seg of layout.belts) {
    if (seg.cells.length === 0) continue;
    const first = seg.cells[0];
    const last = seg.cells[seg.cells.length - 1];
    const up = outMap.get(peerFaceKey('belt', first.x, first.y, first.dirIn));
    const down = inMap.get(peerFaceKey('belt', last.x, last.y, last.dirOut));
    const selfRef: SelectionRef = { type: 'belt', index: seg.index };
    if (up) addEdge(upstreamOf, downstreamOf, up.ref, selfRef);
    if (down) addEdge(upstreamOf, downstreamOf, selfRef, down.ref);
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
    const selfRef: SelectionRef = { type: 'pipe', index: seg.index };
    if (up) addEdge(upstreamOf, downstreamOf, up.ref, selfRef);
    if (down) addEdge(upstreamOf, downstreamOf, selfRef, down.ref);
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

/** 从选中实体出发，分别向外追踪直接相连的物流链路（遇到常规生产设备后停止继续穿透，避免全图炸亮）。 */
export function traceConnectedChain(
  layout: ResolvedBaseLayout,
  topology: StaticTopology,
  origin: SelectionRef,
): { upstream: Set<NodeRefKey>; downstream: Set<NodeRefKey> } {
  const isPassThrough = (key: NodeRefKey): boolean => {
    const ref = parseSelectionKey(key);
    if (ref.type === 'belt' || ref.type === 'pipe') return true;
    const b = layout.buildings[ref.index];
    if (!b) return false;
    return (
      b.logisticsKind !== null ||
      (typeof b.def.role === 'object' && 'conduit' in b.def.role)
    );
  };

  const walk = (adj: Map<NodeRefKey, Set<NodeRefKey>>): Set<NodeRefKey> => {
    const startKey = selectionToKey(origin);
    const visited = new Set<NodeRefKey>();
    const queue: NodeRefKey[] = [];

    for (const next of adj.get(startKey) ?? []) {
      visited.add(next);
      if (isPassThrough(next)) queue.push(next);
    }

    while (queue.length > 0) {
      const curr = queue.shift()!;
      for (const next of adj.get(curr) ?? []) {
        if (next === startKey || visited.has(next)) continue;
        visited.add(next);
        if (isPassThrough(next)) {
          queue.push(next);
        }
      }
    }
    return visited;
  };

  return {
    upstream: walk(topology.upstreamOf),
    downstream: walk(topology.downstreamOf),
  };
}
