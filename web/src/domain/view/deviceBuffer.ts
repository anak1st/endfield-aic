/**
 * 设备内部缓存手动塞料、取料与清空的纯领域规则。
 *
 * 严格对齐后端 `SimWorld::deposit_to_device` / `withdraw_from_device` /
 * `clear_device_slot` 的容量与可接收物品约束。
 */

import type { ResolvedBuilding } from '@/domain/layout/geometry';
import type { ItemDef } from '@/domain/model/catalog';
import type { SlotItemFrame } from '@/domain/model/game';
import {
  type RecipeIndex,
  recipesForBuilding,
} from '@/domain/production/recipes';

/** 设备缓存槽的堆叠容量模型。 */
export type DepositCapacityMode = 'per_item' | 'slotted' | 'backend_capped';

/** 单台设备输入/共享缓存的手动塞料能力描述。 */
export interface DeviceDepositSpec {
  /** 是否允许从地区共享总仓手动塞入固态物品。 */
  supported: boolean;
  /** 容量判定模式：单品单槽、跨槽堆叠，或由服务端按上限裁剪。 */
  mode: DepositCapacityMode;
  /** 单槽堆叠上限；`null` 表示由服务端按设备上限裁剪。 */
  slotCap: number | null;
  /** 固态物品可用的槽位上限；`null` 表示不支持塞料。 */
  solidSlotLimit: number | null;
  /** 槽位上限是否与液/气态物品共享（如反应池）。 */
  sharedAllMatter: boolean;
  /** 允许塞入的固态物品集合：`'all_solid'` 表示任意固态物品。 */
  acceptedItems: 'all_solid' | ReadonlySet<string>;
}

/** 塞料浮层中的单个候选物品条目。 */
export interface DepositCandidate {
  item: ItemDef;
  warehouseCount: number;
  currentCount: number;
  /** 当前还能向该设备塞入的件数；`null` 表示由服务端裁剪。 */
  room: number | null;
  /** 结合总仓库存与槽位剩余空间后的本次最大可塞入件数。 */
  maxDeposit: number;
}

const UNSUPPORTED_SPEC: DeviceDepositSpec = {
  supported: false,
  mode: 'per_item',
  slotCap: null,
  solidSlotLimit: null,
  sharedAllMatter: false,
  acceptedItems: new Set<string>(),
};

/** 推导设备当前模式下的手动塞料能力与可接收物品集合。 */
export function getDeviceDepositSpec(
  building: ResolvedBuilding,
  recipeIndex: RecipeIndex,
  items: readonly ItemDef[],
  itemMap: ReadonlyMap<string, ItemDef>,
): DeviceDepositSpec {
  const role = building.def.role;
  if (role === 'rebuilding_supply') {
    const accepted = new Set<string>();
    for (const recipe of recipesForBuilding(
      recipeIndex,
      building.def.id,
      building.mode,
    )) {
      for (const input of recipe.inputs) {
        if (itemMap.get(input.item)?.matter === 'solid') {
          accepted.add(input.item);
        }
      }
    }
    return {
      supported: accepted.size > 0,
      mode: 'backend_capped',
      slotCap: null,
      solidSlotLimit: Math.max(3, accepted.size),
      sharedAllMatter: false,
      acceptedItems: accepted,
    };
  }

  if (typeof role !== 'object') {
    return UNSUPPORTED_SPEC;
  }

  if ('machine' in role) {
    const layout = role.machine.slot_layouts.find(
      (entry) => entry.mode === building.mode,
    );
    const solidLimit = layout?.input.solid ?? 0;
    if (solidLimit <= 0) {
      return UNSUPPORTED_SPEC;
    }
    const accepted = new Set<string>();
    for (const recipe of recipesForBuilding(
      recipeIndex,
      building.def.id,
      building.mode,
    )) {
      for (const input of recipe.inputs) {
        if (itemMap.get(input.item)?.matter === 'solid') {
          accepted.add(input.item);
        }
      }
    }
    return {
      supported: accepted.size > 0,
      mode: 'per_item',
      slotCap: role.machine.slot_cap,
      solidSlotLimit: solidLimit,
      sharedAllMatter: false,
      acceptedItems: accepted,
    };
  }

  if ('reactor' in role) {
    return {
      supported: role.reactor.shared_slots > 0,
      mode: 'per_item',
      slotCap: role.reactor.slot_cap,
      solidSlotLimit: role.reactor.shared_slots,
      sharedAllMatter: true,
      acceptedItems: 'all_solid',
    };
  }

  if ('thermal_generator' in role) {
    const fuels = new Set<string>();
    for (const item of items) {
      if (item.matter === 'solid' && item.fuel !== null) {
        fuels.add(item.id);
      }
    }
    return {
      supported: fuels.size > 0,
      mode: 'per_item',
      slotCap: role.thermal_generator.slot_cap,
      solidSlotLimit: 1,
      sharedAllMatter: false,
      acceptedItems: fuels,
    };
  }

  if (
    'warehouse' in role &&
    typeof role.warehouse === 'object' &&
    'stash' in role.warehouse
  ) {
    return {
      supported: role.warehouse.stash.slot_count > 0,
      mode: 'slotted',
      slotCap: role.warehouse.stash.slot_cap,
      solidSlotLimit: role.warehouse.stash.slot_count,
      sharedAllMatter: false,
      acceptedItems: 'all_solid',
    };
  }

  return UNSUPPORTED_SPEC;
}

