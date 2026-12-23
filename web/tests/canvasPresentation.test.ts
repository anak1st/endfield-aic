/**
 * 画布可见对象枚举与颜色混合测试：覆盖图层筛选、覆盖格排除及透明度合成。
 */

import { describe, expect, it } from 'vitest';
import type { ResolvedBaseLayout } from '../src/domain/layout/geometry';
import { gridToScreen, panCamera } from '../src/engine/camera';
import {
  averageSampledColor,
  mixColorWithBlack,
  mixColorWithWhite,
} from '../src/domain/view/itemColor';
import { itemExcludedCells } from '../src/domain/view/itemDisplay';
import { hitTestCandidates, hitTestCell } from '../src/engine/interaction';

function cellLayer(index: number): Int32Array {
  return Int32Array.of(index);
}

function candidateLayout(overrides: {
  ground?: Int32Array;
  belt?: Int32Array;
  pipeFit?: Int32Array;
  pipeSeg?: Int32Array;
  formation?: Int32Array;
  buildings?: ResolvedBaseLayout['buildings'];
}): ResolvedBaseLayout {
  const empty = () => Int32Array.of(-1);
  return {
    width: 1,
    height: 1,
    groundBuildingAt: overrides.ground ?? empty(),
    groundBeltAt: overrides.belt ?? empty(),
    pipeFittingAt: overrides.pipeFit ?? empty(),
    pipeSegmentAt: overrides.pipeSeg ?? empty(),
    formationAt: overrides.formation ?? empty(),
    buildings: overrides.buildings ?? [],
  } as unknown as ResolvedBaseLayout;
}

describe('同格多对象命中测试', () => {
  it('同时列出高架层与地面层的可见对象', () => {
    const layout = candidateLayout({
      ground: cellLayer(2),
      belt: cellLayer(4),
      pipeSeg: cellLayer(3),
    });
    const hit = hitTestCandidates(layout, {
      ground: true,
      pipe: true,
      ports: false,
      power: false,
      gas: true,
      formation: true,
      pipeFocus: false,
    }, 0, 0);
    expect(hit).toEqual([
      { type: 'pipe', index: 3, cell: [0, 0] },
      { type: 'building', index: 2 },
      { type: 'belt', index: 4, cell: [0, 0] },
    ]);
  });

  it('只返回当前可见图层的对象并排除重复格越界', () => {
    const layout = candidateLayout({
      ground: cellLayer(2),
      pipeSeg: cellLayer(3),
    });
    const layers = {
      ground: true,
      pipe: false,
      ports: false,
      power: false,
      gas: true,
      formation: true,
      pipeFocus: false,
    };
    expect(hitTestCandidates(layout, layers, 0, 0)).toEqual([
      { type: 'building', index: 2 },
    ]);
    expect(hitTestCandidates(layout, layers, -1, 0)).toEqual([]);
  });

  it('阵列为可见图层时与传送带同格列出候选，隐藏阵列区图层时不参与命中', () => {
    const layout = candidateLayout({
      belt: cellLayer(4),
      formation: cellLayer(1),
    });
    const layers = {
      ground: true,
      pipe: false,
      ports: false,
      power: false,
      gas: true,
      formation: true,
      pipeFocus: false,
    };
    expect(hitTestCandidates(layout, layers, 0, 0)).toEqual([
      { type: 'belt', index: 4, cell: [0, 0] },
      { type: 'formation', index: 1 },
    ]);
    expect(
      hitTestCandidates(layout, { ...layers, formation: false }, 0, 0),
    ).toEqual([{ type: 'belt', index: 4, cell: [0, 0] }]);
  });

  it('暗管端点随管道图层显隐，不被地面图层单独显示或命中', () => {
    const conduit = {
      def: {
        role: { conduit: { flow: 'inlet' } },
        height_range: { min: 1, max: 3 },
      },
    } as unknown as ResolvedBaseLayout['buildings'][number];
    const layout = candidateLayout({
      ground: cellLayer(0),
      buildings: [conduit],
    });
    const groundOnly = {
      ground: true,
      pipe: false,
      ports: false,
      power: false,
      gas: true,
      formation: true,
      pipeFocus: false,
    };
    expect(hitTestCell(layout, groundOnly, 0, 0)).toBeNull();
    expect(hitTestCandidates(layout, groundOnly, 0, 0)).toEqual([]);

    const pipeOnly = { ...groundOnly, ground: false, pipe: true };
    expect(hitTestCell(layout, pipeOnly, 0, 0)).toEqual({
      type: 'building',
      index: 0,
    });
    expect(hitTestCandidates(layout, pipeOnly, 0, 0)).toEqual([
      { type: 'building', index: 0 },
    ]);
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

describe('旋转视角下的屏幕平移方向一致性', () => {
  it('在 0°/90°/180°/270° 视角下，向上/向右平移的屏幕投影位移方向始终一致', () => {
    const rect = { left: 0, top: 0, width: 800, height: 600 } as DOMRect;
    for (const rotation of [0, 90, 180, 270]) {
      const base = { centerX: 400, centerY: 400, scale: 1.5, rotation };
      const [x0, y0] = gridToScreen(10, 10, rect, base);

      // 模拟按 W（画面向下移动 60px，视角向上看）
      const afterW = panCamera(base, 0, 60);
      const [xw, yw] = gridToScreen(10, 10, rect, afterW);
      expect(xw - x0).toBeCloseTo(0, 4);
      expect(yw - y0).toBeCloseTo(60, 4);

      // 模拟按 D（画面向左移动 60px，视角向右看）
      const afterD = panCamera(base, -60, 0);
      const [xd, yd] = gridToScreen(10, 10, rect, afterD);
      expect(xd - x0).toBeCloseTo(-60, 4);
      expect(yd - y0).toBeCloseTo(0, 4);
    }
  });
});
