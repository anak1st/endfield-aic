/**
 * 游戏主舞台视口切片：画布图层开关、相机命令与局内仓库弹窗开关。
 */

import type { StateCreator } from 'zustand';
import {
  DEFAULT_LAYERS,
  normalizeLayers,
  toggleLayerVisibility,
} from '@/domain/layout/layers';
import type {
  GameState,
  GameStoreInternals,
  GameViewportSlice,
} from './types';

export function createViewportSlice(
  internals: GameStoreInternals,
): StateCreator<GameState, [], [], GameViewportSlice> {
  return (set) => ({
    layers: { ...DEFAULT_LAYERS },
    cameraCommand: null,
    warehouseOpen: false,
    warehouseError: null,
    warehouseBusy: false,

    setWarehouseOpen: (open) =>
      set((s) => ({
        warehouseOpen: open,
        warehouseError: open ? null : s.warehouseError,
      })),

    toggleWarehouse: () =>
      set((s) => {
        const open = !s.warehouseOpen;
        return {
          warehouseOpen: open,
          warehouseError: open ? null : s.warehouseError,
        };
      }),

    toggleLayer: (key) =>
      set((s) => ({ layers: toggleLayerVisibility(s.layers, key) })),

    setLayers: (layers) => set({ layers: normalizeLayers(layers) }),

    requestFit: () =>
      set({
        cameraCommand: { id: internals.nextCameraSeq(), kind: 'fit' },
      }),
  });
}
