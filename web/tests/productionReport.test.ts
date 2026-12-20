/**
 * 生产报表纯展示派生：三档历史序列选择与图表范围跨度。
 */

import { describe, expect, it } from 'vitest';
import type { ProductionItemReport } from '@/domain/model/game';
import {
  PRODUCTION_REPORT_RANGES,
  formatRatePerMin,
  productionRangeDef,
  productionSeriesFor,
} from '@/domain/game/productionReport';

function itemReport(): ProductionItemReport {
  const empty = {
    end_ticks: [],
    produced_per_min: [],
    consumed_per_min: [],
  };
  return {
    item: 'steel',
    actual: { produced_per_min: 30, consumed_per_min: 12 },
    theoretical: { produced_per_min: 30, consumed_per_min: 15 },
    series_60m: {
      end_ticks: [120, 240],
      produced_per_min: [12, 30],
      consumed_per_min: [12, 30],
    },
    series_24h: empty,
    series_7d: empty,
  };
}

describe('生产报表展示派生', () => {
  it('按三档范围选择对应历史序列并保持展示元数据一致', () => {
    expect(PRODUCTION_REPORT_RANGES.map((range) => range.label)).toEqual([
      '60 分钟',
      '24 小时',
      '7 天',
    ]);
    expect(productionRangeDef('24h').spanTicks).toBe(24 * 60 * 60 * 2);

    const row = itemReport();
    expect(productionSeriesFor(row, '60m').produced_per_min).toEqual([12, 30]);
    expect(productionSeriesFor(row, '24h')).toEqual(row.series_24h);
    expect(productionSeriesFor(row, '7d')).toEqual(row.series_7d);
  });

  it('速率最多保留两位小数并去掉无意义的尾随零', () => {
    expect(formatRatePerMin(0)).toBe('0');
    expect(formatRatePerMin(12)).toBe('12');
    expect(formatRatePerMin(553.2)).toBe('553.2');
    expect(formatRatePerMin(1.234)).toBe('1.23');
  });
});
