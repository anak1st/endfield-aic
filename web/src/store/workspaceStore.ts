/**
 * 工作台视图状态：一级视图、图鉴筛选、图层、选中与相机指令。
 *
 * 这里只放「用户当前在看什么、选中了什么」，静态目录与地区数据在 `catalogStore`。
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

export type WorkspaceView = 'blueprint' | 'assets';
export type AssetGalleryTab = 'buildings' | 'items';

interface WorkspaceState {
  activeView: WorkspaceView;

  /** 素材图鉴筛选与选中状态（与顶栏、底栏共享）。 */
  galleryTab: AssetGalleryTab;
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
  hover: HoverInfo | null;
  zoomPercent: number;
  inspectorOpen: boolean;
  cameraCommand: CameraCommand | null;

  setActiveView: (view: WorkspaceView) => void;
  setGalleryTab: (tab: AssetGalleryTab) => void;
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
  setHover: (info: HoverInfo | null) => void;
  setZoomPercent: (percent: number) => void;
  setInspectorOpen: (open: boolean) => void;
  requestFit: () => void;
  focusCell: (x: number, y: number) => void;
  /** 切换地区或基地后清空选中、悬停并重新适配视野。 */
  resetForBaseChange: () => void;
}

let cmdSeq = 1;

export const useWorkspaceStore = create<WorkspaceState>((set) => ({
  activeView: 'blueprint',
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
  hover: null,
  zoomPercent: 100,
  inspectorOpen: true,
  cameraCommand: null,

  setActiveView: (activeView) => set({ activeView }),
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

  setHover: (hover) => set({ hover }),

  setZoomPercent: (zoomPercent) => set({ zoomPercent }),

  setInspectorOpen: (inspectorOpen) => set({ inspectorOpen }),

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