/** 判断指定物品是否被该设备接受为手动塞料目标。 */
export function isAcceptedDepositItem(
  spec: DeviceDepositSpec,
  itemId: string,
  itemMap: ReadonlyMap<string, ItemDef>,
): boolean {
  if (!spec.supported) return false;
  if (itemMap.get(itemId)?.matter !== 'solid') return false;
  if (spec.acceptedItems === 'all_solid') return true;
  return spec.acceptedItems.has(itemId);
}

/**
 * 计算当前还能向该设备塞入多少件指定固态物品。
 *
 * - 返回 `0` 表示不被接收或槽位/堆叠已满；
 * - 返回正整数表示精确可塞入剩余件数；
 * - 返回 `null` 表示容量上限由服务端裁剪（重建供应端口）。
 */
export function computeDepositRoom(
  spec: DeviceDepositSpec,
  currentInputs: readonly SlotItemFrame[],
  itemId: string,
  itemMap: ReadonlyMap<string, ItemDef>,
): number | null {
  if (!isAcceptedDepositItem(spec, itemId, itemMap)) {
    return 0;
  }

  if (spec.mode === 'backend_capped') {
    return null;
  }

  const slotCap = Math.max(1, spec.slotCap ?? 0);
  const slotLimit = spec.solidSlotLimit ?? 0;
  if (slotLimit <= 0) return 0;

  const existing = currentInputs.find((slot) => slot.item === itemId);

  if (spec.mode === 'slotted') {
    const usedSlots = currentInputs.reduce(
      (sum, slot) => sum + Math.ceil(slot.count / slotCap),
      0,
    );
    if (existing) {
      const oldSlots = Math.ceil(existing.count / slotCap);
      const otherSlots = Math.max(0, usedSlots - oldSlots);
      const maxSlotsForItem = Math.max(0, slotLimit - otherSlots);
      return Math.max(0, maxSlotsForItem * slotCap - existing.count);
    }
    const freeSlots = Math.max(0, slotLimit - usedSlots);
    return freeSlots * slotCap;
  }

  // per_item：每种物品至多占 1 格，堆叠上限为 slotCap
  if (existing) {
    return Math.max(0, slotCap - existing.count);
  }
  const usedSlots = spec.sharedAllMatter
    ? currentInputs.length
    : currentInputs.filter(
        (slot) => itemMap.get(slot.item)?.matter === 'solid',
      ).length;
  return usedSlots < slotLimit ? slotCap : 0;
}

/** 计算当前空槽列表中允许点击触发塞料浮层的空槽数量。 */
export function countInteractableEmptySlots(
  spec: DeviceDepositSpec,
  currentInputs: readonly SlotItemFrame[],
  displayedEmptySlots: number,
  itemMap: ReadonlyMap<string, ItemDef>,
): number {
  if (!spec.supported || displayedEmptySlots <= 0) return 0;
  const slotLimit = spec.solidSlotLimit ?? 0;
  if (slotLimit <= 0) return 0;

  if (spec.mode === 'slotted') {
    const slotCap = Math.max(1, spec.slotCap ?? 1);
    const usedSlots = currentInputs.reduce(
      (sum, slot) => sum + Math.ceil(slot.count / slotCap),
      0,
    );
    const freeSlots = Math.max(0, slotLimit - usedSlots);
    return Math.min(displayedEmptySlots, freeSlots);
  }

  const usedSlots = spec.sharedAllMatter
    ? currentInputs.length
    : currentInputs.filter(
        (slot) => itemMap.get(slot.item)?.matter === 'solid',
      ).length;
  const freeSlots = Math.max(0, slotLimit - usedSlots);
  return Math.min(displayedEmptySlots, freeSlots);
}

/** 整理空槽塞料浮层的候选物品：仅保留总仓有库存且可塞入的固态物品。 */
export function buildDepositCandidates(
  spec: DeviceDepositSpec,
  currentInputs: readonly SlotItemFrame[],
  warehouse: Readonly<Record<string, number>>,
  items: readonly ItemDef[],
  itemMap: ReadonlyMap<string, ItemDef>,
): DepositCandidate[] {
  if (!spec.supported) return [];
  const existingMap = new Map(
    currentInputs.map((slot) => [slot.item, slot.count] as const),
  );
  const candidates: DepositCandidate[] = [];
  for (const item of items) {
    if (item.matter !== 'solid') continue;
    if (spec.acceptedItems !== 'all_solid' && !spec.acceptedItems.has(item.id)) {
      continue;
    }
    const warehouseCount = warehouse[item.id] ?? 0;
    if (warehouseCount <= 0) continue;
    const room = computeDepositRoom(spec, currentInputs, item.id, itemMap);
    if (room !== null && room <= 0) continue;
    const maxDeposit =
      room === null ? warehouseCount : Math.min(warehouseCount, room);
    if (maxDeposit <= 0) continue;
    candidates.push({
      item,
      warehouseCount,
      currentCount: existingMap.get(item.id) ?? 0,
      room,
      maxDeposit,
    });
  }
  return candidates;
}

/** 获取指定设备在总仓无货时用于提示的固定可接收原料列表（任意固态设备返回空）。 */
export function listFixedAcceptedItems(
  spec: DeviceDepositSpec,
  items: readonly ItemDef[],
): ItemDef[] {
  if (!spec.supported || spec.acceptedItems === 'all_solid') return [];
  const accepted = spec.acceptedItems;
  return items.filter((item) => accepted.has(item.id));
}
