/**
 * 全局工作台 Zustand 状态存储。
 * 管理静态目录、内置两套地区蓝图切换、图层显隐、选中检视与画布聚焦信号。
 */

import { create } from 'zustand';
import {
  fetchBlueprintList,
  fetchCatalog,
  fetchRegionBlueprint,
} from '@/domain/api';
import { type ResolvedBaseLayout, resolveBaseLayout } from '@/domain/geometry';
import {
  type RecipeIndex,
  buildRecipeIndex,
  emptyRecipeIndex,
} from '@/domain/recipes';
import { type StaticTopology, buildStaticTopology } from '@/domain/topology';
import type {
  BlueprintRegionSummary,
  BuildingCategory,
  BuildingDef,
  CameraCommand,
  CatalogResponse,
  HoverInfo,
  ItemCategory,
  ItemDef,
  LayerVisibility,
  RegionBlueprintResponse,
  RegionDef,
  SelectionRef,
} from '@/domain/types';

export type { CameraCommand, HoverInfo, LayerVisibility };

export type WorkspaceView = 'blueprint' | 'assets';
export type AssetGalleryTab = 'buildings' | 'items';

interface WorkspaceState {
  initialized: boolean;
  loading: boolean;
  error: string | null;

  activeView: WorkspaceView;

  /** 素材图鉴筛选与选中状态（与顶栏和底栏共享，切换大标签时保持上下文）。 */
  galleryTab: AssetGalleryTab;
  galleryBuildingCat: 'all' | BuildingCategory;
  galleryItemCat: 'all' | ItemCategory;
  galleryQuery: string;
  gallerySelectedBuildingId: string | null;
  gallerySelectedItemId: string | null;

  catalog: CatalogResponse | null;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  regionMap: Map<string, RegionDef>;
  /** 配方静态双向索引（由目录一次性构建，供设备/物品/链条视图共用）。 */
  recipeIndex: RecipeIndex;

  availableRegions: BlueprintRegionSummary[];
  regionCache: Record<string, RegionBlueprintResponse>;

  activeRegionId: string | null;
  activeZone: string | null;

  /** 当前基地展开后的纯几何布局与静态拓扑（2D / 未来 3D 共享）。 */
  activeLayout: ResolvedBaseLayout | null;
  activeTopology: StaticTopology | null;

  layers: LayerVisibility;
  selection: SelectionRef | null;
  traceEnabled: boolean;
  /** 视图旋转角（度，90° 整数倍）；只影响画布视角，不改变蓝图数据。 */
  viewRotation: number;
  hover: HoverInfo | null;
  zoomPercent: number;
  inspectorOpen: boolean;
  cameraCommand: CameraCommand | null;
  /** 右侧面板当前独立展示的物品详情（优先级高于画布选中对象）。 */
  itemDetailId: string | null;
  /** 物品详情的前进历史，用于返回上一件物品。 */
  itemDetailHistory: string[];

  bootstrap: () => Promise<void>;
  setActiveView: (view: WorkspaceView) => void;
  setGalleryTab: (tab: AssetGalleryTab) => void;
  setGalleryBuildingCat: (cat: 'all' | BuildingCategory) => void;
  setGalleryItemCat: (cat: 'all' | ItemCategory) => void;
  setGalleryQuery: (query: string) => void;
  setGallerySelectedBuildingId: (id: string | null) => void;
  setGallerySelectedItemId: (id: string | null) => void;
  selectRegion: (regionId: string) => Promise<void>;
  selectZone: (zone: string) => void;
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
  openItemDetail: (itemId: string) => void;
  closeItemDetail: () => void;
  backItemDetail: () => void;
}

let cmdSeq = 1;

function computeActiveBase(
  regionData: RegionBlueprintResponse | undefined,
  zone: string | null,
  regionMap: Map<string, RegionDef>,
  buildingMap: Map<string, BuildingDef>,
): { layout: ResolvedBaseLayout | null; topology: StaticTopology | null } {
  if (!regionData || !zone) return { layout: null, topology: null };
  const regionDef = regionMap.get(regionData.save.region);
  const baseDef = regionDef?.bases.find((b) => b.zone === zone);
  const factory = regionData.save.bases[zone];
  if (!baseDef || !factory) return { layout: null, topology: null };

  const layout = resolveBaseLayout(baseDef, factory, buildingMap);
  const topology = buildStaticTopology(layout);
  return { layout, topology };
}

