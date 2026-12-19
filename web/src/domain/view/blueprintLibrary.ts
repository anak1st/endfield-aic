/**
 * 蓝图库筛选、标签汇总、搜索与排序（纯函数）。
 *
 * 蓝图按来源只分 `builtin` 与 `user`，展示与筛选完全基于来源、标签（含地区标签）与关键词，
 * 不按地区做结构性分组。
 */

import type { BlueprintSource, BlueprintSummary } from '@/domain/model/catalog';

/** 蓝图来源筛选条件。 */
export type BlueprintSourceFilter = 'all' | BlueprintSource;

/** 蓝图库排序方式（默认顺序、名称、建筑规模）。 */
export type BlueprintSort = 'default' | 'name' | 'size';

/** 蓝图库筛选与排序参数。 */
export interface BlueprintLibraryFilter {
  source: BlueprintSourceFilter;
  /** 标签筛选：`'all'` 表示不限标签。 */
  tag: string;
  query: string;
  sort: BlueprintSort;
}

/** 蓝图卡片与排序共用的展示名称。 */
export function blueprintDisplayName(entry: BlueprintSummary): string {
  return entry.info?.name?.trim() || entry.id;
}

/** 提取蓝图列表中的全部不重复标签（按出现频次降序、名称拼音升序）。 */
export function collectBlueprintTags(
  entries: readonly BlueprintSummary[],
): string[] {
  const counts = new Map<string, number>();
  for (const entry of entries) {
    for (const raw of entry.info?.tags ?? []) {
      const tag = raw.trim();
      if (!tag) continue;
      counts.set(tag, (counts.get(tag) ?? 0) + 1);
    }
  }
  return [...counts.entries()]
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0], 'zh-CN'))
    .map(([tag]) => tag);
}

/** 关键词是否命中蓝图名称、ID、描述、作者或标签；空关键词恒为真。 */
export function matchesBlueprintQuery(
  entry: BlueprintSummary,
  query: string,
): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  const fields: (string | undefined)[] = [
    entry.info?.name,
    entry.id,
    entry.info?.description,
    entry.info?.author,
    ...(entry.info?.tags ?? []),
  ];
  return fields.some((field) => field?.toLowerCase().includes(q));
}

/** 比较两张蓝图的展示名称（中文按拼音排序）。 */
function compareByName(a: BlueprintSummary, b: BlueprintSummary): number {
  return blueprintDisplayName(a).localeCompare(blueprintDisplayName(b), 'zh-CN');
}

/** 按来源、标签、关键词与排序规则过滤蓝图平铺列表。 */
export function filterAndSortBlueprints(
  entries: readonly BlueprintSummary[],
  filter: BlueprintLibraryFilter,
): BlueprintSummary[] {
  const { source, tag, query, sort } = filter;
  const trimmedQuery = query.trim();

  const matched = entries.filter((entry) => {
    if (source !== 'all' && entry.source !== source) return false;
    if (tag !== 'all') {
      const tags = entry.info?.tags ?? [];
      if (!tags.includes(tag)) return false;
    }
    return matchesBlueprintQuery(entry, trimmedQuery);
  });

  const list = [...matched];
  if (sort === 'name') {
    list.sort(compareByName);
  } else if (sort === 'size') {
    list.sort(
      (a, b) => b.building_count - a.building_count || compareByName(a, b),
    );
  }
  return list;
}
