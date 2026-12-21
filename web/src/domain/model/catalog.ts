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
  formations?: FormationPolarity[];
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
  /** 运行态快照（存档续跑用，静态检视阶段按不透明对象保留）。 */
  runtime?: Record<string, unknown> | null;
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
  /** 结构化问题列表，带级别、类别与网格坐标。 */
  issues: ValidationIssue[];
}

/** 校验问题的严重级别。 */
export type IssueSeverity = 'error' | 'warning';

/** 校验问题类别。 */
export type IssueCode =
  | 'boundary'
  | 'overlap'
  | 'power'
  | 'port'
  | 'path'
  | 'limit'
  | 'config';

/** 一条结构化校验问题。 */
export interface ValidationIssue {
  severity: IssueSeverity;
  code: IssueCode;
  /** 涉及网格坐标，可为空。 */
  cells: [number, number][];
  message: string;
}

/** 蓝图图标引用：直接复用任意设备或物品的官方图标。 */
export type BlueprintIcon = { building: string } | { item: string };

/** 蓝图展示元数据。 */
export interface BlueprintInfo {
  name?: string;
  icon?: BlueprintIcon;
  description?: string;
  author?: string;
  tags?: string[];
}

export type BlueprintSource = 'builtin' | 'user';

/** 蓝图声明的建议适用地区与基地（纯参考，不限制跨区放置）。 */
export interface BlueprintScope {
  region: string;
  zone: string;
}

/** 蓝图建议的基地协议核心位置与出货口配置。 */
export interface CoreRequirement {
  kind: string;
  pos: [number, number];
  rot?: number;
  outputs?: Record<string, string>;
}

/** 箱子类建筑的启动预装建议。 */
export interface StashRequirement {
  building: string;
  items: Record<string, number>;
}

/** 对外接口（外部水源/气源/排污）接入建议。 */
export interface BoundaryRequirement {
  building: string;
  flow: 'input' | 'output';
  item?: string;
  per_min?: number;
}

/** 蓝图的启动要求与摆放建议（不改变世界状态）。 */
export interface BlueprintRequirements {
  intended?: BlueprintScope;
  core?: CoreRequirement;
  summary?: string;
  initial_stock?: Record<string, number>;
  stash?: StashRequirement[];
  boundary?: BoundaryRequirement[];
  notes?: string[];
}

/** 蓝图摆放本体中的单个建筑。 */
export interface BlueprintBuilding extends BuildingPlacement {
  id: string;
}

/** 蓝图摆放本体。 */
export interface BlueprintPlacement {
  buildings: BlueprintBuilding[];
  belts?: PathSegment[];
  pipes?: PathSegment[];
  conduits?: [string, string][];
}

/** 完整原生蓝图文档。 */
export interface BlueprintDocument {
  placement: BlueprintPlacement;
  info?: BlueprintInfo;
  requirements?: BlueprintRequirements;
}

/** 蓝图最小包围盒。 */
export interface BlueprintBounds {
  min_x: number;
  min_y: number;
  width: number;
  height: number;
}

/** 单张蓝图的平铺列表摘要（支持单文件损坏隔离）。 */
export interface BlueprintSummary {
  source: BlueprintSource;
  id: string;
  width: number;
  height: number;
  building_count: number;
  belt_segments: number;
  pipe_segments: number;
  valid: boolean;
  info?: BlueprintInfo;
  intended?: BlueprintScope;
  has_core_suggestion: boolean;
  error?: string;
}

/** 单张蓝图完整详情响应。 */
export interface BlueprintDetailResponse {
  source: BlueprintSource;
  id: string;
  bounds: BlueprintBounds;
  blueprint: BlueprintDocument;
  preview_factory: BaseFactory;
  validation?: ValidationReport;
}

export interface BundledScopeStatus {
  id: string;
  name: string;
  description: string;
  available: boolean;
  file_count: number;
}

export interface BundledDataStatus {
  has_bundled_source: boolean;
  scopes: BundledScopeStatus[];
}

export interface RestoreDataResponse {
  restored_scopes: string[];
  files_written: number;
  direct_source?: boolean;
}

/** 应用级本地配置（后端保存在 `<data_dir>/config.json`）。 */
export interface AppConfig {
  render_fps: number;
}

/** 选中的画布实体标识（统一用于 2D 俯视、未来 3D 及检视面板）。 */
export type SelectionRef =
  | { type: 'building'; index: number }
  | { type: 'belt'; index: number }
  | { type: 'pipe'; index: number }
  | { type: 'formation'; index: number };

/** 画布各图层的显示开关配置。 */
export interface LayerVisibility {
  ground: boolean;
  pipe: boolean;
  ports: boolean;
  power: boolean;
  gas: boolean;
  formation: boolean;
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
