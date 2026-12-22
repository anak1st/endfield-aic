/**
 * 设备运行面板的纯领域规则与配置字段构造：角色判定、缓存槽位推导、时间格式化与配置表单描述。
 */

import {
  canConfigureExternalSupply,
  type ResolvedBaseLayout,
  type ResolvedBuilding,
} from '@/domain/layout/geometry';
import type {
  AdmissionSpec,
  BuildingMode,
  BuildingRole,
  FormationPolarity,
  ItemDef,
  PortKind,
  PowerProfile,
} from '@/domain/model/catalog';
import {
  SIM_TICKS_PER_SEC,
  type BuildingConfigPatch,
  type LogisticsNodeKind,
} from '@/domain/model/game';
import { outputSlotLabel } from '@/domain/view/deviceConfig';
import { modeZh } from '@/domain/view/palette';

/** 配置下拉项结构。 */
export interface DeviceConfigOption {
  value: string;
  label: string;
}

/** 当前设备配置字段描述：可选项用下拉框/分段组，布尔项用开关，数值项用只读输入框。 */
export type DeviceConfigField =
  | {
      kind: 'select';
      key: string;
      label: string;
      value: string;
      options: DeviceConfigOption[];
    }
  | { kind: 'switch'; key: string; label: string; checked: boolean }
  | {
      kind: 'number';
      key: string;
      label: string;
      /** `undefined` 表示该功能未启用。 */
      value: number | undefined;
      placeholder?: string;
      suffix?: string;
      min?: number;
      max?: number;
      step?: number;
    };

/** 判断设备是否有可展示的加工、发电、维护或交付通道。 */
export function hasChannelRole(role: BuildingRole): boolean {
  if (typeof role === 'string') {
    return (
      role === 'environment_emitter' ||
      role === 'formation_emitter' ||
      role === 'rebuilding_supply'
    );
  }
  return 'machine' in role || 'reactor' in role || 'thermal_generator' in role;
}

/** 判断设备是否把输入缓存作为共享缓存展示（反应池、储存箱、储罐、暗管）。 */
export function usesSharedBuffer(role: BuildingRole): boolean {
  if (typeof role !== 'object') return false;
  if ('reactor' in role || 'conduit' in role) return true;
  if ('warehouse' in role) {
    const warehouse = role.warehouse;
    return (
      typeof warehouse === 'object' &&
      ('stash' in warehouse || 'tank' in warehouse)
    );
  }
  return false;
}

/** 各缓存池的总槽位数；未知时返回空对象，调用方仅展示已占用槽位。 */
export function getBufferSlotCounts(building: ResolvedBuilding): {
  input?: number;
  output?: number;
  shared?: number;
} {
  const role = building.def.role;
  if (role === 'rebuilding_supply') return { input: 3 };
  if (typeof role !== 'object') return {};
  if ('machine' in role) {
    const layout = role.machine.slot_layouts.find(
      (entry) => entry.mode === building.mode,
    );
    if (!layout) return {};
    return {
      input: layout.input.solid + layout.input.fluid,
      output: layout.output.solid + layout.output.fluid,
    };
  }
  if ('reactor' in role) {
    return { shared: role.reactor.shared_slots };
  }
  if ('thermal_generator' in role) {
    return { input: 1 };
  }
  if ('warehouse' in role) {
    const warehouse = role.warehouse;
    if (typeof warehouse === 'object') {
      if ('stash' in warehouse) return { shared: warehouse.stash.slot_count };
      if ('tank' in warehouse) return { shared: 1 };
    }
    return {};
  }
  if ('conduit' in role) {
    return { shared: 1 };
  }
  return {};
}

/** 判断设备是否为受保护的协议核心或次级协议核心（不可删除，允许移动与旋转）。 */
export function isProtocolCoreRole(role: BuildingRole): boolean {
  return (
    typeof role === 'object' && 'warehouse' in role && role.warehouse === 'core'
  );
}

