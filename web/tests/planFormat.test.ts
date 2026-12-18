/**
 * 配方分析结果展示格式测试：覆盖数值精度、满载带管折算与无效输入。
 */

import { describe, expect, it } from 'vitest';
import {
  formatLogisticsLines,
  formatQuantity,
} from '../src/pages/plan/analysis/format';

describe('配方分析展示格式化', () => {
  it('整数直接展示，小数按大小保留一到两位', () => {
    expect(formatQuantity(60)).toBe('60');
    expect(formatQuantity(0.5)).toBe('0.50');
    expect(formatQuantity(12.345)).toBe('12.3');
  });

  it('按物态折算等效满载带 / 管数', () => {
    expect(formatLogisticsLines(60, 'solid')).toBe('2 带');
    expect(formatLogisticsLines(60, 'liquid')).toBe('0.50 管');
    expect(formatLogisticsLines(60, 'gas')).toBe('0.50 管');
    expect(formatLogisticsLines(0, 'solid')).toBeNull();
    expect(formatLogisticsLines(30, null)).toBeNull();
  });
});
