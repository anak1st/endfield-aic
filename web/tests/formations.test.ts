import { describe, expect, it } from 'vitest';
import { activeFormationRecipes } from '../src/domain/formations';

const rect = [1, 2, 5, 5] as const;
const cell = (
  item_id: string,
  x = 2,
  y = 3,
  channel: 'belt' | 'pipe' = 'belt',
) => ({ channel, x, y, item_id, cooldown: 0 });

describe('阵列当前配方', () => {
  it('按区域内物品与设备实际相位选择对应配方', () => {
    expect(
      activeFormationRecipes(rect, { phase: 'light', layers: 1 }, [
        cell('xiranite'),
      ]).map((recipe) => recipe.id),
    ).toEqual(['form_luminarite_t1']);
    expect(
      activeFormationRecipes(rect, { phase: 'dark', layers: 2 }, [
        cell('cuprium'),
      ]).map((recipe) => recipe.id),
    ).toEqual(['form_cuprium_turbid_t2']);
    expect(
      activeFormationRecipes(rect, { phase: 'equilibrium', layers: 1 }, [
        cell('xiranite'),
        cell('cuprium', 3, 4),
      ])
        .map((recipe) => recipe.id)
        .sort(),
    ).toEqual(['form_equiranite_t1', 'form_equprium_t1']);
  });

  it('未运行、区域外物品、管道物品与产物不触发当前配方', () => {
    expect(
      activeFormationRecipes(rect, null, [cell('xiranite')]),
    ).toEqual([]);
    expect(
      activeFormationRecipes(rect, { phase: 'light', layers: 1 }, [
        cell('xiranite', 7, 3),
        cell('xiranite', 2, 3, 'pipe'),
        cell('luminarite'),
      ]),
    ).toEqual([]);
  });
});