/** 返回暗管端点的流向角色；非暗管返回 `null`。 */
export function conduitFlowOfRole(
  role: BuildingRole,
): 'inlet' | 'outlet' | null {
  if (typeof role === 'object' && 'conduit' in role) {
    return role.conduit.flow;
  }
  return null;
}

/** 根据配置项键与新值构造提交给后端的增量配置补丁；暗管配对由独立命令处理，返回 `null`。 */
export function buildConfigPatchForChange(
  building: ResolvedBuilding,
  key: string,
  value: string | boolean | number | undefined,
): BuildingConfigPatch | null {
  if (key === 'conduit_link') return null;
  if (key === 'mode') {
    return { mode: (value as BuildingMode) || null };
  }
  if (key === 'item') {
    const next = typeof value === 'string' && value.length > 0 ? value : null;
    return { item: next };
  }
  if (key.startsWith('output-')) {
    const slot = key.slice('output-'.length);
    const next = typeof value === 'string' && value.length > 0 ? value : null;
    return { outputs: { [slot]: next } };
  }
  if (key === 'auto_clear') {
    return { auto_clear: Boolean(value) };
  }
  if (key === 'storage_mode') {
    return { storage_mode: Boolean(value) };
  }
  if (key === 'rate') {
    return { rate: typeof value === 'number' ? value : null };
  }
  if (key === 'limit') {
    return { limit: typeof value === 'number' ? value : null };
  }
  if (key === 'source') {
    const next = typeof value === 'string' && value.length > 0 ? value : null;
    return { source: next };
  }
  if (key === 'sink') {
    return { sink: Boolean(value) };
  }
  if (key.startsWith('formation-')) {
    const slot = Number(key.slice('formation-'.length));
    const slotCount = new Set(
      building.def.ranges.flatMap((range) =>
        typeof range.effect === 'object' && 'formation_zone' in range.effect
          ? [range.effect.formation_zone.slot]
          : [],
      ),
    ).size;
    const nextFormations: FormationPolarity[] = Array.from(
      { length: Math.max(slotCount, slot + 1) },
      (_, index) => building.placement.formations?.[index] ?? 'light',
    );
    nextFormations[slot] = value === 'dark' ? 'dark' : 'light';
    return { formations: nextFormations };
  }
  return null;
}

/** 将坐标格式化为暗管配对选项键值 `"x,y"`。 */
export function formatCoordValue(pos: readonly [number, number]): string {
  return `${pos[0]},${pos[1]}`;
}

/** 将 `"x,y"` 解析为网格坐标；非法或空串返回 `null`。 */
export function parseCoordValue(raw: string): [number, number] | null {
  if (!raw) return null;
  const parts = raw.split(',');
  if (parts.length !== 2) return null;
  const x = Number(parts[0]);
  const y = Number(parts[1]);
  if (!Number.isInteger(x) || !Number.isInteger(y)) return null;
  return [x, y];
}

/** 判断该设备是否有可显示的启停开关。 */
export function canDisableDevice(power: PowerProfile): boolean {
  return (
    power === 'switchable_passive' ||
    power === 'generator' ||
    (typeof power === 'object' && 'consumer' in power)
  );
}

/** 把物流节点类别转换为侧栏可读的通道名。 */
export function logisticsChannelLabel(kind: LogisticsNodeKind): string {
  switch (kind) {
    case 'connector_ns':
      return '南北通道';
    case 'connector_ew':
      return '东西通道';
    case 'splitter':
      return '分流通道';
    case 'converger':
      return '汇流通道';
    case 'admission':
      return '准入通道';
    case 'belt_segment':
      return '传送带路径';
    case 'pipe_segment':
      return '管道路径';
  }
}

/** 把拍数格式化为玩家可读的时长（超过 1 分钟时先对总秒数取整再拆分钟与余秒）。 */
export function formatTicks(ticks: number): string {
  const secs = Math.max(0, ticks / SIM_TICKS_PER_SEC);
  if (secs >= 59.95) {
    const totalRoundedSecs = Math.round(secs);
    const minutes = Math.floor(totalRoundedSecs / 60);
    const rest = totalRoundedSecs % 60;
    return `${minutes} 分 ${rest} 秒`;
  }
  return `${secs.toFixed(1)} 秒`;
}