export const useWorkspaceStore = create<WorkspaceState>((set, get) => ({
  initialized: false,
  loading: false,
  error: null,
  activeView: 'blueprint',
  galleryTab: 'buildings',
  galleryBuildingCat: 'all',
  galleryItemCat: 'all',
  galleryQuery: '',
  gallerySelectedBuildingId: null,
  gallerySelectedItemId: null,

  catalog: null,
  itemMap: new Map(),
  buildingMap: new Map(),
  regionMap: new Map(),
  recipeIndex: emptyRecipeIndex(),

  availableRegions: [],
  regionCache: {},

  activeRegionId: null,
  activeZone: null,
  activeLayout: null,
  activeTopology: null,

  layers: {
    ground: true,
    pipe: true,
    ports: false,
    power: false,
    environment: false,
    pipeFocus: false,
  },
  selection: null,
  traceEnabled: true,
  viewRotation: 0,
  hover: null,
  zoomPercent: 100,
  inspectorOpen: true,
  cameraCommand: null,
  itemDetailId: null,
  itemDetailHistory: [],

  bootstrap: async () => {
    if (get().initialized || get().loading) return;
    set({ loading: true, error: null });
    try {
      const [catalog, availableRegions] = await Promise.all([
        fetchCatalog(),
        fetchBlueprintList(),
      ]);
      const itemMap = new Map(catalog.items.map((i) => [i.id, i]));
      const buildingMap = new Map(catalog.buildings.map((b) => [b.id, b]));
      const regionMap = new Map(catalog.regions.map((r) => [r.id, r]));
      const recipeIndex = buildRecipeIndex(catalog.recipes ?? []);

      set({
        initialized: true,
        catalog,
        itemMap,
        buildingMap,
        regionMap,
        recipeIndex,
        availableRegions,
      });

      // 默认优先打开包含双层管线的武陵（若不存在则取首个可用地区）
      const defaultRegion =
        availableRegions.find((r) => r.region === 'wuling')?.region ??
        availableRegions[0]?.region;
      if (defaultRegion) {
        await get().selectRegion(defaultRegion);
      } else {
        set({ loading: false });
      }
    } catch (err) {
      set({
        loading: false,
        error: err instanceof Error ? err.message : '无法连接 aic-server',
      });
    }
  },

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

  selectRegion: async (regionId: string) => {
    set({ loading: true, error: null });
    try {
      let data = get().regionCache[regionId];
      if (!data) {
        data = await fetchRegionBlueprint(regionId);
      }
      const firstZone = data.ordered_zones[0] ?? null;
      const { regionMap, buildingMap, regionCache } = get();
      const { layout, topology } = computeActiveBase(
        data,
        firstZone,
        regionMap,
        buildingMap,
      );

      set({
        loading: false,
        regionCache: { ...regionCache, [regionId]: data },
        activeRegionId: regionId,
        activeZone: firstZone,
        activeLayout: layout,
        activeTopology: topology,
        selection: null,
        hover: null,
        itemDetailId: null,
        itemDetailHistory: [],
        cameraCommand: { id: cmdSeq++, kind: 'fit' },
      });
    } catch (err) {
      set({
        loading: false,
        error: err instanceof Error ? err.message : '加载地区蓝图失败',
      });
    }
  },

  selectZone: (zone: string) => {
    const { activeRegionId, regionCache, regionMap, buildingMap } = get();
    if (!activeRegionId) return;
    const regionData = regionCache[activeRegionId];
    const { layout, topology } = computeActiveBase(
      regionData,
      zone,
      regionMap,
      buildingMap,
    );
    set({
      activeZone: zone,
      activeLayout: layout,
      activeTopology: topology,
      selection: null,
      hover: null,
      itemDetailId: null,
      itemDetailHistory: [],
      cameraCommand: { id: cmdSeq++, kind: 'fit' },
    });
  },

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

  requestFit: () =>
    set({ cameraCommand: { id: cmdSeq++, kind: 'fit' } }),

  focusCell: (x, y) =>
    set({ cameraCommand: { id: cmdSeq++, kind: 'focus_cell', x, y } }),

  openItemDetail: (itemId) =>
    set((s) => ({
      itemDetailId: itemId,
      itemDetailHistory: s.itemDetailId
        ? [...s.itemDetailHistory, s.itemDetailId]
        : s.itemDetailHistory,
    })),

  closeItemDetail: () => set({ itemDetailId: null, itemDetailHistory: [] }),

  backItemDetail: () =>
    set((s) => {
      const history = s.itemDetailHistory;
      if (history.length === 0) {
        return { itemDetailId: null, itemDetailHistory: [] };
      }
      return {
        itemDetailId: history[history.length - 1],
        itemDetailHistory: history.slice(0, -1),
      };
    }),
}));
