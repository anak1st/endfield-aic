/**
 * 素材图鉴的筛选与当前项选择（纯函数，图鉴页与状态栏共用）。
 */

import type { BuildingCategory, BuildingDef, ItemCategory, ItemDef } from './types';

/** 关键词是否命中中文名或内部 ID；空关键词恒为真。 */
export function matchesQuery(
  entry: { name: string; id: string },
  query: string,
): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  return entry.name.toLowerCase().includes(q) || entry.id.toLowerCase().includes(q);
}

/** 按官方分类与关键词筛选建筑。 */
export function filterBuildings(
  buildings: readonly BuildingDef[],
  category: 'all' | BuildingCategory,
  query: string,
): BuildingDef[] {
  return buildings.filter(
    (b) => (category === 'all' || b.category === category) && matchesQuery(b, query),
  );
}

/** 按官方分类与关键词筛选物品。 */
export function filterItems(
  items: readonly ItemDef[],
  category: 'all' | ItemCategory,
  query: string,
): ItemDef[] {
  return items.filter(
    (i) => (category === 'all' || i.category === category) && matchesQuery(i, query),
  );
}

/** 取选中项；选中项不在当前筛选结果里时退回首项。 */
export function pickActive<T extends { id: string }>(
  list: readonly T[],
  selectedId: string | null,
): T | null {
  return list.find((entry) => entry.id === selectedId) ?? list[0] ?? null;
}
