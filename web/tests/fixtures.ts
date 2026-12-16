/**
 * 前端纯函数测试的共用构造器，只填被测试逻辑真正关心的字段。
 */

import type {
  BaseAreaDef,
  BuildingDef,
  ItemDef,
  RecipeDef,
} from '../src/domain/types';

export function makeBuilding(
  id: string,
  overrides: Partial<BuildingDef> = {},
): BuildingDef {
  return {
    id,
    name: id,
    category: 'basic_production',
    introduced_in: '1.0',
    modes: ['normal'],
    width: 1,
    height: 1,
    power: 'passive',
    layer: { ground: { allows_pipe_overhead: false } },
    placement: 'base',
    role: 'infrastructure',
    ports: [],
    ranges: [],
    ...overrides,
  };
}

export function makeItem(id: string, overrides: Partial<ItemDef> = {}): ItemDef {
  return {
    id,
    name: id,
    category: 'industrial_product',
    form: { solid: { stack: 50 } },
    fuel: null,
    ...overrides,
  };
}

export function makeRecipe(
  id: string,
  overrides: Partial<RecipeDef> = {},
): RecipeDef {
  return {
    id,
    name: id,
    kind: 'crafting',
    introduced_in: '1.0',
    buildings: [],
    building_mode: null,
    duration_secs: 2,
    inputs: [],
    outputs: [],
    primary_output: null,
    output_branches: [],
    activation_inputs: [],
    environment: null,
    ...overrides,
  };
}

export function makeBase(
  width: number,
  height: number,
  overrides: Partial<BaseAreaDef> = {},
): BaseAreaDef {
  return {
    region: 'wuling',
    zone: 'test',
    zone_name: '测试基地',
    name: '测试基地',
    kind: 'main_base',
    introduced_in: '1.0',
    width,
    height,
    outer_ring: 0,
    warehouse_bus: { FixedPerimeter: { edges: [] } },
    building_limits: [],
    ...overrides,
  };
}
