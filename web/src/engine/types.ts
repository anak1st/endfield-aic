/**
 * 可替换视口渲染器统一契约。
 *
 * 当前由 `engine/TopDownViewport`（PixiJS 8 2D 俯视图）实现；
 * 后续扩展 3D 视口时直接复用同一契约与全部上层页面。
 */

import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import type { PlacementCheckResult } from '@/domain/layout/placementCheck';
import type { StaticTopology } from '@/domain/layout/topology';
import type {
  BuildingDef,
  BuildingMode,
  FormationPolarity,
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
