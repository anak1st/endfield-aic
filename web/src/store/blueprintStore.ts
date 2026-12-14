/**
 * 蓝图运行态：地区摘要、地区存档缓存、当前地区与基地的展开结果。
 *
 * 当前地区与基地属于页内上下文，不进入路由；静态定义在 `domain/catalogData`。
 */

import { create } from 'zustand';
import { fetchBlueprintList, fetchRegionBlueprint } from '@/domain/api';
import { BUILDING_MAP, REGION_MAP } from '@/domain/catalogData';
import { type ResolvedBaseLayout, resolveBaseLayout } from '@/domain/geometry';
import { type StaticTopology, buildStaticTopology } from '@/domain/topology';
import type {
  BlueprintRegionSummary,
  RegionBlueprintResponse,
} from '@/domain/types';
import { useWorkspaceStore } from './workspaceStore';

interface BlueprintState {
  /** 可用地区摘要。 */
  availableRegions: BlueprintRegionSummary[];
  /** 按地区缓存的原生存档与校验结果。 */
  regionCache: Record<string, RegionBlueprintResponse>;
  /** 当前地区；为空表示尚未加载。 */
  activeRegionId: string | null;
  /** 当前基地。 */
  activeZone: string | null;
  /** 当前基地展开后的几何布局。 */
  layout: ResolvedBaseLayout | null;
  /** 由布局推导的静态连通关系。 */
  topology: StaticTopology | null;
  /** 是否正在加载地区蓝图。 */
  loading: boolean;
  /** 最近一次加载失败的中文描述。 */
  error: string | null;
  /** 加载地区摘要；`force` 为真时清空缓存重新加载。 */
  loadRegions: (force?: boolean) => Promise<void>;
  /** 加载指定基地并展开布局；地区存档缺失时先拉取。 */
  selectBase: (region: string, zone: string) => Promise<void>;
}

/** 地区摘要请求只发一次；失败后允许重试。 */
let regionsPromise: Promise<BlueprintRegionSummary[]> | null = null;

/** 加载序号，用于丢弃过期请求的结果。 */
let loadSequence = 0;

/** 由地区存档与基地标识展开布局与拓扑。 */
function resolveBase(
  data: RegionBlueprintResponse,
  zone: string,
): { layout: ResolvedBaseLayout; topology: StaticTopology } | null {
  const regionDef = REGION_MAP.get(data.save.region);
  const baseDef = regionDef?.bases.find((item) => item.zone === zone);
  const factory = data.save.bases[zone];
  if (!baseDef || !factory) return null;
  const layout = resolveBaseLayout(baseDef, factory, BUILDING_MAP);
  return { layout, topology: buildStaticTopology(layout) };
}

export const useBlueprintStore = create<BlueprintState>((set, get) => ({
  availableRegions: [],
  regionCache: {},
  activeRegionId: null,
  activeZone: null,
  layout: null,
  topology: null,
  loading: false,
  error: null,

  loadRegions: async (force = false) => {
    if (force) {
      regionsPromise = null;
      set({
        availableRegions: [],
        regionCache: {},
        activeRegionId: null,
        activeZone: null,
        layout: null,
        topology: null,
        error: null,
      });
    }
    if (get().availableRegions.length > 0) return;

    set({ loading: true, error: null });
    regionsPromise ??= fetchBlueprintList();
    try {
      const regions = await regionsPromise;
      set({ availableRegions: regions, loading: false, error: null });
    } catch (err) {
      regionsPromise = null;
      set({
        loading: false,
        error: err instanceof Error ? err.message : '无法加载地区蓝图列表',
      });
    }
  },

  selectBase: async (region, zone) => {
    const current = get();
    if (
      current.activeRegionId === region &&
      current.activeZone === zone &&
      current.layout &&
      current.topology
    ) {
      return;
    }

    const sequence = ++loadSequence;
    // 切换到另一张蓝图时先清空画布，避免弹窗里短暂显示上一张基地
    set({ loading: true, error: null, layout: null, topology: null });

    try {
      let data = get().regionCache[region];
      if (!data) {
        data = await fetchRegionBlueprint(region);
        if (sequence !== loadSequence) return;
        set({ regionCache: { ...get().regionCache, [region]: data } });
      }

      if (!data.save.bases[zone]) {
        set({ loading: false, error: `地区 ${region} 没有基地 ${zone}` });
        return;
      }
      const base = resolveBase(data, zone);
      if (!base) {
        set({ loading: false, error: `无法解析 ${region}/${zone} 的基地定义` });
        return;
      }
      if (sequence !== loadSequence) return;

      set({
        loading: false,
        error: null,
        activeRegionId: region,
        activeZone: zone,
        layout: base.layout,
        topology: base.topology,
      });
      useWorkspaceStore.getState().resetForBaseChange();
    } catch (err) {
      if (sequence !== loadSequence) return;
      set({
        loading: false,
        error: err instanceof Error ? err.message : '加载地区蓝图失败',
      });
    }
  },
}));
