/**
 * 系统接口：读取与恢复内置数据、读取宿主能力与配置，以及请求退出应用。
 */

import type {
  AppConfig,
  BundledDataStatus,
  RestoreDataResponse,
} from '@/domain/model/catalog';
import { fetchJson } from './client';

/** 当前服务进程声明的宿主能力。 */
export interface AppCapabilities {
  /** 是否允许在页面内结束宿主应用（纯前端浏览器模式为 `false`）。 */
  can_quit: boolean;
}

/** 读取随包内置数据的状态。 */
export function fetchDataStatus(): Promise<BundledDataStatus> {
  return fetchJson<BundledDataStatus>('/api/data/status');
}

/** 恢复随包内置数据，可限定恢复范围。 */
export function restoreBundledData(
  scopes?: string[],
): Promise<RestoreDataResponse> {
  return fetchJson<RestoreDataResponse>('/api/data/restore', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ scopes: scopes ?? [] }),
  });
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
