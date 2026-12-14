import { describe, expect, it } from 'vitest';
import { filterBuildings, filterItems, matchesQuery, pickActive } from '../src/domain/gallery';
import { makeBuilding, makeItem } from './fixtures';

const smelter = makeBuilding('smelter', {
  name: '精炼炉',
  category: 'basic_production',
});
const belt = makeBuilding('belt', { name: '传送带', category: 'logistics' });
const ore = makeItem('ore', { name: '源矿', category: 'natural_resource' });
const part = makeItem('part', { name: '零件', category: 'industrial_product' });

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
