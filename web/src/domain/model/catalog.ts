/**
 * 严格镜像 `aic-data` 静态游戏目录的类型定义（建筑、物品、地区、配方与规则）。
 */

export type Direction = 'north' | 'east' | 'south' | 'west';

export type BuildingMode = 'normal' | 'solid' | 'liquid' | 'gas';

export type BuildingCategory =
  | 'logistics'
  | 'resource_extraction'
  | 'warehouse'
  | 'basic_production'
  | 'advanced_manufacturing'
  | 'power'
  | 'functional'
  | 'combat_support';

export type PortKind = 'belt' | 'pipe';

export type PortFlow = 'input' | 'activation_input' | 'output';

export type FormationPolarity = 'light' | 'dark';

export interface PortDef {
  x: number;
  y: number;
  dir: Direction;
  kind: PortKind;
  flow: PortFlow;
  mode: BuildingMode | null;
  slot: string | null;
}

export interface LocalRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export type RangeMatch = 'intersects' | 'contains' | 'belt_cells';

export type RangeEffect =
  | 'power_grid'
  | 'gas_field'
  | { formation_zone: { slot: number } };

export interface BuildingRange {
  rect: LocalRect;
  match_rule: RangeMatch;
  effect: RangeEffect;
}

export type PowerProfile =
  | 'passive'
  | 'switchable_passive'
  | 'generator'
  | { consumer: { demand_w: number } }
  | { base_supply: { output_w: number } };

export type PlacementScope = 'base' | 'field' | 'both';

/** 设备竖直方向占据的碰撞高度范围（闭区间）。 */
export interface HeightRange {
  min: number;
  max: number;
}

export type LogisticsKind =
  | 'path'
  | 'splitter'
  | 'converger'
  | 'connector'
  | 'admission';

export interface AdmissionSpec {
  min_rate_per_min: number;
  max_rate_per_min: number;
  rate_step_per_min: number;
  supports_limit: boolean;
}

export type ConduitFlow = 'inlet' | 'outlet';

export type WarehouseRole =
  | 'core'
  | 'unloader'
  | 'loader'
  | 'bus_source'
  | 'bus_segment'
  | { stash: { slot_count: number; slot_cap: number; upload_interval_secs: number } }
  | { tank: { capacity: number } };

export type BuildingRole =
  | 'infrastructure'
  | 'extractor'
  | 'virtual_formation'
  | 'rebuilding_supply'
  | { logistics: { channel: PortKind; kind: LogisticsKind; admission?: AdmissionSpec } }
  | {
      machine: {
        slot_cap: number;
        slot_layouts: {
          mode: BuildingMode;
          input: { solid: number; fluid: number };
          output: { solid: number; fluid: number };
        }[];
      };
    }
  | {
      reactor: {
        slot_cap: number;
        shared_slots: number;
        auto_clear_blocked_channels: number | null;
      };
    }
  | { thermal_generator: { slot_cap: number } }
  | 'environment_emitter'
  | 'formation_emitter'
  | { warehouse: WarehouseRole }
  | { conduit: { flow: ConduitFlow; capacity: number } };

export interface BuildingDef {
  id: string;
  name: string;
  category: BuildingCategory;
  introduced_in: string;
  modes: BuildingMode[];
  width: number;
  height: number;
  power: PowerProfile;
  height_range: HeightRange;
  placement: PlacementScope;
  role: BuildingRole;
  ports: PortDef[];
  ranges: BuildingRange[];
}

export type ItemMatter = 'solid' | 'liquid' | 'gas';

export type ItemCategory =
  | 'natural_resource'
  | 'industrial_product'
  | 'usable_item'
  | 'functional_item';

export interface FuelSpec {
  power_w: number;
  burn_secs: number;
}

export interface ItemDef {
  id: string;
  name: string;
  matter: ItemMatter;
  category: ItemCategory;
  fuel: FuelSpec | null;
}

export type BaseKind = 'main_base' | 'sub_base';

export type WarehouseBusSpec =
  | { FixedPerimeter: { edges: Direction[] } }
  | 'BuildableComponents';

export interface BaseAreaDef {
  region: string;
  zone: string;
  zone_name: string;
  name: string;
  kind: BaseKind;
  introduced_in: string;
  width: number;
  height: number;
  outer_ring: number;
  warehouse_bus: WarehouseBusSpec;
  building_limits: [string, number][];
}

export interface RateAmount {
  item: string;
  per_min: number;
}

export interface RegionDef {
  id: string;
  name: string;
  warehouse_cap_per_item: number;
  supports_pipes: boolean;
  supports_gas_environment: boolean;
  supports_formations: boolean;
  resource_limits: RateAmount[];
  building_limits: [string, number][];
  bases: BaseAreaDef[];
}

/** 单次制作周期内的物品数量（可为小数，用于概率转化类配方的期望值）。 */
export interface ItemAmount {
  item: string;
  amount: number;
}

/** 环境类别（气体散布机消耗气体物品后散布出的环境作用）。 */
export type EnvironmentKind = 'inert_gas' | 'acid_gas' | 'water_vapor' | 'xiragen';

/** 阵列的合成类型（明阵 / 晦阵 / 衡阵）。 */
export type FormationKind = 'light' | 'dark' | 'equilibrium';

/** 配方的功能大类与语义载荷。 */
export type RecipeKind =
  | 'extraction'
  | 'crafting'
  | { formation: { kind: FormationKind } }
  | { power_generation: { power_w: number } }
  | { environment_maintenance: { environment: EnvironmentKind } }
  | 'formation_maintenance'
  | 'delivery'
  | 'disposal';

/** 配方对周边环境的依赖描述。 */
export interface EnvironmentRequirement {
  kind: EnvironmentKind;
  units: number;
}

/** 阵列配方对阵列类型与阵列单位的依赖描述。 */
export interface FormationRequirement {
  kind: FormationKind;
  units: number;
}

/** 配方静态定义（严格镜像 `aic-data::recipes::RecipeDef` 的序列化结果）。 */
export interface RecipeOutput {
  item: string;
  amount: number;
  primary: boolean;
}

/** 配方的一次可能产出结果；多个结果按 weight 互斥抽取。 */
export interface RecipeOutcome {
  weight: number;
  outputs: RecipeOutput[];
}

export interface RecipeDef {
  id: string;
  name: string;
  kind: RecipeKind;
  introduced_in: string;
  buildings: string[];
  building_mode: BuildingMode | null;
  duration_secs: number;
  inputs: ItemAmount[];
  outputs: RecipeOutcome[];
  activation_inputs: RateAmount[];
  environment: EnvironmentRequirement | null;
  formation: FormationRequirement | null;
}

/** 多配方物品的显式默认优先级规则（镜像 `aic-data::recipes::PriorityRule`）。 */
export interface PriorityRule {
  item: string;
  recipes: string[];
}
