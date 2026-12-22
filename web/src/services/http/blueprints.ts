/**
 * 蓝图接口：读取内置与用户蓝图摘要、详情，并保存或删除用户蓝图。
 */

import type {
  BlueprintDetailResponse,
  BlueprintDocument,
  BlueprintSource,
  BlueprintSummary,
} from '@/domain/model/factory';
import { fetchJson } from './client';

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
