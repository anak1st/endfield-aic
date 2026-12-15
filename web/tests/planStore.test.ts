/**
 * 配方分析工作台的各地区默认毕业目标测试。
 */

import { describe, expect, it } from 'vitest';
import { GRADUATION_PRESETS, usePlanStore } from '@/store/planStore';

describe('planStore 毕业预设', () => {
  it('四号谷地默认目标为全柑实罐头并可通过重置恢复', () => {
    expect(GRADUATION_PRESETS.valley_iv).toEqual([
      { item: 'battery_valley_hc', rate_per_min: 18 },
      { item: 'citrome_canned_a', rate_per_min: 18 },
      { item: 'citrome_canned', rate_per_min: 24 },
    ]);

    usePlanStore.getState().setRegion('valley_iv');
    usePlanStore.getState().addTarget('originium_ore');
    usePlanStore.getState().selectRecipe('carbon', 'refine_carbon_from_citrome');
    usePlanStore.getState().resetToGraduation();

    expect(usePlanStore.getState().region).toBe('valley_iv');
    expect(usePlanStore.getState().targets).toEqual(GRADUATION_PRESETS.valley_iv);
    expect(usePlanStore.getState().recipeOverrides).toEqual({});
  });
});
