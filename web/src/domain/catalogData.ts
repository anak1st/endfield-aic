/**
 * 静态目录加载：按类别取回 JSON 文件，并校验每份文件的顶层结构。
 *
 * 各文件由构建步骤生成到同一目录，文件名固定；派生索引由调用方按需构建。
 */

import type {
  BuildingDef,
  CatalogResponse,
  ItemDef,
  RecipeDef,
  RegionDef,
} from './types';

/** 各类定义对应的静态文件地址。 */
const CATALOG_URLS = {
  items: '/data/items.json',
  buildings: '/data/buildings.json',
  recipes: '/data/recipes.json',
  regions: '/data/regions.json',
} as const;

/** 取回单个数组文件；失败或结构不符时抛出可直接展示的中文错误。 */
async function fetchSection<T>(url: string): Promise<T[]> {
  const res = await fetch(url, { cache: 'no-cache' });
  if (!res.ok) {
    throw new Error(`静态目录加载失败：${url}（HTTP ${res.status}）`);
  }
  const data: unknown = await res.json();
  if (!Array.isArray(data)) {
    throw new Error(`静态目录格式不正确：${url} 应为数组`);
  }
  return data as T[];
}

/** 取回静态目录全部分类；任一文件失败即整体失败。 */
export async function fetchStaticCatalog(): Promise<CatalogResponse> {
  const [items, buildings, recipes, regions] = await Promise.all([
    fetchSection<ItemDef>(CATALOG_URLS.items),
    fetchSection<BuildingDef>(CATALOG_URLS.buildings),
    fetchSection<RecipeDef>(CATALOG_URLS.recipes),
    fetchSection<RegionDef>(CATALOG_URLS.regions),
  ]);
  return { items, buildings, recipes, regions };
}
