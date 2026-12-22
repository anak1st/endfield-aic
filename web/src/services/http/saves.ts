/**
 * 存档接口：读取、创建、重命名与删除存档槽位和时间线快照。
 */

import type {
  CreateSaveRequest,
  CreateSaveResponse,
  GameSaveDetail,
  GameSaveSummary,
  SaveSlotMeta,
} from '@/domain/model/game';
import { fetchJson } from './client';

/** 列出本地全部第一层游戏存档槽位摘要。 */
export function fetchGameSaves(): Promise<GameSaveSummary[]> {
  return fetchJson<GameSaveSummary[]>('/api/saves');
}

/** 读取指定存档槽位及其全部第二层时间线快照列表。 */
export function fetchGameSaveDetail(
  saveId: string,
  signal?: AbortSignal,
): Promise<GameSaveDetail> {
  return fetchJson<GameSaveDetail>(
    `/api/saves/${encodeURIComponent(saveId)}`,
    signal ? { signal } : undefined,
  );
}

/** 创建涵盖全游戏全部地区的新本地存档，并可选立即加载。 */
export function createGameSave(
  req: CreateSaveRequest,
): Promise<CreateSaveResponse> {
  return fetchJson<CreateSaveResponse>('/api/saves', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(req),
  });
}

/** 重命名第一层游戏存档槽位。 */
export function renameGameSave(
  saveId: string,
  name: string,
): Promise<SaveSlotMeta> {
  return fetchJson<SaveSlotMeta>(`/api/saves/${encodeURIComponent(saveId)}`, {
    method: 'PATCH',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ name }),
  });
}

/** 删除整个第一层游戏存档槽位。 */
export function deleteGameSave(saveId: string): Promise<{ deleted_id: string }> {
  return fetchJson<{ deleted_id: string }>(
    `/api/saves/${encodeURIComponent(saveId)}`,
    { method: 'DELETE' },
  );
}

/** 删除指定存档下的单条第二层时间线快照。 */
export function deleteGameSnapshot(
  saveId: string,
  snapshotId: string,
): Promise<{ save_id: string; deleted_snapshot_id: string }> {
  return fetchJson<{ save_id: string; deleted_snapshot_id: string }>(
    `/api/saves/${encodeURIComponent(saveId)}/snapshots/${encodeURIComponent(snapshotId)}`,
    { method: 'DELETE' },
  );
}
