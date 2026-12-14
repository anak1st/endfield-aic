/**
 * 可替换视口渲染器统一契约。
 *
 * 当前由 `engine/TopDownViewport`（PixiJS 8 2D 俯视图）实现；
 * 后续扩展 3D 视口时直接复用同一契约与全部上层页面。
 */

import type { ResolvedBaseLayout } from '@/domain/geometry';
import type { StaticTopology } from '@/domain/topology';
import type {
  CameraCommand,
  HoverInfo,
  ItemDef,
  LayerVisibility,
  SelectionRef,
} from '@/domain/types';

export interface BaseViewportProps {
  layout: ResolvedBaseLayout;
  topology: StaticTopology;
  itemMap: Map<string, ItemDef>;
  layers: LayerVisibility;
  selection: SelectionRef | null;
  traceEnabled: boolean;
  /** 视图旋转角（度，90° 整数倍）；几何数据本身不旋转。 */
  viewRotation: number;
  cameraCommand: CameraCommand | null;
  onSelect: (ref: SelectionRef | null) => void;
  onHover?: (info: HoverInfo | null) => void;
  onZoomChange?: (percent: number) => void;
}
