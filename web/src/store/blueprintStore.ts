/**
 * 蓝图数据状态：平铺双来源蓝图摘要列表、单图详情缓存与当前展开的 2D 几何布局和静态拓扑。
 */

import {
  create } from 'zustand';
import {
  deleteUserBlueprint,
  fetchBlueprintDetail,
  fetchBlueprintList,
  } from '@/services/http/blueprints';
import { BUILDING_MAP,
  REGION_MAP } from '@/domain/catalog/data';
import {
  isConduitBuilding,
  type ResolvedBaseLayout,
  resolveBaseLayout,
  } from '@/domain/layout/geometry';
import { type StaticTopology,
  buildStaticTopology } from '@/domain/layout/topology';
import type {
  BaseAreaDef,
} from '@/domain/model/catalog';
import {
  BlueprintDetailResponse,
  BlueprintSource,
  BlueprintSummary,
} from '@/domain/model/factory';
import { useBlueprintViewStore } from './blueprintViewStore';

/** 构造单张蓝图缓存键。 */
export function blueprintKey(source: BlueprintSource, id: string): string {
  return `${source}:${id}`;
}

/** 为蓝图解析预览用基地规格：若声明了合法 `intended` 基地则复用其尺寸，否则按蓝图包围盒构造通用预览画布。 */
function resolvePreviewBaseDef(detail: BlueprintDetailResponse): {
  baseDef: BaseAreaDef;
  supportsPipes: boolean;
  supportsGas: boolean;
  supportsFormation: boolean;
} {
  const intended = detail.blueprint.requirements?.intended;
  if (intended) {
    const regDef = REGION_MAP.get(intended.region);
    const base = regDef?.bases.find((b) => b.zone === intended.zone);
    if (regDef && base) {
      return {
        baseDef: base,
        supportsPipes: regDef.supports_pipes,
        supportsGas: regDef.supports_gas_environment,
        supportsFormation: regDef.supports_formations,
      };
    }
  }

  const minW = Math.max(
    16,
    detail.bounds.min_x + detail.bounds.width + 2,
  );
  const minH = Math.max(
    16,
    detail.bounds.min_y + detail.bounds.height + 2,
  );
  const hasPipes =
    (detail.preview_factory.pipes?.length ?? 0) > 0 ||
    (detail.preview_factory.conduits?.length ?? 0) > 0 ||
    detail.preview_factory.buildings.some((b) => {
      const def = BUILDING_MAP.get(b.kind);
      return def !== undefined && isConduitBuilding(def);
    });
  const intendedRegion = intended
    ? REGION_MAP.get(intended.region)
    : undefined;
  return {
    baseDef: {
      region: intended?.region ?? 'generic',
      zone: detail.id,
      zone_name: detail.source === 'user' ? '用户蓝图' : '内置蓝图',
      name: detail.blueprint.info?.name?.trim() || detail.id,
      kind: 'sub_base',
      introduced_in: '1.0',
      width: minW,
      height: minH,
      outer_ring: 2,
      warehouse_bus: 'BuildableComponents',
      building_limits: [],
    },
    supportsPipes: hasPipes || (intendedRegion?.supports_pipes ?? true),
    supportsGas: intendedRegion?.supports_gas_environment ?? true,
    supportsFormation: intendedRegion?.supports_formations ?? true,
  };
}

interface BlueprintState {
  /** 平铺双来源蓝图摘要列表（`user` + `builtin`）。 */
  entries: BlueprintSummary[];
  /** 单张蓝图完整详情缓存（键为 `source:id`）。 */
  detailCache: Record<string, BlueprintDetailResponse>;
  /** 列表加载状态。 */
  listLoading: boolean;
  /** 列表加载错误。 */
  listError: string | null;
  /** 当前打开预览的蓝图来源与 ID。 */
  activeSource: BlueprintSource | null;
  activeId: string | null;
  /** 当前打开预览的蓝图完整详情。 */
  activeDetail: BlueprintDetailResponse | null;
  /** 当前蓝图预览环境是否支持管道图层。 */
  supportsPipes: boolean;
  /** 当前蓝图预览环境是否支持环境气体图层。 */
  supportsGas: boolean;
  /** 当前蓝图预览环境是否支持明晦投影图层。 */
  supportsFormation: boolean;
  /** 当前蓝图展开后的几何布局。 */
  layout: ResolvedBaseLayout | null;
  /** 由布局推导的静态连通关系。 */
  topology: StaticTopology | null;
  /** 单图加载状态与错误。 */
  detailLoading: boolean;
  detailError: string | null;
  /** 蓝图管理操作错误（如删除用户蓝图失败）。 */
  actionError: string | null;
  /** 清除操作错误提示。 */
  clearActionError: () => void;
  /** 加载平铺蓝图摘要；`force` 为真时清空缓存重新扫描。 */
  loadBlueprints: (force?: boolean) => Promise<boolean>;
  /** 加载并展开单张蓝图预览。 */
  selectBlueprint: (source: BlueprintSource, id: string) => Promise<void>;
  /** 删除一张用户蓝图并刷新列表。 */
  removeUserBlueprint: (id: string) => Promise<boolean>;
}

