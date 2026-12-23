/**
 * 传送带与高架管道正交路径规划纯逻辑测试：覆盖折线拐点、端口自动对齐、单格铺设与高度区间跨层校验。
 */

import { describe, expect, it } from 'vitest';
import { BUILDING_MAP, REGION_MAP } from '../src/domain/catalog/data';
import { resolveBaseLayout } from '../src/domain/layout/geometry';
import {
  buildOrthogonalPoints,
  planOrthogonalPath,
} from '../src/domain/layout/pathPlanner';

describe('正交路径推导与碰撞校验', () => {
  const wuling = REGION_MAP.get('wuling')!;
  const wulingCity = wuling.bases[0];

  it('按弯折模式生成压缩正交拐点，并在同一直线时省略多余拐点', () => {
    expect(buildOrthogonalPoints([2, 2], [2, 2], 'horizontal_first')).toEqual([
      [2, 2],
    ]);
    expect(buildOrthogonalPoints([2, 2], [6, 2], 'vertical_first')).toEqual([
      [2, 2],
      [6, 2],
    ]);
    expect(buildOrthogonalPoints([2, 2], [6, 5], 'horizontal_first')).toEqual([
      [2, 2],
      [6, 2],
      [6, 5],
    ]);
    expect(buildOrthogonalPoints([2, 2], [6, 5], 'vertical_first')).toEqual([
      [2, 2],
      [2, 5],
      [6, 5],
    ]);
  });

  it('自动对齐相邻建筑的输出口与输入口朝向', () => {
    // 在 (5,5) 放一台 3x3 精炼炉（rot=0），在其输出口正前方起步、侧向拐弯，验证 dirIn 自动吸附建筑输出口
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [{ kind: 'refining_unit', pos: [5, 5], rot: 0 }],
      },
      BUILDING_MAP,
    );
    const furnace = layout.buildings[0];
    const outPort = furnace.ports.find(
      (p) => p.kind === 'belt' && p.flow === 'output',
    )!;
    // 取输出口正外侧一格作为起点，沿垂直于输出口的方向拉线
    const start: [number, number] =
      outPort.dir === 'south'
        ? [outPort.x, outPort.y + 1]
        : outPort.dir === 'north'
          ? [outPort.x, outPort.y - 1]
          : outPort.dir === 'east'
            ? [outPort.x + 1, outPort.y]
            : [outPort.x - 1, outPort.y];
    const end: [number, number] =
      outPort.dir === 'south' || outPort.dir === 'north'
        ? [start[0] + 3, start[1]]
        : [start[0], start[1] + 3];

    const planned = planOrthogonalPath({
      layout,
      channel: 'belt',
      start,
      end,
      bend: 'horizontal_first',
    });
    expect(planned.ok).toBe(true);
    // 起点应该自动面向精炼炉输出口（即 outPort.dir 的反方向）
    const expectedIn =
      outPort.dir === 'south'
        ? 'north'
        : outPort.dir === 'north'
          ? 'south'
          : outPort.dir === 'east'
            ? 'west'
            : 'east';
    expect(planned.dirIn).toBe(expectedIn);
  });

  it('高架管道可跨越地面传送带，但会被地面生产建筑拦截；传送带会被已有传送带拦截', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [{ kind: 'refining_unit', pos: [12, 10], rot: 0 }],
        belts: [{ in: 'north', out: 'south', pts: [[8, 8], [8, 14]] }],
      },
      BUILDING_MAP,
    );

    // 高架管道横向跨越 (8,10) 处地面传送带 → 合法
    const pipeOverBelt = planOrthogonalPath({
      layout,
      channel: 'pipe',
      start: [6, 10],
      end: [10, 10],
      bend: 'horizontal_first',
    });
    expect(pipeOverBelt.ok).toBe(true);
    expect(pipeOverBelt.conflictCells).toEqual([]);

    // 高架管道穿过 (12,10) 的精炼炉 → 碰撞拦截并标红冲突格
    const pipeHitFurnace = planOrthogonalPath({
      layout,
      channel: 'pipe',
      start: [10, 11],
      end: [15, 11],
      bend: 'horizontal_first',
    });
    expect(pipeHitFurnace.ok).toBe(false);
    expect(pipeHitFurnace.conflictCells).toEqual([
      [12, 11],
      [13, 11],
      [14, 11],
    ]);

    // 地面传送带横向撞上已有传送带 (8,10) → 碰撞拦截
    const beltHitBelt = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [6, 10],
      end: [10, 10],
      bend: 'horizontal_first',
    });
    expect(beltHitBelt.ok).toBe(false);
    expect(beltHitBelt.conflictCells).toEqual([[8, 10]]);
  });

  it('支持单格铺设并遵循默认朝向或自动连接两段已有路径', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [],
        belts: [
          { in: 'west', out: 'east', pts: [[4, 5], [5, 5]] },
          { in: 'west', out: 'east', pts: [[7, 5], [8, 5]] },
        ],
      },
      BUILDING_MAP,
    );

    // 填补中间缺口 (6,5) 自动推导 west -> east
    const bridgeGap = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [6, 5],
      end: [6, 5],
      bend: 'horizontal_first',
      singleCellOut: 'south',
    });
    expect(bridgeGap.ok).toBe(true);
    expect(bridgeGap.dirIn).toBe('west');
    expect(bridgeGap.dirOut).toBe('east');

    // 空地单格按 singleCellOut 方向直通
    const openSingle = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [20, 20],
      end: [20, 20],
      bend: 'horizontal_first',
      singleCellOut: 'south',
    });
    expect(openSingle.ok).toBe(true);
    expect(openSingle.dirIn).toBe('north');
    expect(openSingle.dirOut).toBe('south');
  });
});
