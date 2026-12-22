/**
 * 画布视口交互、选中实体与图层可见性类型定义。
 */

/** 选中的画布实体标识（统一用于 2D 俯视、未来 3D 及检视面板）。 */
export type SelectionRef =
  | { type: 'building'; index: number }
  | { type: 'belt'; index: number; cell?: [number, number] }
  | { type: 'pipe'; index: number; cell?: [number, number] }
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
