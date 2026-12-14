/**
 * 配方分析表的页签与可选列配置。
 */

export type AnalysisTab = 'summary' | 'tree' | 'bom' | 'resources';

/** 可由用户主动开关的可选列键。 */
export type OptionalColumnKey =
  | 'summary_logistics'
  | 'summary_utilization'
  | 'summary_power'
  | 'tree_logistics'
  | 'bom_exact'
  | 'bom_limit';

export interface OptionalColumnDef {
  key: OptionalColumnKey;
  label: string;
}

/** 各子表支持主动显隐的可选列清单。 */
export const TAB_OPTIONAL_COLUMNS: Record<AnalysisTab, OptionalColumnDef[]> = {
  summary: [
    { key: 'summary_logistics', label: '带 / 管' },
    { key: 'summary_utilization', label: '满载率' },
    { key: 'summary_power', label: '耗电 (W)' },
  ],
  tree: [{ key: 'tree_logistics', label: '带 / 管' }],
  bom: [
    { key: 'bom_exact', label: '理论台数' },
    { key: 'bom_limit', label: '地区上限' },
  ],
  resources: [],
};

/** 默认开启的可选列（配方汇总表默认隐藏满载率与耗电，保持主表紧凑聚焦）。 */
export const DEFAULT_VISIBLE_COLUMNS: Record<OptionalColumnKey, boolean> = {
  summary_logistics: true,
  summary_utilization: false,
  summary_power: false,
  tree_logistics: true,
  bom_exact: true,
  bom_limit: true,
};
