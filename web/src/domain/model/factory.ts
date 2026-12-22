/**
 * 工厂布局、静态校验与原生蓝图文档类型定义（镜像 `aic-sim` 与 `aic-blueprint`）。
 */

import type { Direction, BuildingMode, FormationPolarity } from './catalog';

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
