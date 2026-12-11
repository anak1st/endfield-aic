/**
 * 严格镜像 `aic-data` 与 `aic-sim` 原生序列化的领域类型定义。
 * 本文件不依赖任何前端渲染库或 UI 框架，供 2D 俯视、未来 3D 与仿真共用。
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

export type ProjectionKind = 'light' | 'dark';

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
  | { luminance_projection: { slot: number } };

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

export type PlacementLayer =
  | 'overhead_pipe'
  | { ground: { allows_pipe_overhead: boolean } };

export type LogisticsKind =
  | 'path'
  | 'splitter'
  | 'converger'
  | 'connector'
  | 'admission';

export type ConduitFlow = 'inlet' | 'outlet';

export type WarehouseRole =
  | 'core'
  | 'unloader'
  | 'loader'
  | 'rebuilding_supply'
  | { stash: { slot_count: number; slot_cap: number; upload_interval_secs: number } }
  | { tank: { capacity: number } };

export type BuildingRole =
  | 'infrastructure'
  | 'extractor'
  | 'virtual_formation'
  | { logistics: { channel: PortKind; kind: LogisticsKind } }
  | { machine: { slot_cap: number; max_input_slots: number; max_output_slots: number } }
  | { reactor: { slot_cap: number; max_channels: number; auto_clear_blocked_channels: number | null } }
  | { thermal_generator: { slot_cap: number } }
  | { environment_emitter: { planning_capacity: number; default_maintenance_recipe: string } }
  | { warehouse: WarehouseRole }
  | { conduit: { flow: ConduitFlow } };

export interface BuildingDef {
  id: string;
  name: string;
  category: BuildingCategory;
  introduced_in: string;
  modes: BuildingMode[];
  width: number;
  height: number;
  power: PowerProfile;
  layer: PlacementLayer;
  role: BuildingRole;
  ports: PortDef[];
  ranges: BuildingRange[];
}

export type ItemForm =
  | 'liquid'
  | 'gas'
  | { solid: { stack: number } };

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
  form: ItemForm;
  category: ItemCategory;
  fuel: FuelSpec | null;
}

export type BaseKind = 'main_base' | 'sub_base';

export type WarehouseBusSpec =
  | { FixedPerimeter: { edges: Direction[] } }
  | { BuildableComponents: { max_sources: number | null; max_segments: number | null } };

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
  max_pipe_logistics: number | null;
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
  resource_limits: RateAmount[];
  building_limits: [string, number][];
  bases: BaseAreaDef[];
}

export interface CatalogResponse {
  items: ItemDef[];
  buildings: BuildingDef[];
  regions: RegionDef[];
}

export interface BuildingPlacement {
  kind: string;
  pos: [number, number];
  rot?: number;
  mode?: BuildingMode;
  item?: string;
  rate?: number;
  limit?: number;
  disabled?: boolean;
  storage_mode?: boolean;
  initial_items?: Record<string, number>;
  projections?: ProjectionKind[];
  auto_clear?: boolean;
  outputs?: Record<string, string>;
  source?: string;
  sink?: boolean;
}

export interface PathSegment {
  in: Direction;
  out: Direction;
  pts: [number, number][];
}

export interface BaseFactory {
  buildings: BuildingPlacement[];
  belts?: PathSegment[];
  pipes?: PathSegment[];
  conduits?: [[number, number], [number, number]][];
  initial_warehouse?: Record<string, number>;
}

export interface RegionSave {
  version: number;
  region: string;
  warehouse?: Record<string, number>;
  bases: Record<string, BaseFactory>;
}

export interface ValidationReport {
  region: string;
  zone: string;
  zone_name: string;
  base_name: string;
  width: number;
  height: number;
  ground_occupied_cells: number;
  total_cells: number;
  belt_cells: number;
  pipe_cells: number;
  building_counts: Record<string, number>;
  power_demand: number;
  errors: string[];
  warnings: string[];
}

export interface BlueprintBaseSummary {
  zone: string;
  zone_name: string;
  base_name: string;
  width: number;
  height: number;
  building_count: number;
  belt_segments: number;
  pipe_segments: number;
  valid: boolean;
}

export interface BlueprintRegionSummary {
  region: string;
  name: string;
  supports_pipes: boolean;
  bases: BlueprintBaseSummary[];
  valid: boolean;
  error_count: number;
  warning_count: number;
}

export interface RegionBlueprintResponse {
  name: string;
  ordered_zones: string[];
  save: RegionSave;
  validations: ValidationReport[];
}

/** 选中的画布实体标识（统一用于 2D 俯视、未来 3D 及检视面板）。 */
export type SelectionRef =
  | { type: 'building'; index: number }
  | { type: 'belt'; index: number }
  | { type: 'pipe'; index: number };

/** 画布各图层的显示开关配置。 */
export interface LayerVisibility {
  ground: boolean;
  pipe: boolean;
  ports: boolean;
  power: boolean;
  environment: boolean;
  pipeFocus: boolean;
}

/** 外部触发的视口相机控制指令。 */
export interface CameraCommand {
  id: number;
  kind: 'fit' | 'focus_cell';
  x?: number;
  y?: number;
}

/** 画布指针悬停格的实体命中摘要。 */
export interface HoverInfo {
  x: number;
  y: number;
  buildingIndex: number | null;
  beltIndex: number | null;
  pipeIndex: number | null;
}
