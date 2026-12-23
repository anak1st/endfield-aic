/**
 * 传送带与高架管道正交路径规划纯逻辑测试：
 * 覆盖设备端口起止、路径开放端点起止、空地不侧向乱猜、十字交叉自动桥接与管道支架地面冲突。
 */

import { describe, expect, it } from 'vitest';
import { BUILDING_MAP, REGION_MAP } from '../src/domain/catalog/data';
import {
  directionDelta,
  oppositeDirection,
  resolveBaseLayout,
} from '../src/domain/layout/geometry';
import {
  buildOrthogonalPoints,
  checkPathCell,
  planOrthogonalPath,
} from '../src/domain/layout/pathPlanner';

describe('正交路径推导、接口起止与自动桥接', () => {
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

  it('支持直接从设备输出口格开始并在目标设备输入口格结束', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [
          { kind: 'refining_unit', pos: [5, 5], rot: 0 },
          { kind: 'shredding_unit', pos: [5, 12], rot: 0 },
        ],
      },
      BUILDING_MAP,
    );
    const src = layout.buildings[0];
    const dst = layout.buildings[1];
    const outPort = src.ports.find(
      (p) => p.kind === 'belt' && p.flow === 'output',
    )!;
    const inPort = dst.ports.find(
      (p) => p.kind === 'belt' && p.flow === 'input',
    )!;

    // 设备输出口格应识别为合法起点，且标记为 port
    const startCheck = checkPathCell(layout, 'belt', [outPort.x, outPort.y]);
    expect(startCheck.ok).toBe(true);
    expect(startCheck.anchor?.kind).toBe('port');

    // 直接从输出口格拉到输入口格，实际路径起止于两端口外侧格并精准对齐方向
    const planned = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [outPort.x, outPort.y],
      end: [inPort.x, inPort.y],
      bend: 'vertical_first',
    });
    expect(planned.ok).toBe(true);
    expect(planned.startSnap?.kind).toBe('port');
    expect(planned.endSnap?.kind).toBe('port');
    expect(planned.dirIn).toBe(oppositeDirection(outPort.dir));
    expect(planned.dirOut).toBe(oppositeDirection(inPort.dir));

    const [odx, ody] = directionDelta(outPort.dir);
    const [idx, idy] = directionDelta(inPort.dir);
    expect(planned.cells[0]).toMatchObject({
      x: outPort.x + odx,
      y: outPort.y + ody,
    });
    expect(planned.cells[planned.cells.length - 1]).toMatchObject({
      x: inPort.x + idx,
      y: inPort.y + idy,
    });
  });

  it('支持从已有传送带开放尾格起步续接，以及在已有传送带开放首格结束', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [],
        belts: [
          { in: 'west', out: 'east', pts: [[4, 5], [6, 5]] },
          { in: 'west', out: 'east', pts: [[10, 8], [12, 8]] },
        ],
      },
      BUILDING_MAP,
    );

    // 起点选在首条传送带开放尾格 (6,5)，终点选在第二条传送带开放首格 (10,8)
    const startCheck = checkPathCell(layout, 'belt', [6, 5]);
    expect(startCheck.ok).toBe(true);
    expect(startCheck.anchor?.kind).toBe('path_tail');

    const planned = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [6, 5],
      end: [10, 8],
      bend: 'horizontal_first',
    });
    expect(planned.ok).toBe(true);
    expect(planned.startSnap?.kind).toBe('path_endpoint');
    expect(planned.endSnap?.kind).toBe('path_endpoint');
    expect(planned.cells[0]).toMatchObject({ x: 7, y: 5, dirIn: 'west' });
    expect(planned.cells[planned.cells.length - 1]).toMatchObject({
      x: 9,
      y: 8,
      dirOut: 'east',
    });

    // 垂直旧传送带尾格 (6,10) 往东横着拉出，确认前预览接头格应立刻变为北进东出弯折
    const verticalLayout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [],
        belts: [
          { in: 'north', out: 'south', pts: [[6, 7], [6, 10]] },
          { in: 'north', out: 'south', pts: [[10, 10], [10, 13]] },
        ],
      },
      BUILDING_MAP,
    );
    const bentJoint = planOrthogonalPath({
      layout: verticalLayout,
      channel: 'belt',
      start: [6, 10],
      end: [10, 10],
      bend: 'horizontal_first',
    });
    expect(bentJoint.ok).toBe(true);
    expect(bentJoint.startSnap?.previewCell).toEqual({
      x: 6,
      y: 10,
      dirIn: 'north',
      dirOut: 'east',
    });
    expect(bentJoint.endSnap?.previewCell).toEqual({
      x: 10,
      y: 10,
      dirIn: 'west',
      dirOut: 'south',
    });
  });

  it('空地起止点严格按路径自身走向直进直出，不再侧向猜测邻近设备端口', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [{ kind: 'refining_unit', pos: [5, 5], rot: 0 }],
      },
      BUILDING_MAP,
    );
    const outPort = layout.buildings[0].ports.find(
      (p) => p.kind === 'belt' && p.flow === 'output',
    )!;
    const [dx, dy] = directionDelta(outPort.dir);
    // 在输出口正外侧空地水平向东直拉，dirIn 应保持 west，不擅自歪向设备
    const start: [number, number] = [outPort.x + dx, outPort.y + dy];
    const end: [number, number] = [start[0] + 3, start[1]];

    const planned = planOrthogonalPath({
      layout,
      channel: 'belt',
      start,
      end,
      bend: 'horizontal_first',
    });
    expect(planned.ok).toBe(true);
    expect(planned.dirIn).toBe('west');
    expect(planned.dirOut).toBe('east');
  });

  it('十字交叉跨过已有直行传送带自动识别桥接格，拐弯或同轴重叠仍拦截', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [],
        belts: [{ in: 'north', out: 'south', pts: [[8, 6], [8, 12]] }],
      },
      BUILDING_MAP,
    );

    // 水平直行跨过南北向传送带 (8,9) → 合法并标记 bridgeCells=[[8,9]]
    const cross = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [5, 9],
      end: [11, 9],
      bend: 'horizontal_first',
    });
    expect(cross.ok).toBe(true);
    expect(cross.bridgeCells).toEqual([[8, 9]]);
    expect(cross.conflictCells).toEqual([]);

    // 拐弯正好落在 (8,9) → 不能生成桥接器，应标红拦截
    const cornerHit = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [5, 9],
      end: [8, 14],
      bend: 'horizontal_first',
    });
    expect(cornerHit.ok).toBe(false);
    expect(cornerHit.bridgeCells).toEqual([]);
    expect(cornerHit.conflictCells.length).toBeGreaterThan(0);
  });

  it('高架管道十字交叉时自动桥接，但下方有地面传送带挡住管道桥接器支架时拦截', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [],
        pipes: [{ in: 'north', out: 'south', pts: [[10, 6], [10, 14]] }],
        belts: [{ in: 'west', out: 'east', pts: [[8, 12], [12, 12]] }],
      },
      BUILDING_MAP,
    );

    // (10,8) 下方地面空着 → 自动生成管道桥接器
    const clearPipeCross = planOrthogonalPath({
      layout,
      channel: 'pipe',
      start: [7, 8],
      end: [13, 8],
      bend: 'horizontal_first',
    });
    expect(clearPipeCross.ok).toBe(true);
    expect(clearPipeCross.bridgeCells).toEqual([[10, 8]]);

    // (10,12) 下方有地面传送带，管道桥接器支架(h=1..3)冲突 → 拦截
    const blockedPipeCross = planOrthogonalPath({
      layout,
      channel: 'pipe',
      start: [7, 12],
      end: [13, 12],
      bend: 'horizontal_first',
    });
    expect(blockedPipeCross.ok).toBe(false);
    expect(blockedPipeCross.conflictCells).toEqual([[10, 12]]);
  });

  it('从四向桥接器对角接入单输入口设备时自动瞄准唯一目标格，不再撞向侧边障碍', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [
          { kind: 'belt_connector', pos: [10, 10], rot: 0 },
          // 单向准入口位于 (9, 11)，默认 rot=90 时从东侧进、西侧出，目标接驳格为 (10, 11)
          { kind: 'belt_admission', pos: [9, 11], rot: 90 },
        ],
      },
      BUILDING_MAP,
    );
    const inPort = layout.buildings[1].ports.find(
      (p) => p.kind === 'belt' && p.flow === 'input',
    )!;
    expect(inPort.dir).toBe('east');

    const planned = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [10, 10],
      end: [9, 11],
      bend: 'horizontal_first',
    });
    expect(planned.ok).toBe(true);
    expect(planned.pts).toEqual([[10, 11]]);
    expect(planned.dirIn).toBe('north');
    expect(planned.dirOut).toBe('west');
  });

  it('支持开放路径尾格原地弯折直接接入紧邻建筑输入口（用于紧凑 U 型回转接驳）', () => {
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [
          { kind: 'belt_connector', pos: [10, 10], rot: 0 },
          { kind: 'belt_connector', pos: [10, 11], rot: 0 },
        ],
        belts: [{ in: 'east', out: 'north', pts: [[9, 11], [9, 10]] }],
      },
      BUILDING_MAP,
    );

    const turn = planOrthogonalPath({
      layout,
      channel: 'belt',
      start: [9, 10],
      end: [10, 10],
      bend: 'horizontal_first',
    });
    expect(turn.ok).toBe(true);
    expect(turn.pts).toEqual([[9, 10]]);
    expect(turn.dirIn).toBe('south');
    expect(turn.dirOut).toBe('east');
    expect(turn.startSnap?.previewCell).toEqual({
      x: 9,
      y: 10,
      dirIn: 'south',
      dirOut: 'east',
    });
  });
});
