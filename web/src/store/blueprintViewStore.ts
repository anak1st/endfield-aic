/**
 * 蓝图画布视图状态：图层显隐、选中对象、链路高亮、视角旋转与相机指令。
 */

import {
  create } from 'zustand';
import {
  DEFAULT_LAYERS,
  defaultLayersFor,
  type LayerCapabilities,
  normalizeLayers,
  toggleLayerVisibility,
  } from '@/domain/layout/layers';
import type { CameraCommand } from '@/domain/model/viewport';
import { LayerVisibility, SelectionRef } from '@/domain/model/viewport';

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
  resetForBaseChange: (capabilities: LayerCapabilities) => void;
}

let cmdSeq = 1;

export const useBlueprintViewStore = create<BlueprintViewState>((set) => ({
  layers: { ...DEFAULT_LAYERS },
  selection: null,
  traceEnabled: true,
  viewRotation: 0,
  cameraCommand: null,

  toggleLayer: (key) =>
    set((state) => ({ layers: toggleLayerVisibility(state.layers, key) })),

  setLayers: (layers) => set({ layers: normalizeLayers(layers) }),

  setSelection: (selection) => set({ selection }),

  rotateView: (delta) =>
    set((s) => ({
      viewRotation: (((s.viewRotation + delta * 90) % 360) + 360) % 360,
    })),

  toggleTrace: () => set((s) => ({ traceEnabled: !s.traceEnabled })),

  requestFit: () => set({ cameraCommand: { id: cmdSeq++, kind: 'fit' } }),

  focusCell: (x, y) =>
    set({ cameraCommand: { id: cmdSeq++, kind: 'focus_cell', x, y } }),

  resetForBaseChange: (capabilities) =>
    set({
      selection: null,
      viewRotation: 0,
      layers: defaultLayersFor(capabilities),
      cameraCommand: { id: cmdSeq++, kind: 'fit' },
    }),
}));
