/**
 * 可替换视口渲染器统一契约。
 *
 * 当前由 `engine/TopDownViewport`（PixiJS 8 2D 俯视图）实现；
 * 后续扩展 3D 视口时直接复用同一契约与全部上层页面。
 */

import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import type {
  PathBendMode,
  PathCellCheckResult,
  PlannedPathResult,
} from '@/domain/layout/pathPlanner';
import type { PlacementCheckResult } from '@/domain/layout/placementCheck';
import type { StaticTopology } from '@/domain/layout/topology';
import type {
  BuildingDef,
  BuildingMode,
  Direction,
  FormationPolarity,
  PortKind,
  RegionDef,
} from '@/domain/model/catalog';
import type { BaseFactory } from '@/domain/model/factory';
import type {
  CameraCommand,
  HoverInfo,
  LayerVisibility,
  SelectionRef,
} from '@/domain/model/viewport';

/** 画布建筑建造或移动幽灵预览状态。 */
export interface BuildingGhostSpec {
  def: BuildingDef;
  rot: number;
  region: RegionDef | undefined;
  regionFactories?: Readonly<Record<string, BaseFactory>>;
  /** 正在移动的已有建筑在 `layout.buildings` 中的下标（新建摆放时省略）。 */
  movingIndex?: number;
  /** 移动已有建筑时沿用原运行模式与阵列极性以便正确预览端口和阵列区。 */
  mode?: BuildingMode;
  formations?: FormationPolarity[];
}

/** 建筑幽灵在当前悬停格下的实时预览快照。 */
export interface BuildingGhostPreviewState {
  pos: [number, number];
  check: PlacementCheckResult;
}

/** 传送带或高架管道两步点击铺设态的幽灵配置。 */
export interface PathGhostSpec {
  channel: PortKind;
  /** 第一步单击锚定的起点格；`null` 表示尚未选定起点。 */
  start: [number, number] | null;
  /** 正交折线弯折顺序（由 R 切换）。 */
  bend: PathBendMode;
  /** 单格铺设时的默认出口朝向（由 R 旋转）。 */
  singleCellOut: Direction;
}

/** 路径幽灵在当前悬停格下的实时预览快照。 */
export interface PathGhostPreviewState {
  /** 尚未锚定起点时的单格校验结果。 */
  startCheck?: PathCellCheckResult;
  /** 已锚定起点后的整段路径规划与校验结果。 */
  planned?: PlannedPathResult;
}

export interface BaseViewportProps {
  layout: ResolvedBaseLayout;
  topology: StaticTopology;
  layers: LayerVisibility;
  selection: SelectionRef | null;
  traceEnabled: boolean;
  /** 视图旋转角（度，90° 整数倍）；几何数据本身不旋转。 */
  viewRotation: number;
  /** 是否开启 2Hz 实时仿真动态层（仅游戏主舞台启用，蓝图静态预览关闭）。 */
  liveSim?: boolean;
  /** 是否把 5×5 阵列虚拟设备纳入画布命中（默认开启；蓝图静态检视传 `false`）。 */
  enableFormationSelection?: boolean;
  /** 渲染帧率上限（由外层读取显示偏好后传入，默认 60）。 */
  maxFps?: number;
  cameraCommand: CameraCommand | null;
  /** 当前建筑建造或移动编辑态的幽灵预览配置；非空时左键单击提交落位。 */
  buildingGhost?: BuildingGhostSpec | null;
  /** 在建筑幽灵态下左键单击画布提交落位时回调。 */
  onCommitBuildingGhost?: (
    pos: [number, number],
    check: PlacementCheckResult,
  ) => void;
  /** 幽灵预览坐标或合法性变化时回调，用于更新页面操作提示。 */
  onGhostPreviewChange?: (preview: BuildingGhostPreviewState | null) => void;
  /** 传送带或管道两步铺设态的幽灵配置；非空时左键单击锚定起点或提交路径。 */
  pathGhost?: PathGhostSpec | null;
  /** 在路径铺设态下左键单击画布时回调（未定起点时 `planned` 为 `null`）。 */
  onCommitPathStep?: (
    cell: [number, number],
    planned: PlannedPathResult | null,
    startCheck: PathCellCheckResult,
  ) => void;
  /** 路径幽灵预览变化时回调，用于更新页面顶部提示条。 */
  onPathPreviewChange?: (preview: PathGhostPreviewState | null) => void;
  /** 长按画布上已有建筑进入移动/旋转编辑态时回调。 */
  onLongPressBuilding?: (
    buildingIndex: number,
    cell: [number, number],
  ) => void;
  onSelect: (ref: SelectionRef | null) => void;
  /** 单击命中多个可见对象时回调候选列表与所在格；未提供则回退旧优先级单选。 */
  onSelectCandidates?: (
    candidates: SelectionRef[],
    cell: [number, number],
  ) => void;
  onHover?: (info: HoverInfo | null) => void;
  onZoomChange?: (percent: number) => void;
}
