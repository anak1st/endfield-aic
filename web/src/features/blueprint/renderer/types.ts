/**
 * 可替换视口渲染器统一契约。
 *
 * 当前由 `renderer/topdown`（PixiJS 8 2D 俯视图）实现；
 * 后续实现 `renderer/scene3d`（3D 视图）时直接复用同一接口与全部上层 UI。
 */

import type { ResolvedBaseLayout } from '@/domain/geometry';
import type { StaticTopology } from '@/domain/topology';
import type { ItemDef, SelectionRef } from '@/domain/types';
import type {
  CameraCommand,
  HoverInfo,
  LayerVisibility,
} from '@/store/workspaceStore';

export interface BaseViewportProps {
  layout: ResolvedBaseLayout;
  topology: StaticTopology;
  itemMap: Map<string, ItemDef>;
  layers: LayerVisibility;
  selection: SelectionRef | null;
  traceEnabled: boolean;
  cameraCommand: CameraCommand | null;
  onSelect: (ref: SelectionRef | null) => void;
  onHover: (info: HoverInfo | null) => void;
  onZoomChange: (percent: number) => void;
}
