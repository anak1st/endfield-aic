/**
 * 静态目录与地区存档缓存。
 *
 * 只负责「数据从哪来、什么时候失效」，不持有任何视图或交互状态；
 * 视图状态见 `workspaceStore`，实体导航状态见 `entityNavStore`。
 */

import { create } from 'zustand';
import {
  fetchBlueprintList,
  fetchRegionBlueprint,
} from '@/domain/api';
import { fetchStaticCatalog } from '@/domain/catalogData';
import { type ResolvedBaseLayout, resolveBaseLayout } from '@/domain/geometry';
import {
  type RecipeIndex,
  buildRecipeIndex,
  emptyRecipeIndex,
} from '@/domain/recipes';
import { type StaticTopology, buildStaticTopology } from '@/domain/topology';
import type {
  BlueprintRegionSummary,
  BuildingDef,
  CatalogResponse,
  ItemDef,
  RegionBlueprintResponse,
  RegionDef,
} from '@/domain/types';
import { useWorkspaceStore } from './workspaceStore';

interface CatalogState {
  initialized: boolean;
  loading: boolean;
  error: string | null;

  catalog: CatalogResponse | null;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  regionMap: Map<string, RegionDef>;
  /** 配方静态双向索引，由目录一次性构建。 */
  recipeIndex: RecipeIndex;

  availableRegions: BlueprintRegionSummary[];
  regionCache: Record<string, RegionBlueprintResponse>;

  activeRegionId: string | null;
  activeZone: string | null;
  /** 当前基地展开后的几何布局与静态拓扑。 */
  activeLayout: ResolvedBaseLayout | null;
  activeTopology: StaticTopology | null;

  bootstrap: () => Promise<void>;
  selectRegion: (regionId: string) => Promise<void>;
  selectZone: (zone: string) => void;
}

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

export const useCatalogStore = create<CatalogState>((set, get) => ({
  initialized: false,
  loading: false,
  error: null,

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

  bootstrap: async () => {
    if (get().initialized || get().loading) return;
    set({ loading: true, error: null });

    // 静态目录先就绪：即使地区接口不可用，实体、配方与图鉴仍可浏览
    let catalog: CatalogResponse;
    try {
      catalog = await fetchStaticCatalog();
    } catch (err) {
      set({
        loading: false,
        error: err instanceof Error ? err.message : '静态目录加载失败',
      });
      return;
    }

    const itemMap = new Map(catalog.items.map((i) => [i.id, i]));
    const buildingMap = new Map(catalog.buildings.map((b) => [b.id, b]));
    const regionMap = new Map(catalog.regions.map((r) => [r.id, r]));
    set({
      initialized: true,
      catalog,
      itemMap,
      buildingMap,
      regionMap,
      recipeIndex: buildRecipeIndex(catalog.recipes ?? []),
    });

    let availableRegions: BlueprintRegionSummary[];
    try {
      availableRegions = await fetchBlueprintList();
    } catch (err) {
      set({
        loading: false,
        error: err instanceof Error ? err.message : '无法连接 aic-server',
      });
      return;
    }
    set({ availableRegions });

    // 默认优先打开含双层管线的武陵，缺失时退回首个可用地区
    const defaultRegion =
      availableRegions.find((r) => r.region === 'wuling')?.region ??
      availableRegions[0]?.region;
    if (defaultRegion) {
      await get().selectRegion(defaultRegion);
    } else {
      set({ loading: false });
    }
  },

  selectRegion: async (regionId) => {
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
      });
      useWorkspaceStore.getState().resetForBaseChange();
    } catch (err) {
      set({
        loading: false,
        error: err instanceof Error ? err.message : '加载地区蓝图失败',
      });
    }
  },

  selectZone: (zone) => {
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
    });
    useWorkspaceStore.getState().resetForBaseChange();
  },
}));
