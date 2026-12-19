/**
 * 配方查询与速率推导测试：覆盖设备/模式过滤、激活输入及随机产出概率。
 */

import { describe, expect, it } from 'vitest';
import {
  buildRecipeIndex,
  cyclesPerMin,
  recipeOutcomeChance,
  recipeOutputViews,
  recipesConsuming,
  recipesForBuilding,
  recipesProducing,
} from '../src/domain/production/recipes';
import { makeRecipe } from './fixtures';

const smelt = makeRecipe('smelt', {
  buildings: ['furnace'],
  duration_secs: 4,
  inputs: [{ item: 'ore', amount: 2 }],
  outputs: [{ weight: 1, outputs: [{ item: 'ingot', amount: 1, primary: true }] }],
  activation_inputs: [{ item: 'fuel', per_min: 6 }],
});

const press = makeRecipe('press', {
  buildings: ['furnace'],
  building_mode: 'liquid',
  inputs: [{ item: 'ingot', amount: 1 }],
  outputs: [{ weight: 1, outputs: [{ item: 'plate', amount: 1, primary: true }] }],
});

describe('配方双向索引', () => {
  const index = buildRecipeIndex([smelt, press]);

  it('按 ID 查询命中全部配方', () => {
    expect(index.byId.get('smelt')).toBe(smelt);
    expect(index.all).toHaveLength(2);
  });

  it('按设备聚合候选配方', () => {
    expect(recipesForBuilding(index, 'furnace')).toEqual([smelt, press]);
    expect(recipesForBuilding(index, 'unknown')).toEqual([]);
  });

  it('按运行模式过滤候选配方，未声明模式的配方对所有模式生效', () => {
    expect(recipesForBuilding(index, 'furnace', 'liquid')).toEqual([smelt, press]);
    expect(recipesForBuilding(index, 'furnace', 'solid')).toEqual([smelt]);
  });

  it('产出与消耗都包含激活输入', () => {
    expect(recipesProducing(index, 'ingot')).toEqual([smelt]);
    expect(recipesConsuming(index, 'ingot')).toEqual([press]);
    expect(recipesConsuming(index, 'fuel')).toEqual([smelt]);
  });

  it('周期为 0 时不计算速率', () => {
    expect(cyclesPerMin(smelt)).toBe(15);
    expect(cyclesPerMin(makeRecipe('instant', { duration_secs: 0 }))).toBe(0);
  });

  it('随机产出结果按权重共享概率，确定性配方没有概率', () => {
    const split = makeRecipe('split', {
      outputs: [
        { weight: 1, outputs: [{ item: 'ash', amount: 1, primary: true }] },
        { weight: 3, outputs: [{ item: 'slag', amount: 1, primary: false }] },
      ],
    });
    expect(recipeOutcomeChance(split, 0)).toBe(0.25);
    expect(recipeOutcomeChance(split, 1)).toBe(0.75);
    expect(recipeOutcomeChance(smelt, 0)).toBeNull();
    expect(recipeOutputViews(split).map((output) => output.chance)).toEqual([
      0.25,
      0.75,
    ]);
  });
});
