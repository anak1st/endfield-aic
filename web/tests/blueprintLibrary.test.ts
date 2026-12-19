/**
 * 蓝图库纯函数筛选、标签汇总、搜索与排序单元测试。
 */

import { describe, expect, it } from 'vitest';
import {
  blueprintDisplayName,
  collectBlueprintTags,
  filterAndSortBlueprints,
} from '@/domain/view/blueprintLibrary';
import type { BlueprintSummary } from '@/domain/model/catalog';

function makeEntry(
  overrides: Partial<BlueprintSummary> = {},
): BlueprintSummary {
  return {
    source: 'builtin',
    id: 'wuling_city',
    width: 80,
    height: 80,
    building_count: 100,
    belt_segments: 50,
    pipe_segments: 10,
    valid: true,
    has_core_suggestion: false,
    ...overrides,
  };
}

const entries: BlueprintSummary[] = [
  makeEntry({
    source: 'user',
    id: 'my_battery',
    building_count: 42,
    info: { name: '自建电池模块', tags: ['武陵', '电池'] },
  }),
  makeEntry({
    source: 'builtin',
    id: 'valley_iv_hub',
    building_count: 180,
    has_core_suggestion: true,
    info: { name: '协议核心区', tags: ['四号谷地', '主基地', '高容电池'] },
  }),
  makeEntry({
    source: 'builtin',
    id: 'wuling_city',
    building_count: 260,
    info: { name: '武陵城核心', tags: ['武陵', '主基地'] },
  }),
  makeEntry({
    source: 'builtin',
    id: 'broken_bp',
    building_count: 0,
    valid: false,
    error: 'JSON 格式错误',
  }),
];

describe('blueprintLibrary 平铺来源与标签筛选', () => {
  it('按频次汇总所有不重复标签', () => {
    const tags = collectBlueprintTags(entries);
    expect(tags.slice(0, 2)).toEqual(['武陵', '主基地']);
    expect(tags).toContain('四号谷地');
    expect(tags).toContain('电池');
  });

  it('按来源筛选内置与用户蓝图', () => {
    const userOnly = filterAndSortBlueprints(entries, {
      source: 'user',
      tag: 'all',
      query: '',
      sort: 'default',
    });
    expect(userOnly.map((e) => e.id)).toEqual(['my_battery']);

    const builtinOnly = filterAndSortBlueprints(entries, {
      source: 'builtin',
      tag: 'all',
      query: '',
      sort: 'default',
    });
    expect(builtinOnly.length).toBe(3);
  });

  it('按标签（含地区标签）筛选蓝图', () => {
    const wulingTagged = filterAndSortBlueprints(entries, {
      source: 'all',
      tag: '武陵',
      query: '',
      sort: 'default',
    });
    expect(wulingTagged.map((e) => e.id)).toEqual(['my_battery', 'wuling_city']);
  });

  it('关键词命中名称、ID 与标签，并支持按规模与名称排序', () => {
    const bySize = filterAndSortBlueprints(entries, {
      source: 'all',
      tag: 'all',
      query: '电池',
      sort: 'size',
    });
    expect(bySize.map((e) => e.id)).toEqual(['valley_iv_hub', 'my_battery']);

    const byName = filterAndSortBlueprints(entries, {
      source: 'all',
      tag: '主基地',
      query: '',
      sort: 'name',
    });
    expect(byName.map(blueprintDisplayName)).toEqual(['武陵城核心', '协议核心区']);
  });
});
