import { describe, expect, it } from 'vitest';
import {
  blueprintDisplayName,
  filterAndSortBlueprintRegions,
} from '../src/domain/blueprintLibrary';
import type {
  BlueprintBaseSummary,
  BlueprintRegionSummary,
} from '../src/domain/types';

function makeBlueprintBase(
  zone: string,
  overrides: Partial<BlueprintBaseSummary> = {},
): BlueprintBaseSummary {
  return {
    zone,
    zone_name: zone,
    base_name: zone,
    width: 40,
    height: 40,
    building_count: 10,
    belt_segments: 20,
    pipe_segments: 0,
    valid: true,
    source: 'builtin',
    ...overrides,
  };
}

function makeRegion(
  region: string,
  name: string,
  bases: BlueprintBaseSummary[],
  overrides: Partial<BlueprintRegionSummary> = {},
): BlueprintRegionSummary {
  return {
    region,
    name,
    supports_pipes: true,
    bases,
    valid: true,
    error_count: 0,
    warning_count: 0,
    ...overrides,
  };
}

const wulingHub = makeBlueprintBase('wuling_hub', {
  base_name: '武陵主城',
  building_count: 85,
  info: {
    name: '高容电池产线',
    description: '稳定供应高容武陵电池',
    tags: ['毕业', '电池'],
  },
});

const wulingOutpost = makeBlueprintBase('wuling_outpost', {
  base_name: '息壤副区',
  building_count: 24,
  source: 'user',
  info: { name: '自建息壤副区' },
});

const valleyHub = makeBlueprintBase('valley_hub', {
  base_name: '枢纽区',
  building_count: 42,
});

const regions: BlueprintRegionSummary[] = [
  makeRegion('valley_iv', '四号谷地', [valleyHub], { supports_pipes: false }),
  makeRegion('wuling', '武陵', [wulingOutpost, wulingHub]),
];

describe('蓝图库筛选与排序', () => {
  it('优先展示蓝图元信息名称，缺失时回退基地名', () => {
    expect(blueprintDisplayName(wulingHub)).toBe('高容电池产线');
    expect(blueprintDisplayName(valleyHub)).toBe('枢纽区');
  });

  it('按来源与地区组合筛选', () => {
    const userOnly = filterAndSortBlueprintRegions(regions, {
      source: 'user',
      regionId: 'all',
      query: '',
      sort: 'default',
    });
    expect(userOnly).toHaveLength(1);
    expect(userOnly[0].region).toBe('wuling');
    expect(userOnly[0].bases.map((b) => b.zone)).toEqual(['wuling_outpost']);

    const valleyOnly = filterAndSortBlueprintRegions(regions, {
      source: 'all',
      regionId: 'valley_iv',
      query: '',
      sort: 'default',
    });
    expect(valleyOnly.map((r) => r.region)).toEqual(['valley_iv']);
  });

  it('关键词可匹配名称、标签、简介、区域标识与地区名', () => {
    const byTag = filterAndSortBlueprintRegions(regions, {
      source: 'all',
      regionId: 'all',
      query: '毕业',
      sort: 'default',
    });
    expect(byTag[0].bases.map((b) => b.zone)).toEqual(['wuling_hub']);

    const byRegionName = filterAndSortBlueprintRegions(regions, {
      source: 'all',
      regionId: 'all',
      query: '四号谷地',
      sort: 'default',
    });
    expect(byRegionName[0].bases.map((b) => b.zone)).toEqual(['valley_hub']);

    const byZoneId = filterAndSortBlueprintRegions(regions, {
      source: 'all',
      regionId: 'all',
      query: 'OUTPOST',
      sort: 'default',
    });
    expect(byZoneId[0].bases.map((b) => b.zone)).toEqual(['wuling_outpost']);
  });

  it('支持默认顺序、按名称与按建筑规模排序', () => {
    const defaultOrder = filterAndSortBlueprintRegions(regions, {
      source: 'all',
      regionId: 'wuling',
      query: '',
      sort: 'default',
    });
    expect(defaultOrder[0].bases.map((b) => b.zone)).toEqual([
      'wuling_outpost',
      'wuling_hub',
    ]);

    const bySize = filterAndSortBlueprintRegions(regions, {
      source: 'all',
      regionId: 'wuling',
      query: '',
      sort: 'size',
    });
    expect(bySize[0].bases.map((b) => b.zone)).toEqual([
      'wuling_hub',
      'wuling_outpost',
    ]);

    const byName = filterAndSortBlueprintRegions(regions, {
      source: 'all',
      regionId: 'wuling',
      query: '',
      sort: 'name',
    });
    expect(byName[0].bases.map((b) => b.zone)).toEqual([
      'wuling_hub',
      'wuling_outpost',
    ]);
  });

  it('损坏地区在非搜索且非用户筛选下保留错误卡片，搜索时隐藏', () => {
    const broken = makeRegion('broken', '异常区', [], {
      valid: false,
      error_count: 1,
      error: '读取失败',
    });

    const visible = filterAndSortBlueprintRegions([broken], {
      source: 'all',
      regionId: 'all',
      query: '',
      sort: 'default',
    });
    expect(visible).toHaveLength(1);

    const hiddenOnQuery = filterAndSortBlueprintRegions([broken], {
      source: 'all',
      regionId: 'all',
      query: '电池',
      sort: 'default',
    });
    expect(hiddenOnQuery).toHaveLength(0);

    const hiddenOnUser = filterAndSortBlueprintRegions([broken], {
      source: 'user',
      regionId: 'all',
      query: '',
      sort: 'default',
    });
    expect(hiddenOnUser).toHaveLength(0);
  });
});
