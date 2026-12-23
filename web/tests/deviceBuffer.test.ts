/**
 * 设备缓存手动塞料规则测试：覆盖生产机固液分池、反应池共享槽、热能池燃料、协议储存箱跨槽堆叠、储罐与重建供应端口。
 */

import { describe, expect, it } from 'vitest';
import type { ResolvedBuilding } from '../src/domain/layout/geometry';
import { buildRecipeIndex } from '../src/domain/production/recipes';
import {
  buildDepositCandidates,
  computeDepositRoom,
  countInteractableEmptySlots,
  getDeviceDepositSpec,
} from '../src/domain/view/deviceBuffer';
import { makeBuilding, makeItem, makeRecipe } from './fixtures';

const ITEMS = [
  makeItem('iron_ore', { name: '蓝铁矿', matter: 'solid' }),
  makeItem('originium_ore', {
    name: '源石矿',
    matter: 'solid',
    fuel: { power_w: 50, burn_secs: 8 },
  }),
  makeItem('crystal', { name: '晶体', matter: 'solid' }),
  makeItem('water', { name: '清水', matter: 'liquid' }),
  makeItem('quota_a', { name: '重建建材', matter: 'solid' }),
];
const ITEM_MAP = new Map(ITEMS.map((item) => [item.id, item]));

const RECIPES = [
  makeRecipe('refine_iron', {
    buildings: ['refining_unit'],
    building_mode: 'normal',
    inputs: [
      { item: 'iron_ore', amount: 1 },
      { item: 'water', amount: 1 },
    ],
  }),
  makeRecipe('deliver_supply', {
    kind: 'delivery',
    buildings: ['rebuilding_supply_port'],
    inputs: [{ item: 'quota_a', amount: 5 }],
  }),
];
const RECIPE_INDEX = buildRecipeIndex(RECIPES);

function makeResolved(
  def: ReturnType<typeof makeBuilding>,
  mode: ResolvedBuilding['mode'] = 'normal',
): ResolvedBuilding {
  return {
    def,
    x: 2,
    y: 2,
    width: def.width,
    height: def.height,
    rot: 0,
    mode,
    disabled: false,
    placement: { kind: def.id, pos: [2, 2], rot: 0 },
    ports: [],
  } as unknown as ResolvedBuilding;
}

