/**
 * 配方分析工作台的毕业目标重置行为测试。
 */

import { describe, expect, it } from 'vitest';
import { usePlanStore } from '@/store/planStore';

describe('planStore 重置毕业目标', () => {
  it('重置恢复当前地区的初始目标并清除手工新增和配方覆写', () => {
    usePlanStore.getState().setRegion('valley_iv');
    const initialTargets = usePlanStore
      .getState()
      .targets.map((target) => ({ ...target }));
    usePlanStore.getState().addTarget('originium_ore');
    usePlanStore.getState().selectRecipe('carbon', 'refine_carbon_from_citrome');
    usePlanStore.getState().resetToGraduation();

    expect(usePlanStore.getState().region).toBe('valley_iv');
    expect(usePlanStore.getState().targets).toEqual(initialTargets);
    expect(usePlanStore.getState().recipeOverrides).toEqual({});
  });
});