let listPromise: Promise<BlueprintSummary[]> | null = null;
let listSequence = 0;
let loadSequence = 0;

export const useBlueprintStore = create<BlueprintState>((set, get) => ({
  entries: [],
  detailCache: {},
  listLoading: false,
  listError: null,
  activeSource: null,
  activeId: null,
  activeDetail: null,
  supportsPipes: true,
  supportsGas: true,
  supportsFormation: true,
  layout: null,
  topology: null,
  detailLoading: false,
  detailError: null,
  actionError: null,

  clearActionError: () => set({ actionError: null }),

  loadBlueprints: async (force = false) => {
    if (force) {
      listPromise = null;
      listSequence += 1;
      loadSequence += 1;
      set({
        detailCache: {},
        activeSource: null,
        activeId: null,
        activeDetail: null,
        layout: null,
        topology: null,
        listError: null,
        detailError: null,
      });
    } else if (get().entries.length > 0 && !listPromise) {
      return true;
    }

    const seq = listPromise ? listSequence : ++listSequence;
    const inflight = (listPromise ??= fetchBlueprintList());
    set({ listLoading: true, listError: null });
    try {
      const entries = await inflight;
      if (seq !== listSequence) {
        return false;
      }
      listPromise = null;
      set({
        entries,
        listLoading: false,
        listError: null,
      });
      return true;
    } catch (err) {
      if (seq !== listSequence) {
        return false;
      }
      listPromise = null;
      set({
        listLoading: false,
        listError: err instanceof Error ? err.message : '无法加载蓝图列表',
      });
      return false;
    }
  },

  selectBlueprint: async (source, id) => {
    const current = get();
    if (
      current.activeSource === source &&
      current.activeId === id &&
      current.layout &&
      current.topology
    ) {
      return;
    }

    const sequence = ++loadSequence;
    set({
      detailLoading: true,
      detailError: null,
      activeSource: source,
      activeId: id,
      activeDetail: null,
      layout: null,
      topology: null,
    });

    try {
      const key = blueprintKey(source, id);
      let detail = get().detailCache[key];
      if (!detail) {
        detail = await fetchBlueprintDetail(source, id);
        if (sequence !== loadSequence) return;
        set({ detailCache: { ...get().detailCache, [key]: detail } });
      }

      const { baseDef, supportsPipes, supportsGas, supportsFormation } =
        resolvePreviewBaseDef(detail);
      const layout = resolveBaseLayout(
        baseDef,
        detail.preview_factory,
        BUILDING_MAP,
      );
      const topology = buildStaticTopology(layout);
      if (sequence !== loadSequence) return;

      set({
        detailLoading: false,
        detailError: null,
        activeSource: source,
        activeId: id,
        activeDetail: detail,
        supportsPipes,
        supportsGas,
        supportsFormation,
        layout,
        topology,
      });
      useBlueprintViewStore.getState().resetForBaseChange({
        pipes: supportsPipes,
        gas: supportsGas,
        formation: supportsFormation,
      });
    } catch (err) {
      if (sequence !== loadSequence) return;
      set({
        detailLoading: false,
        detailError: err instanceof Error ? err.message : '加载蓝图失败',
      });
    }
  },

  removeUserBlueprint: async (id) => {
    set({ actionError: null });
    try {
      await deleteUserBlueprint(id);
      await get().loadBlueprints(true);
      return true;
    } catch (err) {
      set({
        actionError: err instanceof Error ? err.message : '删除蓝图失败',
      });
      return false;
    }
  },
}));