describe('设备缓存手动塞料规则', () => {
  it('生产机仅接收当前模式配方固态输入，并把固态槽与流态槽分开计数', () => {
    const machine = makeResolved(
      makeBuilding('refining_unit', {
        role: {
          machine: {
            slot_cap: 50,
            slot_layouts: [
              {
                mode: 'normal',
                input: { solid: 1, fluid: 1 },
                output: { solid: 1, fluid: 0 },
              },
            ],
          },
        },
      }),
    );

    const spec = getDeviceDepositSpec(machine, RECIPE_INDEX, ITEMS, ITEM_MAP);
    expect(spec.supported).toBe(true);
    expect(spec.slotCap).toBe(50);

    // 已有 1 个液态槽占格时，仍有 1 个固态空槽可塞蓝铁矿
    const inputsWithWater = [{ item: 'water', count: 10 }];
    expect(
      computeDepositRoom(spec, inputsWithWater, 'iron_ore', ITEM_MAP),
    ).toBe(50);
    expect(computeDepositRoom(spec, inputsWithWater, 'water', ITEM_MAP)).toBe(0);
    expect(computeDepositRoom(spec, inputsWithWater, 'crystal', ITEM_MAP)).toBe(
      0,
    );
    expect(
      countInteractableEmptySlots(spec, inputsWithWater, 1, ITEM_MAP),
    ).toBe(1);

    // 蓝铁矿入槽后剩余空间缩小，另一个空槽（流态槽）不可点塞固态
    const inputsWithIron = [{ item: 'iron_ore', count: 32 }];
    expect(computeDepositRoom(spec, inputsWithIron, 'iron_ore', ITEM_MAP)).toBe(
      18,
    );
    expect(countInteractableEmptySlots(spec, inputsWithIron, 1, ITEM_MAP)).toBe(
      0,
    );
  });

  it('反应池接收任意固态物品，且所有物态共享同一槽位上限', () => {
    const reactor = makeResolved(
      makeBuilding('reactor', {
        role: {
          reactor: {
            slot_cap: 50,
            shared_slots: 2,
            auto_clear_blocked_channels: 2,
          },
        },
      }),
    );

    const spec = getDeviceDepositSpec(reactor, RECIPE_INDEX, ITEMS, ITEM_MAP);
    const fullShared = [
      { item: 'water', count: 20 },
      { item: 'iron_ore', count: 10 },
    ];
    // 已占满 2 格共享槽：已有物品还能补满，新物品不可再入槽
    expect(computeDepositRoom(spec, fullShared, 'iron_ore', ITEM_MAP)).toBe(40);
    expect(computeDepositRoom(spec, fullShared, 'crystal', ITEM_MAP)).toBe(0);
    expect(countInteractableEmptySlots(spec, fullShared, 0, ITEM_MAP)).toBe(0);
  });

  it('热能池仅接收可燃固态物品，且最多 1 槽', () => {
    const gen = makeResolved(
      makeBuilding('thermal_bank', {
        role: { thermal_generator: { slot_cap: 50 } },
      }),
    );

    const spec = getDeviceDepositSpec(gen, RECIPE_INDEX, ITEMS, ITEM_MAP);
    const candidates = buildDepositCandidates(
      spec,
      [],
      { iron_ore: 100, originium_ore: 20, water: 100 },
      ITEMS,
      ITEM_MAP,
    );
    expect(candidates.map((c) => [c.item.id, c.maxDeposit])).toEqual([
      ['originium_ore', 20],
    ]);
  });

  it('协议储存箱按跨槽堆叠计算剩余容量与可塞空槽数', () => {
    const stash = makeResolved(
      makeBuilding('protocol_stash', {
        role: {
          warehouse: {
            stash: { slot_count: 3, slot_cap: 50, upload_interval_secs: 10 },
          },
        },
      }),
    );

    const spec = getDeviceDepositSpec(stash, RECIPE_INDEX, ITEMS, ITEM_MAP);
    // 蓝铁矿 70 件占 ceil(70/50)=2 格，剩 1 个整空槽
    const inputs = [{ item: 'iron_ore', count: 70 }];
    expect(computeDepositRoom(spec, inputs, 'iron_ore', ITEM_MAP)).toBe(80);
    expect(computeDepositRoom(spec, inputs, 'crystal', ITEM_MAP)).toBe(50);
    expect(countInteractableEmptySlots(spec, inputs, 2, ITEM_MAP)).toBe(1);
  });

  it('储罐与暗管不支持手动塞料；重建供应端口仅接收配额固态物品', () => {
    const tank = makeResolved(
      makeBuilding('fluid_tank', {
        role: { warehouse: { tank: { capacity: 100 } } },
      }),
    );
    expect(
      getDeviceDepositSpec(tank, RECIPE_INDEX, ITEMS, ITEM_MAP).supported,
    ).toBe(false);

    const conduit = makeResolved(
      makeBuilding('conduit_inlet', {
        role: { conduit: { flow: 'inlet', capacity: 10 } },
      }),
    );
    expect(
      getDeviceDepositSpec(conduit, RECIPE_INDEX, ITEMS, ITEM_MAP).supported,
    ).toBe(false);

    const supply = makeResolved(
      makeBuilding('rebuilding_supply_port', {
        role: 'rebuilding_supply',
      }),
    );
    const supplySpec = getDeviceDepositSpec(
      supply,
      RECIPE_INDEX,
      ITEMS,
      ITEM_MAP,
    );
    expect(supplySpec.supported).toBe(true);
    expect(computeDepositRoom(supplySpec, [], 'quota_a', ITEM_MAP)).toBeNull();
    expect(computeDepositRoom(supplySpec, [], 'iron_ore', ITEM_MAP)).toBe(0);
    const candidates = buildDepositCandidates(
      supplySpec,
      [],
      { quota_a: 35, iron_ore: 99 },
      ITEMS,
      ITEM_MAP,
    );
    expect(candidates.map((c) => [c.item.id, c.maxDeposit])).toEqual([
      ['quota_a', 35],
    ]);
  });
});
