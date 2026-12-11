/**
 * 极薄 HTTP 接口客户端：直接消费 `aic-server` 返回的原生领域 JSON。
 */

import type {
  BlueprintRegionSummary,
  CatalogResponse,
  RegionBlueprintResponse,
} from '@/domain/types';

async function fetchJson<T>(url: string): Promise<T> {
  const res = await fetch(url);
  if (!res.ok) {
    let detail = `HTTP ${res.status}`;
    try {
      const body = (await res.json()) as { error?: string };
      if (body.error) detail = body.error;
    } catch {
      // 忽略非 JSON 错误体
    }
    throw new Error(detail);
  }
  return (await res.json()) as T;
}

export function fetchCatalog(): Promise<CatalogResponse> {
  return fetchJson<CatalogResponse>('/api/catalog');
}

export function fetchBlueprintList(): Promise<BlueprintRegionSummary[]> {
  return fetchJson<BlueprintRegionSummary[]>('/api/blueprints');
}

export function fetchRegionBlueprint(
  region: string,
): Promise<RegionBlueprintResponse> {
  return fetchJson<RegionBlueprintResponse>(
    `/api/blueprints/${encodeURIComponent(region)}`,
  );
}
