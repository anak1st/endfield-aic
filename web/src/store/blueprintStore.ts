/**
 * 蓝图数据状态：地区摘要列表、地区存档缓存与当前展开基地的布局和静态拓扑。
 *
 * 摘要列表加载与单基地加载使用独立的 loading / error 通道，避免并发请求互相覆盖；
 * 强制刷新会递增请求序号，防止在途旧请求把过期结果写回缓存。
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
import { useBlueprintViewStore } from './blueprintViewStore';

interface BlueprintState {
  /** 可用地区摘要。 */
  availableRegions: BlueprintRegionSummary[];
  /** 按地区缓存的原生存档与校验结果。 */
  regionCache: Record<string, RegionBlueprintResponse>;
  /** 地区摘要是否加载中。 */
  regionsLoading: boolean;
  /** 地区摘要加载失败原因。 */
  regionsError: string | null;
  /** 当前地区标识。 */
  activeRegionId: string | null;
  /** 当前基地标识。 */
  activeZone: string | null;
  /** 当前基地展开后的几何布局。 */
  layout: ResolvedBaseLayout | null;
  /** 由布局推导的静态连通关系。 */
  topology: StaticTopology | null;
  /** 单基地存档是否加载中。 */
  baseLoading: boolean;
  /** 单基地加载失败原因。 */
  baseError: string | null;
  /** 加载地区摘要；`force` 为真时清空缓存并重新拉取，返回是否成功。 */
  loadRegions: (force?: boolean) => Promise<boolean>;
  /** 加载指定基地并展开布局；地区存档缺失时先拉取。 */
  selectBase: (region: string, zone: string) => Promise<void>;
}

/** 地区摘要并发去重句柄。 */
let regionsPromise: Promise<BlueprintRegionSummary[]> | null = null;

/** 单基地加载与刷新共享序号，用于丢弃过期的在途结果。 */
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
  regionsLoading: false,
  regionsError: null,
  activeRegionId: null,
  activeZone: null,
  layout: null,
  topology: null,
  baseLoading: false,
  baseError: null,

  loadRegions: async (force = false) => {
    if (force) {
      regionsPromise = null;
      loadSequence += 1;
      set({
        regionCache: {},
        activeRegionId: null,
        activeZone: null,
        layout: null,
        topology: null,
        regionsError: null,
        baseError: null,
      });
    } else if (get().availableRegions.length > 0) {
      return true;
    }

    set({ regionsLoading: true, regionsError: null });
    regionsPromise ??= fetchBlueprintList();
    try {
      const regions = await regionsPromise;
      set({
        availableRegions: regions,
        regionsLoading: false,
        regionsError: null,
      });
      return true;
    } catch (err) {
      regionsPromise = null;
      set({
        regionsLoading: false,
        regionsError:
          err instanceof Error ? err.message : '无法加载地区蓝图列表',
      });
      return false;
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
    set({
      baseLoading: true,
      baseError: null,
      layout: null,
      topology: null,
    });

    try {
      let data = get().regionCache[region];
      if (!data) {
        data = await fetchRegionBlueprint(region);
        if (sequence !== loadSequence) return;
        set({ regionCache: { ...get().regionCache, [region]: data } });
      }

      if (!data.save.bases[zone]) {
        set({
          baseLoading: false,
          baseError: `地区 ${region} 没有基地 ${zone}`,
        });
        return;
      }
      const base = resolveBase(data, zone);
      if (!base) {
        set({
          baseLoading: false,
          baseError: `无法解析 ${region}/${zone} 的基地定义`,
        });
        return;
      }
      if (sequence !== loadSequence) return;

      const supportsPipes = REGION_MAP.get(region)?.supports_pipes ?? true;
      set({
        baseLoading: false,
        baseError: null,
        activeRegionId: region,
        activeZone: zone,
        layout: base.layout,
        topology: base.topology,
      });
      useBlueprintViewStore.getState().resetForBaseChange(supportsPipes);
    } catch (err) {
      if (sequence !== loadSequence) return;
      set({
        baseLoading: false,
        baseError: err instanceof Error ? err.message : '加载地区蓝图失败',
      });
    }
  },
}));
