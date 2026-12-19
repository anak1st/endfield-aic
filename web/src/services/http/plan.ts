/**
 * 规划接口：提交配方分析请求。
 */

import type { PlanRequest, PlanResult } from '@/domain/model/plan';
import { fetchJson } from './client';

/** 提交配方分析请求，可按调用方提供的信号取消。 */
export function postPlan(
  req: PlanRequest,
  signal?: AbortSignal,
): Promise<PlanResult> {
  return fetchJson<PlanResult>('/api/plan', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(req),
    signal,
  });
}
