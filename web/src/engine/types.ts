/**
 * 可替换视口渲染器统一契约。
 *
 * 当前由 `engine/TopDownViewport`（PixiJS 8 2D 俯视图）实现；
 * 后续扩展 3D 视口时直接复用同一契约与全部上层页面。
 */

import type {
  ResolvedBaseLayout } from '@/domain/layout/geometry';
import type { StaticTopology } from '@/domain/layout/topology';
import type { CameraCommand } from '@/domain/model/viewport';
import type {
  HoverInfo,
  LayerVisibility,
  SelectionRef,
} from '@/domain/model/viewport';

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
  onSelect: (ref: SelectionRef | null) => void;
  /** 单击命中多个可见对象时回调候选列表与所在格；未提供则回退旧优先级单选。 */
  onSelectCandidates?: (candidates: SelectionRef[], cell: [number, number]) => void;
  onHover?: (info: HoverInfo | null) => void;
  onZoomChange?: (percent: number) => void;
}
