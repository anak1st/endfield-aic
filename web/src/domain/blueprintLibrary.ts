/**
 * 蓝图库筛选、搜索与排序（纯函数）。
 *
 * 按来源、地区与关键词过滤蓝图，并按已有字段在地区分组内排序；
 * 不读写本地状态文件，排序保持克制：默认顺序、名称、建筑规模。
 */

import type {
  BlueprintBaseSummary,
  BlueprintRegionSummary,
  BlueprintSource,
} from './types';

/** 蓝图来源筛选条件。 */
export type BlueprintSourceFilter = 'all' | BlueprintSource;

/** 蓝图库排序方式（均基于已有字段，不引入额外持久化）。 */
export type BlueprintSort = 'default' | 'name' | 'size';

/** 蓝图库筛选与排序参数。 */
export interface BlueprintLibraryFilter {
  source: BlueprintSourceFilter;
  regionId: string;
  query: string;
  sort: BlueprintSort;
}

/** 蓝图卡片与排序共用的展示名称。 */
export function blueprintDisplayName(base: BlueprintBaseSummary): string {
  return base.info?.name?.trim() || base.base_name;
}

/** 关键词是否命中蓝图名称、区域信息、标签、简介或所属地区名；空关键词恒为真。 */
export function matchesBlueprintQuery(
  region: BlueprintRegionSummary,
  base: BlueprintBaseSummary,
  query: string,
): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  const fields: (string | undefined)[] = [
    base.info?.name,
    base.base_name,
    base.zone_name,
    base.zone,
    region.name,
    region.region,
    base.info?.description,
    ...(base.info?.tags ?? []),
  ];
  return fields.some((field) => field?.toLowerCase().includes(q));
}

/** 比较两个蓝图的展示名称（中文按拼音排序）。 */
function compareByName(a: BlueprintBaseSummary, b: BlueprintBaseSummary): number {
  return blueprintDisplayName(a).localeCompare(blueprintDisplayName(b), 'zh-CN');
}

/** 对单个地区内的蓝图列表应用排序。 */
export function sortBlueprintBases(
  bases: readonly BlueprintBaseSummary[],
  sort: BlueprintSort,
): BlueprintBaseSummary[] {
  const list = [...bases];
  if (sort === 'name') {
    list.sort(compareByName);
  } else if (sort === 'size') {
    list.sort(
      (a, b) => b.building_count - a.building_count || compareByName(a, b),
    );
  }
  return list;
}

/**
 * 按来源、地区与关键词筛选地区蓝图列表，并在各地区内按指定方式排序。
 *
 * 某地区本身加载损坏时（`region.error`），只要匹配地区筛选且未处于搜索/用户筛选下，
 * 仍保留展示错误卡片，避免吞掉加载异常。
 */
export function filterAndSortBlueprintRegions(
  regions: readonly BlueprintRegionSummary[],
  filter: BlueprintLibraryFilter,
): BlueprintRegionSummary[] {
  const { source, regionId, query, sort } = filter;
  const trimmedQuery = query.trim();

  return regions
    .filter((region) => regionId === 'all' || region.region === regionId)
    .map((region) => {
      const matched = region.bases.filter((base) => {
        const baseSource: BlueprintSource = base.source ?? 'builtin';
        if (source !== 'all' && baseSource !== source) return false;
        return matchesBlueprintQuery(region, base, trimmedQuery);
      });
      return {
        ...region,
        bases: sortBlueprintBases(matched, sort),
      };
    })
    .filter((region) => {
      if (region.bases.length > 0) return true;
      return Boolean(region.error) && source !== 'user' && !trimmedQuery;
    });
}
