/**
 * 工作台视图状态：一级视图、图鉴筛选、图层、选中与相机指令。
 *
 * 这里只放「用户当前在看什么、选中了什么」，静态目录与地区数据在 `domain/catalogData` 与 `blueprintStore`。
 */

import { create } from 'zustand';
import { DEFAULT_LAYERS } from '@/domain/layers';
import type {
  BuildingCategory,
  CameraCommand,
  HoverInfo,
  ItemCategory,
  LayerVisibility,
  SelectionRef,
} from '@/domain/types';

export type { CameraCommand, HoverInfo, LayerVisibility };

/** 图鉴子页标识。 */
export type GalleryTab = 'buildings' | 'items';

interface WorkspaceState {
  /** 素材图鉴当前子页（页内状态，不进入路由）。 */
  galleryTab: GalleryTab;
  /** 素材图鉴筛选与选中状态（与顶栏、底栏共享）。 */
  galleryBuildingCat: 'all' | BuildingCategory;
  galleryItemCat: 'all' | ItemCategory;
  galleryQuery: string;
  gallerySelectedBuildingId: string | null;
  gallerySelectedItemId: string | null;
  /** 蓝图全屏预览是否打开。 */
  blueprintOpen: boolean;

  layers: LayerVisibility;
  selection: SelectionRef | null;
  traceEnabled: boolean;
  /** 视图旋转角（度，90° 整数倍）；只影响画布视角。 */
  viewRotation: number;
  hover: HoverInfo | null;
  zoomPercent: number;
  cameraCommand: CameraCommand | null;

  setGalleryTab: (tab: GalleryTab) => void;
  setGalleryBuildingCat: (cat: 'all' | BuildingCategory) => void;
  setGalleryItemCat: (cat: 'all' | ItemCategory) => void;
  setGalleryQuery: (query: string) => void;
  setGallerySelectedBuildingId: (id: string | null) => void;
  setGallerySelectedItemId: (id: string | null) => void;
  setBlueprintOpen: (open: boolean) => void;
  toggleLayer: (key: keyof LayerVisibility) => void;
  setLayers: (layers: LayerVisibility) => void;
  setSelection: (ref: SelectionRef | null) => void;
  /** 按 90° 步进旋转视图角度（正数为顺时针）。 */
  rotateView: (delta: number) => void;
  toggleTrace: () => void;
  setHover: (info: HoverInfo | null) => void;
  setZoomPercent: (percent: number) => void;
  requestFit: () => void;
  focusCell: (x: number, y: number) => void;
  /** 切换地区或基地后清空选中、悬停并重新适配视野。 */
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
  blueprintOpen: false,

  layers: { ...DEFAULT_LAYERS },
  selection: null,
  traceEnabled: true,
  viewRotation: 0,
  hover: null,
  zoomPercent: 100,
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
  setBlueprintOpen: (blueprintOpen) => set({ blueprintOpen }),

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

  setHover: (hover) => set({ hover }),

  setZoomPercent: (zoomPercent) => set({ zoomPercent }),


  requestFit: () => set({ cameraCommand: { id: cmdSeq++, kind: 'fit' } }),

  focusCell: (x, y) =>
    set({ cameraCommand: { id: cmdSeq++, kind: 'focus_cell', x, y } }),

  resetForBaseChange: () =>
    set({
      selection: null,
      hover: null,
      cameraCommand: { id: cmdSeq++, kind: 'fit' },
    }),
}));
