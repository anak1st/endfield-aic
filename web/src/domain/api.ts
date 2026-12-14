/**
 * 极薄 HTTP 接口客户端：直接消费 `aic-server` 返回的原生领域 JSON。
 */

import type { PlanRequest, PlanResult } from '@/domain/planTypes';
import type {
  BlueprintRegionSummary,
  BundledDataStatus,
  RegionBlueprintResponse,
  RestoreDataResponse,
} from '@/domain/types';

async function fetchJson<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, init);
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

export function postPlan(req: PlanRequest): Promise<PlanResult> {
  return fetchJson<PlanResult>('/api/plan', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(req),
  });
}

export function fetchDataStatus(): Promise<BundledDataStatus> {
  return fetchJson<BundledDataStatus>('/api/data/status');
}

export function restoreBundledData(
  scopes?: string[],
): Promise<RestoreDataResponse> {
  return fetchJson<RestoreDataResponse>('/api/data/restore', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ scopes: scopes ?? [] }),
  });
}
