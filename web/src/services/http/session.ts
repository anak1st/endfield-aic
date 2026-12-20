/**
 * 游戏会话接口：加载存档、保存当前运行态与关闭会话。
 */

import type {
  ProductionReport,
  SaveSessionResponse,
  SessionSnapshot,
} from '@/domain/model/game';
import { fetchJson } from './client';

/** 加载指定存档最新快照或回档至指定历史快照。 */
export function loadGameSession(req: {
  save_id: string;
  snapshot_id?: string;
  paused?: boolean;
}): Promise<SessionSnapshot> {
  return fetchJson<SessionSnapshot>('/api/session/load', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(req),
  });
}

/** 将当前实时运行态作为新手动保存点存入当前存档。 */
export function saveGameSession(req?: {
  label?: string;
}): Promise<SaveSessionResponse> {
  return fetchJson<SaveSessionResponse>('/api/session/save', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(req ?? {}),
  });
}

/** 关闭并卸载当前活跃游戏会话。 */
export function closeGameSession(): Promise<{ closed: boolean }> {
  return fetchJson<{ closed: boolean }>('/api/session/close', {
    method: 'POST',
  });
}

/** 读取当前会话中指定地区的生产报表（历史曲线、现状与理论）。 */
export function fetchProductionReport(
  region: string,
  signal?: AbortSignal,
): Promise<ProductionReport> {
  return fetchJson<ProductionReport>(
    `/api/session/report?region=${encodeURIComponent(region)}`,
    { signal },
  );
}
