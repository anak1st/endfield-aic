/**
 * 工作台视图状态：图鉴筛选与蓝图画布视图控制（图层、选中、视角与相机指令）。
 *
 * 覆盖层开关在 `overlayStore`，地区与蓝图数据在 `blueprintStore`。
 */

import { create } from 'zustand';
import { DEFAULT_LAYERS } from '@/domain/layers';
import type {
  BuildingCategory,
  CameraCommand,
  ItemCategory,
  LayerVisibility,
  SelectionRef,
} from '@/domain/types';

export type { CameraCommand, LayerVisibility };

/** 图鉴子页标识。 */
export type GalleryTab = 'buildings' | 'items';

interface WorkspaceState {
  /** 素材图鉴当前子页（页内状态，不进入路由）。 */
  galleryTab: GalleryTab;
  /** 素材图鉴筛选与选中状态。 */
  galleryBuildingCat: 'all' | BuildingCategory;
  galleryItemCat: 'all' | ItemCategory;
  galleryQuery: string;
  gallerySelectedBuildingId: string | null;
  gallerySelectedItemId: string | null;

  layers: LayerVisibility;
  selection: SelectionRef | null;
  traceEnabled: boolean;
  /** 视图旋转角（度，90° 整数倍）；只影响画布视角。 */
  viewRotation: number;
  cameraCommand: CameraCommand | null;

  setGalleryTab: (tab: GalleryTab) => void;
  setGalleryBuildingCat: (cat: 'all' | BuildingCategory) => void;
  setGalleryItemCat: (cat: 'all' | ItemCategory) => void;
  setGalleryQuery: (query: string) => void;
  setGallerySelectedBuildingId: (id: string | null) => void;
  setGallerySelectedItemId: (id: string | null) => void;
  toggleLayer: (key: keyof LayerVisibility) => void;
  setLayers: (layers: LayerVisibility) => void;
  setSelection: (ref: SelectionRef | null) => void;
  /** 按 90° 步进旋转视图角度（正数为顺时针）。 */
  rotateView: (delta: number) => void;
  toggleTrace: () => void;
  requestFit: () => void;
  focusCell: (x: number, y: number) => void;
  /** 切换地区或基地后清空选中并重新适配视野。 */
  resetForBaseChange: () => void;
}

let cmdSeq = 1;

export const useWorkspaceStore = create<WorkspaceState>((set) => ({
  galleryTab: 'buildings',
  galleryBuildingCat: 'all',
  galleryItemCat: 'all',
  galleryQuery: '',
  gallerySelectedBuildingId: null,
  gallerySelectedItemId: null,

  layers: { ...DEFAULT_LAYERS },
  selection: null,
  traceEnabled: true,
  viewRotation: 0,
  cameraCommand: null,

  setGalleryTab: (galleryTab) =>
    set({
      galleryTab,
      gallerySelectedBuildingId: null,
      gallerySelectedItemId: null,
    }),
  setGalleryBuildingCat: (galleryBuildingCat) => set({ galleryBuildingCat }),
  setGalleryItemCat: (galleryItemCat) => set({ galleryItemCat }),
  setGalleryQuery: (galleryQuery) => set({ galleryQuery }),
  setGallerySelectedBuildingId: (gallerySelectedBuildingId) =>
    set({ gallerySelectedBuildingId }),
  setGallerySelectedItemId: (gallerySelectedItemId) =>
    set({ gallerySelectedItemId }),

  toggleLayer: (key) => {
    set((state) => {
      const next = { ...state.layers, [key]: !state.layers[key] };
      if (key === 'pipeFocus' && next.pipeFocus) {
        next.pipe = true;
      }
      return { layers: next };
    });
  },

  setLayers: (layers) => set({ layers }),

  setSelection: (ref) => set({ selection: ref }),

  rotateView: (delta) =>
    set((s) => ({
      viewRotation: (((s.viewRotation + delta * 90) % 360) + 360) % 360,
    })),

  toggleTrace: () => set((s) => ({ traceEnabled: !s.traceEnabled })),

  requestFit: () => set({ cameraCommand: { id: cmdSeq++, kind: 'fit' } }),

  focusCell: (x, y) =>
    set({ cameraCommand: { id: cmdSeq++, kind: 'focus_cell', x, y } }),

  resetForBaseChange: () =>
    set({
      selection: null,
      cameraCommand: { id: cmdSeq++, kind: 'fit' },
    }),
}));
