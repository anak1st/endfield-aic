/**
 * 设备配置输入测试：空值表示功能未启用。
 */

import { describe, expect, it } from 'vitest';
import { parseOptionalNumberInput } from '../src/domain/view/deviceConfig';

describe('设备配置数值输入', () => {
  it('清空或只有空白时返回 undefined', () => {
    expect(parseOptionalNumberInput('')).toBeUndefined();
    expect(parseOptionalNumberInput('   ')).toBeUndefined();
  });

  it('有值时返回数值，非法文本回到 undefined', () => {
    expect(parseOptionalNumberInput('60')).toBe(60);
    expect(parseOptionalNumberInput('12.5')).toBe(12.5);
    expect(parseOptionalNumberInput('not-a-number')).toBeUndefined();
  });
});
