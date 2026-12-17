import { describe, expect, it } from 'vitest';
import type { ResolvedBaseLayout } from '../src/domain/geometry';
import {
  averageSampledColor,
  mixColorWithBlack,
  mixColorWithWhite,
} from '../src/domain/itemColor';
import {
  beltFlowDirections,
  itemExcludedCells,
} from '../src/domain/itemDisplay';
import { hitTestCandidates } from '../src/engine/interaction';

function filled(values: Partial<Record<'ground' | 'belt' | 'pipeFit' | 'pipeSeg', number>>): Int32Array {
  const arr = new Int32Array(1);
  arr.fill(-1);
  if (values.ground !== undefined) arr[0] = values.ground;
  if (values.belt !== undefined) arr[0] = values.belt;
  if (values.pipeFit !== undefined) arr[0] = values.pipeFit;
  if (values.pipeSeg !== undefined) arr[0] = values.pipeSeg;
  return arr;
}

function candidateLayout(overrides: {
  ground?: Int32Array;
  belt?: Int32Array;
  pipeFit?: Int32Array;
  pipeSeg?: Int32Array;
}): ResolvedBaseLayout {
  const empty = filled({});
  return {
    width: 1,
    height: 1,
    groundBuildingAt: overrides.ground ?? empty,
    groundBeltAt: overrides.belt ?? empty,
    pipeFittingAt: overrides.pipeFit ?? empty,
    pipeSegmentAt: overrides.pipeSeg ?? empty,
  } as unknown as ResolvedBaseLayout;
}

describe('同格多对象命中测试', () => {
  it('同时列出高架层与地面层的可见对象', () => {
    const layout = candidateLayout({
      ground: filled({ ground: 2 }),
      belt: filled({ belt: 4 }),
      pipeSeg: filled({ pipeSeg: 3 }),
    });
    const hit = hitTestCandidates(layout, {
      ground: true,
      pipe: true,
      ports: false,
      power: false,
      gas: true,
      projection: true,
      pipeFocus: false,
    }, 0, 0);
    expect(hit).toEqual([
      { type: 'pipe', index: 3 },
      { type: 'building', index: 2 },
      { type: 'belt', index: 4 },
    ]);
  });

  it('只返回当前可见图层的对象并排除重复格越界', () => {
    const layout = candidateLayout({
      ground: filled({ ground: 2 }),
      pipeSeg: filled({ pipeSeg: 3 }),
    });
    const layers = {
      ground: true,
      pipe: false,
      ports: false,
      power: false,
      gas: true,
      projection: true,
      pipeFocus: false,
    };
    expect(hitTestCandidates(layout, layers, 0, 0)).toEqual([
      { type: 'building', index: 2 },
    ]);
    expect(hitTestCandidates(layout, layers, -1, 0)).toEqual([]);
  });
});

describe('传送带物品显示辅助', () => {
  it('排除四组物流组件覆盖格与传送带路径，但不排除其他对象格', () => {
    const layout = {
      buildings: [
        { x: 2, y: 3, width: 1, height: 1, logisticsKind: 'splitter' },
        { x: 5, y: 2, width: 2, height: 1, logisticsKind: 'converger' },
        { x: 0, y: 0, width: 1, height: 1, logisticsKind: 'connector' },
        { x: 1, y: 1, width: 1, height: 1, logisticsKind: 'admission' },
        { x: 3, y: 1, width: 1, height: 1, logisticsKind: 'path' },
        { x: 2, y: 1, width: 2, height: 2, logisticsKind: null },
      ],
      belts: [],
    } as unknown as ResolvedBaseLayout;
    expect([...itemExcludedCells(layout)].sort()).toEqual([
      '0,0',
      '1,1',
      '2,3',
      '5,2',
      '6,2',
    ]);
  });

  it('按传送带出料方向建立格映射且首段优先', () => {
    const layout = {
      belts: [
        {
          cells: [
            { x: 0, y: 0, dirOut: 'east' },
            { x: 1, y: 0, dirOut: 'east' },
          ],
        },
        {
          cells: [
            { x: 1, y: 0, dirOut: 'south' },
            { x: 1, y: 1, dirOut: 'south' },
          ],
        },
      ],
    } as unknown as ResolvedBaseLayout;
    const directions = beltFlowDirections(layout);
    expect(directions.get('0,0')).toBe('east');
    expect(directions.get('1,0')).toBe('east');
    expect(directions.get('1,1')).toBe('south');
  });
});

describe('物品图标采样色', () => {
  it('按 alpha 加权平均并忽略近乎透明的像素', () => {
    const pixels = [
      255, 0, 0, 255,
      0, 0, 255, 0,
      0, 0, 0, 32,
    ];
    expect(averageSampledColor(pixels)).toBe(0xff0000);
  });

  it('没有不透明像素时返回 null', () => {
    expect(averageSampledColor([10, 20, 30, 0, 255, 255, 255, 40])).toBeNull();
  });

  it('基础色与白色等量混合后保留色相', () => {
    expect(mixColorWithWhite(0x000000, 0.5)).toBe(0x808080);
    expect(mixColorWithWhite(0xff0000, 0.5)).toBe(0xff8080);
    expect(mixColorWithWhite(0x0000ff, 0.5)).toBe(0x8080ff);
  });

  it('描边色为黑色与基础色等量叠加，保留暗色相', () => {
    expect(mixColorWithBlack(0xffffff, 0.5)).toBe(0x808080);
    expect(mixColorWithBlack(0xff0000, 0.5)).toBe(0x800000);
  });
});
