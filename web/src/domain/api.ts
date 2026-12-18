/**
 * 极薄 HTTP 接口客户端：直接消费 `aic-server` 返回的原生领域 JSON。
 */

import type {
  CreateSaveRequest,
  CreateSaveResponse,
  GameSaveDetail,
  GameSaveSummary,
  SaveSessionResponse,
  SaveSlotMeta,
  SessionSnapshot,
} from '@/domain/gameTypes';
import type { PlanRequest, PlanResult } from '@/domain/planTypes';
import type {
  AppConfig,
  BlueprintDetailResponse,
  BlueprintDocument,
  BlueprintSource,
  BlueprintSummary,
  BundledDataStatus,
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

/** 平铺列出 `builtin` 与 `user` 目录下的全部蓝图摘要。 */
export function fetchBlueprintList(): Promise<BlueprintSummary[]> {
  return fetchJson<BlueprintSummary[]>('/api/blueprints');
}

/** 读取单张蓝图的完整本体、预览工厂与可选参考校验报告。 */
export function fetchBlueprintDetail(
  source: BlueprintSource,
  id: string,
): Promise<BlueprintDetailResponse> {
  return fetchJson<BlueprintDetailResponse>(
    `/api/blueprints/${encodeURIComponent(source)}/${encodeURIComponent(id)}`,
  );
}

/** 校验并保存一张用户自建蓝图到 `blueprints/user/`。 */
export function saveUserBlueprint(
  blueprint: BlueprintDocument,
  id?: string,
): Promise<BlueprintSummary> {
  return fetchJson<BlueprintSummary>('/api/blueprints/user', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ id, blueprint }),
  });
}

/** 删除一张用户自建蓝图。 */
export function deleteUserBlueprint(
  id: string,
): Promise<{ deleted_id: string }> {
  return fetchJson<{ deleted_id: string }>(
    `/api/blueprints/user/${encodeURIComponent(id)}`,
    { method: 'DELETE' },
  );
}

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

/** 列出本地全部第一层游戏存档槽位摘要。 */
export function fetchGameSaves(): Promise<GameSaveSummary[]> {
  return fetchJson<GameSaveSummary[]>('/api/saves');
}

/** 读取指定存档槽位及其全部第二层时间线快照列表。 */
export function fetchGameSaveDetail(saveId: string): Promise<GameSaveDetail> {
  return fetchJson<GameSaveDetail>(`/api/saves/${encodeURIComponent(saveId)}`);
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

/** 当前服务进程声明的宿主能力。 */
export interface AppCapabilities {
  /** 是否允许在页面内结束宿主应用（纯前端浏览器模式为 `false`）。 */
  can_quit: boolean;
}

/** 读取当前服务进程的宿主能力；纯前端模式不允许结束应用。 */
export function fetchAppCapabilities(): Promise<AppCapabilities> {
  return fetchJson<AppCapabilities>('/api/app/capabilities');
}

/** 读取应用级本地配置（`<data_dir>/config.json`）。 */
export function fetchAppConfig(): Promise<AppConfig> {
  return fetchJson<AppConfig>('/api/config');
}

/** 校验并保存应用级本地配置。 */
export function updateAppConfig(config: AppConfig): Promise<AppConfig> {
  return fetchJson<AppConfig>('/api/config', {
    method: 'PUT',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(config),
  });
}

/** 结束游戏：仅宿主模式可用；先保存并关闭会话，再由宿主退出应用进程。 */
export function quitGameApp(): Promise<{ closing: boolean }> {
  return fetchJson<{ closing: boolean }>('/api/app/quit', {
    method: 'POST',
  });
}