function isUnloaderRole(role: BuildingRole): boolean {
  return (
    typeof role === 'object' &&
    'warehouse' in role &&
    role.warehouse === 'unloader'
  );
}

function getAdmissionSpec(role: BuildingRole): AdmissionSpec | null {
  if (typeof role === 'object' && 'logistics' in role) {
    return role.logistics.admission ?? null;
  }
  return null;
}

function isAdmissionRole(role: BuildingRole): boolean {
  return (
    typeof role === 'object' &&
    'logistics' in role &&
    role.logistics.kind === 'admission'
  );
}

function isConduitInletRole(role: BuildingRole): boolean {
  return (
    typeof role === 'object' &&
    'conduit' in role &&
    role.conduit.flow === 'inlet'
  );
}

function itemOptionsForPortKind(
  kind: PortKind,
  itemMap: ReadonlyMap<string, ItemDef>,
): DeviceConfigOption[] {
  const options: DeviceConfigOption[] = [{ value: '', label: '未选择' }];
  for (const item of itemMap.values()) {
    const solid = item.matter === 'solid';
    if (kind === 'belt' ? !solid : solid) continue;
    options.push({ value: item.id, label: item.name });
  }
  return options;
}

function withCurrentOption(
  options: DeviceConfigOption[],
  value: string,
  itemMap: ReadonlyMap<string, ItemDef>,
): DeviceConfigOption[] {
  if (!value || options.some((option) => option.value === value)) {
    return options;
  }
  return [...options, { value, label: itemMap.get(value)?.name ?? value }];
}

