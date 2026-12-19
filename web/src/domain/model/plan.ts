/**
 * 后端静态产线规划接口（`POST /api/plan`）对应的 TypeScript 领域类型定义。
 */

import type { FormationKind, RecipeKind } from '@/domain/model/catalog';

export type PlanItemMatter = 'solid' | 'liquid' | 'gas';

/** 一条配方的理论用量与可建造数量：实体设备按台数，阵列按直穿格数与整带数。 */
export type RecipeWorkload =
  | {
      kind: 'equipment';
      exact_machines: number;
      actual_machines: number;
    }
  | {
      kind: 'array';
      exact_cells: number;
      full_belts: number;
    };

export interface PlanTarget {
  item: string;
  rate_per_min: number;
}

export type ProcessId = { atomic: string } | { composite: string };

export interface PlanRequest {
  region: string;
  targets: PlanTarget[];
  recipe_overrides?: Record<string, ProcessId[]>;
  disabled_recipes?: ProcessId[];
  external_inputs?: string[];
  enforce_building_limits?: boolean;
}

export type GraphNodeKind =
  | 'extraction'
  | 'crafting'
  | 'environment_maintenance'
  | 'formation_maintenance'
  | 'external_supply'
  | 'controlled_shortfall'
  | 'unmet_demand';

export interface GraphNode {
  id: number;
  key: string;
  label: string;
  kind: GraphNodeKind;
  recipe: string | null;
  building: string | null;
  workload: RecipeWorkload | null;
  topo_layer: number;
}

export type GraphEdgeKind =
  | 'craft_input'
  | 'byproduct_recycle'
  | 'activation_input'
  | 'environment_maintenance'
  | 'formation_maintenance';

export interface GraphEdge {
  from: number;
  to: number;
  item: string;
  item_name: string;
  rate_per_min: number;
  kind: GraphEdgeKind;
}

export interface DependencyGraph {
  nodes: GraphNode[];
  edges: GraphEdge[];
  topo_layers: number[][];
}

export type TreeNodeKind =
  | 'item'
  | 'recipe_branch'
  | 'activation_input'
  | 'environment_emitter'
  | 'formation_emitter'
  | 'byproduct_credit'
  | 'external_or_unmet';

export type TreeFoldTag = 'none' | 'shared_ref' | 'cycle_ref' | 'capped' | 'unmet';

export interface TreeRecipePart {
  recipe: string;
  recipe_name: string;
  building: string;
  building_name: string;
  workload: RecipeWorkload;
}

export interface TreeNode {
  kind: TreeNodeKind;
  item: string | null;
  label: string;
  rate_per_min: number | null;
  matter: PlanItemMatter | null;
  recipe: string | null;
  recipe_name: string | null;
  building: string | null;
  building_name: string | null;
  workload: RecipeWorkload | null;
  combined_recipes?: TreeRecipePart[];
  tag: TreeFoldTag;
  note: string | null;
  children: TreeNode[];
}

export interface RecipeSummary {
  recipe: string;
  recipe_name: string;
  kind: RecipeKind;
  building: string;
  building_name: string;
  workload: RecipeWorkload;
  inputs: [string, number][];
  outputs: [string, number][];
  /** 配方主产物；仅用于区分主产与副产展示。 */
  primary_output: string | null;
  activation_inputs: [string, number][];
}

export interface BuildingBomEntry {
  building: string;
  building_name: string;
  exact_count: number;
  actual_count: number;
  power_per_unit: number;
  total_power_usage: number;
  region_limit: number | null;
  at_or_over_limit: boolean;
}

export interface FormationItemLane {
  input_item: string;
  input_name: string;
  output_item: string;
  output_name: string;
  net_output_per_min: number;
  gross_belt_rate_per_min: number;
  exact_cells: number;
  continuous_belts: number;
  discrete_belts: number;
}

export interface FormationLaneSummary {
  building: string;
  building_name: string;
  formation_kind: FormationKind;
  formation_units_per_zone: number;
  items: FormationItemLane[];
  net_output_per_min: number;
  gross_belt_rate_per_min: number;
  exact_cells: number;
  continuous_belts: number;
  discrete_belts: number;
  min_zones: number;
  formation_units: number;
}

export interface ResourceUsage {
  item: string;
  item_name: string;
  matter: PlanItemMatter;
  rate_per_min: number;
  region_limit: number | null;
  utilization_pct: number | null;
  exceeded: boolean;
}

export interface ByproductSurplus {
  item: string;
  item_name: string;
  matter: PlanItemMatter;
  rate_per_min: number;
}

export interface PowerSummary {
  total_power_usage: number;
  protocol_core_base_output: number;
  net_power_required: number;
}

export interface PlanWarning {
  level: 'info' | 'warn';
  message: string;
}

export interface PlanResult {
  region: string;
  region_name: string;
  targets: PlanTarget[];
  tree_roots: TreeNode[];
  graph: DependencyGraph;
  recipes: RecipeSummary[];
  bom: BuildingBomEntry[];
  formation_lanes: FormationLaneSummary[];
  resources: ResourceUsage[];
  byproducts: ByproductSurplus[];
  power: PowerSummary;
  warnings: PlanWarning[];
}
