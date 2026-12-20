/**
 * 生产报表的纯展示派生：三档历史曲线选择与速率格式化。
 */

import type {
  ProductionItemReport,
  ProductionSeries,
} from '@/domain/model/game';

/** 历史曲线三档时间范围标识。 */
export type ProductionRangeKey = '60m' | '24h' | '7d';

/** 一档历史曲线的展示元数据。 */
export interface ProductionRangeDef {
  key: ProductionRangeKey;
  /** 范围按钮标题。 */
  label: string;
  /** 当前档位覆盖的模拟时长（拍）。 */
  spanTicks: number;
}

/** 三档历史曲线，顺序与游戏文档的 60 分钟 / 24 小时 / 7 天一致。 */
export const PRODUCTION_REPORT_RANGES: readonly ProductionRangeDef[] = [
  { key: '60m', label: '60 分钟', spanTicks: 60 * 60 * 2 },
  { key: '24h', label: '24 小时', spanTicks: 24 * 60 * 60 * 2 },
  { key: '7d', label: '7 天', spanTicks: 7 * 24 * 60 * 60 * 2 },
] as const;

/** 按标识取回一档历史曲线元数据。 */
export function productionRangeDef(key: ProductionRangeKey): ProductionRangeDef {
  return (
    PRODUCTION_REPORT_RANGES.find((range) => range.key === key) ??
    PRODUCTION_REPORT_RANGES[0]
  );
}

/** 读取一个物品在指定范围下的历史序列。 */
export function productionSeriesFor(
  item: ProductionItemReport,
  range: ProductionRangeKey,
): ProductionSeries {
  switch (range) {
    case '60m':
      return item.series_60m;
    case '24h':
      return item.series_24h;
    case '7d':
      return item.series_7d;
  }
}

/** 格式化每分钟件数：整数原样显示，小数最多保留两位。 */
export function formatRatePerMin(value: number): string {
  if (!Number.isFinite(value)) return '0';
  if (Number.isInteger(value)) return String(value);
  return value.toFixed(2).replace(/\.?0+$/, '');
}