/** 把设备当前的可选配置整理为结构化配置字段列表。 */
export function buildDeviceConfigFields(
  building: ResolvedBuilding,
  layout: ResolvedBaseLayout,
  itemMap: ReadonlyMap<string, ItemDef>,
): DeviceConfigField[] {
  const placement = building.placement;
  const role = building.def.role;
  const fields: DeviceConfigField[] = [];

  if (building.def.modes.length > 1) {
    fields.push({
      kind: 'select',
      key: 'mode',
      label: '运行模式',
      value: building.mode,
      options: building.def.modes.map((mode) => ({
        value: mode,
        label: `${modeZh(mode)}模式`,
      })),
    });
  }

  const unloader = isUnloaderRole(role);
  const admission = isAdmissionRole(role);
  const admissionChannel =
    typeof role === 'object' && 'logistics' in role
      ? role.logistics.channel
      : null;

  if (placement.item !== undefined || unloader || admission) {
    const value = placement.item ?? '';
    const portKind: PortKind = unloader
      ? 'belt'
      : (admissionChannel ?? 'belt');
    fields.push({
      kind: 'select',
      key: 'item',
      label: unloader ? '出货物品' : '过滤物品',
      value,
      options: withCurrentOption(
        itemOptionsForPortKind(portKind, itemMap),
        value,
        itemMap,
      ),
    });
  }

  const outputSlots = Array.from(
    new Set(
      building.ports
        .filter((port) => port.flow === 'output' && port.slot)
        .map((port) => port.slot!),
    ),
  );
  for (const slot of outputSlots) {
    const portKind =
      building.ports.find(
        (port) => port.flow === 'output' && port.slot === slot,
      )?.kind ?? 'belt';
    const value = placement.outputs?.[slot] ?? '';
    fields.push({
      kind: 'select',
      key: `output-${slot}`,
      label: outputSlotLabel(slot),
      value,
      options: withCurrentOption(
        itemOptionsForPortKind(portKind, itemMap),
        value,
        itemMap,
      ),
    });
  }

  if (
    typeof role === 'object' &&
    'reactor' in role &&
    role.reactor.auto_clear_blocked_channels !== null
  ) {
    fields.push({
      kind: 'switch',
      key: 'auto_clear',
      label: '自动清槽',
      checked: Boolean(placement.auto_clear),
    });
  }
  if (
    typeof role === 'object' &&
    'warehouse' in role &&
    typeof role.warehouse === 'object' &&
    'stash' in role.warehouse
  ) {
    fields.push({
      kind: 'switch',
      key: 'storage_mode',
      label: '仓储模式',
      checked: Boolean(placement.storage_mode),
    });
  }

  const admissionSpec = getAdmissionSpec(role);
  const itemSelected = admission && placement.item !== undefined;
  if (itemSelected) {
    fields.push({
      kind: 'number',
      key: 'rate',
      label: '限速通行',
      value: placement.rate,
      placeholder: '未启用',
      suffix: '/min',
      min: admissionSpec?.min_rate_per_min,
      max: admissionSpec?.max_rate_per_min,
      step: admissionSpec?.rate_step_per_min,
    });
  }
  if (itemSelected && admissionSpec?.supports_limit) {
    fields.push({
      kind: 'number',
      key: 'limit',
      label: '定量通行',
      value: placement.limit,
      placeholder: '未启用',
      suffix: '件',
      min: 1,
      step: 1,
    });
  }
  if (canConfigureExternalSupply(layout, building)) {
    const value = placement.source ?? '';
    const portKind: PortKind = admission
      ? (admissionChannel ?? 'belt')
      : 'pipe';
    fields.push({
      kind: 'select',
      key: 'source',
      label: '外部供料',
      value,
      options: withCurrentOption(
        itemOptionsForPortKind(portKind, itemMap),
        value,
        itemMap,
      ),
    });
  }
  if (placement.sink || isConduitInletRole(role)) {
    fields.push({
      kind: 'switch',
      key: 'sink',
      label: '外部排污',
      checked: Boolean(placement.sink),
    });
  }

  const conduitFlow = conduitFlowOfRole(role);
  if (conduitFlow !== null) {
    const peerFlow = conduitFlow === 'inlet' ? 'outlet' : 'inlet';
    const currentPair = layout.conduits.find((pair) =>
      conduitFlow === 'inlet'
        ? pair.from[0] === building.x && pair.from[1] === building.y
        : pair.to[0] === building.x && pair.to[1] === building.y,
    );
    const currentPeer = currentPair
      ? conduitFlow === 'inlet'
        ? currentPair.to
        : currentPair.from
      : null;
    const currentValue = currentPeer ? formatCoordValue(currentPeer) : '';
    const options: DeviceConfigOption[] = [{ value: '', label: '未配对' }];
    for (const candidate of layout.buildings) {
      if (conduitFlowOfRole(candidate.def.role) !== peerFlow) continue;
      const val = formatCoordValue([candidate.x, candidate.y]);
      const busyElsewhere = layout.conduits.some((pair) => {
        const peer = peerFlow === 'outlet' ? pair.to : pair.from;
        const self = peerFlow === 'outlet' ? pair.from : pair.to;
        return (
          peer[0] === candidate.x &&
          peer[1] === candidate.y &&
          (self[0] !== building.x || self[1] !== building.y)
        );
      });
      options.push({
        value: val,
        label: `${candidate.def.name} (${candidate.x},${candidate.y})${busyElsewhere ? ' · 已配对' : ''}`,
      });
    }
    fields.push({
      kind: 'select',
      key: 'conduit_link',
      label: conduitFlow === 'inlet' ? '配对出口' : '配对入口',
      value: currentValue,
      options,
    });
  }

  const formationSlots = Array.from(
    new Set(
      building.def.ranges.flatMap((range) =>
        typeof range.effect === 'object' && 'formation_zone' in range.effect
          ? [range.effect.formation_zone.slot]
          : [],
      ),
    ),
  ).sort((a, b) => a - b);
  for (const slot of formationSlots) {
    fields.push({
      kind: 'select',
      key: `formation-${slot}`,
      label: formationSlots.length > 1 ? `阵列 ${slot + 1}` : '阵列类型',
      value: placement.formations?.[slot] ?? 'light',
      options: [
        { value: 'light', label: '明' },
        { value: 'dark', label: '晦' },
      ],
    });
  }

  return fields;
}
