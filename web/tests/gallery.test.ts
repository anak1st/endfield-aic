/**
 * 图鉴与配方浏览筛选测试：覆盖分类、关键词、组合条件及选中项收敛。
 */

import { describe, expect, it } from 'vitest';
import {
  filterBuildings,
  filterItems,
  filterRecipes,
  matchesQuery,
  pickActive,
} from '../src/domain/view/gallery';
import { makeBuilding, makeItem, makeRecipe } from './fixtures';

const smelter = makeBuilding('smelter', {
  name: '精炼炉',
  category: 'basic_production',
});
const belt = makeBuilding('belt', { name: '传送带', category: 'logistics' });
const thermal = makeBuilding('thermal_bank', {
  name: '热能池',
  category: 'power',
});
const ore = makeItem('ore', { name: '源矿', category: 'natural_resource' });
const part = makeItem('part', { name: '零件', category: 'industrial_product' });
const battery = makeItem('battery', {
  name: '高容电池',
  category: 'functional_item',
});

const smeltRecipe = makeRecipe('smelt_part', {
  name: '零件精炼',
  kind: 'crafting',
  buildings: ['smelter'],
  inputs: [{ item: 'ore', amount: 2 }],
  outputs: [{ weight: 1, outputs: [{ item: 'part', amount: 1, primary: true }] }],
});
const powerRecipe = makeRecipe('burn_battery', {
  name: '电池发电',
  kind: { power_generation: { power_w: 1600 } },
  buildings: ['thermal_bank'],
  inputs: [{ item: 'battery', amount: 1 }],
  outputs: [],
});

const itemMap = new Map([ore, part, battery].map((item) => [item.id, item]));
const buildingMap = new Map(
  [smelter, belt, thermal].map((building) => [building.id, building]),
);

describe('素材图鉴筛选', () => {
  it('分类为 all 时不过滤', () => {
    expect(filterBuildings([smelter, belt], 'all', '')).toHaveLength(2);
  });

  it('按分类过滤建筑', () => {
    expect(filterBuildings([smelter, belt], 'logistics', '')).toEqual([belt]);
  });

  it('关键词同时匹配中文名与内部 ID，且忽略大小写', () => {
    expect(matchesQuery(smelter, '精炼')).toBe(true);
    expect(matchesQuery(smelter, 'SMELT')).toBe(true);
    expect(matchesQuery(smelter, '传送带')).toBe(false);
    expect(matchesQuery(smelter, '  ')).toBe(true);
  });

  it('分类与关键词同时生效', () => {
    expect(filterItems([ore, part], 'industrial_product', '零')).toEqual([part]);
    expect(filterItems([ore, part], 'industrial_product', '源')).toEqual([]);
  });

  it('配方支持按大类、设备以及关联物品/设备关键词筛选', () => {
    const all = [smeltRecipe, powerRecipe];
    expect(
      filterRecipes(all, 'power_generation', 'all', '', itemMap, buildingMap),
    ).toEqual([powerRecipe]);
    expect(
      filterRecipes(all, 'all', 'smelter', '', itemMap, buildingMap),
    ).toEqual([smeltRecipe]);
    expect(
      filterRecipes(all, 'all', 'all', '源矿', itemMap, buildingMap),
    ).toEqual([smeltRecipe]);
    expect(
      filterRecipes(all, 'all', 'all', '热能池', itemMap, buildingMap),
    ).toEqual([powerRecipe]);
    expect(
      filterRecipes(all, 'crafting', 'thermal_bank', '', itemMap, buildingMap),
    ).toEqual([]);
  });
});

describe('当前选中项', () => {
  it('选中项存在时保持选中', () => {
    expect(pickActive([smelter, belt], 'belt')).toBe(belt);
  });

  it('未选中或选中项不在当前筛选结果中时返回 null（不默认选首项）', () => {
    expect(pickActive([smelter, belt], null)).toBeNull();
    expect(pickActive([smelter, belt], 'missing')).toBeNull();
  });

  it('空列表返回 null', () => {
    expect(pickActive([], 'belt')).toBeNull();
  });
});
