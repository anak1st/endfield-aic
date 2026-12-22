/**
 * 随包内置数据管理与应用级本地配置类型定义（镜像 `aic-server` 系统接口）。
 */

export interface BundledScopeStatus {
  id: string;
  name: string;
  description: string;
  available: boolean;
  file_count: number;
}

export interface BundledDataStatus {
  has_bundled_source: boolean;
  scopes: BundledScopeStatus[];
}

export interface RestoreDataResponse {
  restored_scopes: string[];
  files_written: number;
  direct_source?: boolean;
}

/** 应用级本地配置（后端保存在 `<data_dir>/config.json`）。 */
export interface AppConfig {
  render_fps: number;
}
