/**
 * 蓝图画布视图状态：图层显隐、选中对象、链路高亮、视角旋转与相机指令。
 */

import { create } from 'zustand';
import { DEFAULT_LAYERS } from '@/domain/layers';
import type {
  CameraCommand,
  LayerVisibility,
  SelectionRef,
} from '@/domain/types';

export type { CameraCommand, LayerVisibility };

interface BlueprintViewState {
  layers: LayerVisibility;
  selection: SelectionRef | null;
  traceEnabled: boolean;
  /** 视图旋转角（度，90° 整数倍）；只影响画布视角。 */
  viewRotation: number;
  cameraCommand: CameraCommand | null;

  toggleLayer: (key: keyof LayerVisibility) => void;
  setLayers: (layers: LayerVisibility) => void;
  setSelection: (ref: SelectionRef | null) => void;
  /** 按 90° 步进旋转视图角度（正数为顺时针）。 */
  rotateView: (delta: number) => void;
  toggleTrace: () => void;
  requestFit: () => void;
  focusCell: (x: number, y: number) => void;
  /** 切换地区或基地后重置选中、旋转、管道图层并重新适配视野。 */
  resetForBaseChange: (supportsPipes: boolean) => void;
}

let cmdSeq = 1;

export const useBlueprintViewStore = create<BlueprintViewState>((set) => ({
  layers: { ...DEFAULT_LAYERS },
  selection: null,
  traceEnabled: true,
  viewRotation: 0,
  cameraCommand: null,

  toggleLayer: (key) => {
    set((state) => {
      const next = { ...state.layers, [key]: !state.layers[key] };
      if (key === 'pipeFocus' && next.pipeFocus) {
        next.pipe = true;
      } else if (key === 'pipe' && !next.pipe) {
        next.pipeFocus = false;
      }
      return { layers: next };
    });
  },

  setLayers: (layers) =>
    set({
      layers: layers.pipe ? layers : { ...layers, pipeFocus: false },
    }),

  setSelection: (selection) => set({ selection }),

  rotateView: (delta) =>
    set((s) => ({
      viewRotation: (((s.viewRotation + delta * 90) % 360) + 360) % 360,
    })),

  toggleTrace: () => set((s) => ({ traceEnabled: !s.traceEnabled })),

  requestFit: () => set({ cameraCommand: { id: cmdSeq++, kind: 'fit' } }),

  focusCell: (x, y) =>
    set({ cameraCommand: { id: cmdSeq++, kind: 'focus_cell', x, y } }),

  resetForBaseChange: (supportsPipes) =>
    set({
      selection: null,
      viewRotation: 0,
      layers: { ...DEFAULT_LAYERS, pipe: supportsPipes, pipeFocus: false },
      cameraCommand: { id: cmdSeq++, kind: 'fit' },
    }),
}));
