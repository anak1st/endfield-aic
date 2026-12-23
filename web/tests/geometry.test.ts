/**
 * 前端几何展开测试：覆盖旋转、碰撞高度、路径展开、网格反查与阵列区域生成。
 */

import { describe, expect, it } from 'vitest';
import {
  expandPathCells,
  isPipeControlledBuilding,
  isPipeLayerBuilding,
  pipeHeightBand,
  resolveBaseLayout,
  rotateFootprint,
  rotatePoint,
} from '../src/domain/layout/geometry';
import { makeBase, makeBuilding } from './fixtures';

describe('几何旋转', () => {
  it('旋转 90° 交换宽高，180° 与 360° 保持原尺寸', () => {
    expect(rotateFootprint(2, 1, 0)).toEqual([2, 1]);
    expect(rotateFootprint(2, 1, 90)).toEqual([1, 2]);
    expect(rotateFootprint(2, 1, 180)).toEqual([2, 1]);
    expect(rotateFootprint(2, 1, 270)).toEqual([1, 2]);
  });

  it('旋转 180° 两次回到原位，90° 按占地交换坐标', () => {
    const start = rotatePoint(1, 0, 3, 2, 0);
    expect(rotatePoint(start[0], start[1], 3, 2, 180)).toEqual([1, 1]);
    expect(rotatePoint(1, 1, 3, 2, 180)).toEqual(start);
    expect(rotatePoint(0, 0, 2, 1, 90)).toEqual([0, 0]);
    expect(rotatePoint(1, 0, 2, 1, 90)).toEqual([0, 1]);
  });
});

describe('碰撞高度范围', () => {
  const heightMap = new Map([
    ['furnace', makeBuilding('furnace', { width: 2, height: 1 })],
    [
      'belt',
      makeBuilding('belt', {
        height_range: { min: 1, max: 1 },
        role: { logistics: { channel: 'belt', kind: 'path' } },
      }),
    ],
    [
      'pipe',
      makeBuilding('pipe', {
        height_range: { min: 3, max: 3 },
        role: { logistics: { channel: 'pipe', kind: 'path' } },
      }),
    ],
    [
      'pipe_admission',
      makeBuilding('pipe_admission', {
        height_range: { min: 3, max: 3 },
        role: { logistics: { channel: 'pipe', kind: 'admission' } },
      }),
    ],
    [
      'pipe_splitter',
      makeBuilding('pipe_splitter', {
        height_range: { min: 1, max: 3 },
        role: { logistics: { channel: 'pipe', kind: 'splitter' } },
      }),
    ],
  ]);
  const belt = { in: 'north' as const, out: 'south' as const, pts: [[2, 2] as [number, number]] };
  const pipe = { in: 'west' as const, out: 'east' as const, pts: [[2, 2] as [number, number]] };

  it('只占高度 3 的管道可以跨越只占高度 1 的传送带', () => {
    const layout = resolveBaseLayout(
      makeBase(6, 6),
      { buildings: [], belts: [belt], pipes: [pipe] },
      heightMap,
    );
    expect(layout.errorCells.has('2,2')).toBe(false);
  });

  it('管道与占高度 1~3 的生产设备冲突', () => {
    const layout = resolveBaseLayout(
      makeBase(6, 6),
      {
        buildings: [{ kind: 'furnace', pos: [2, 2] }],
        pipes: [pipe],
      },
      heightMap,
    );
    expect(layout.errorCells.has('2,2')).toBe(true);
  });

  it('只占高度 3 的管道准入口可以跨越传送带', () => {
    const layout = resolveBaseLayout(
      makeBase(6, 6),
      {
        buildings: [{ kind: 'pipe_admission', pos: [2, 2] }],
        belts: [belt],
      },
      heightMap,
    );
    expect(layout.errorCells.has('2,2')).toBe(false);
  });

  it('占高度 1~3 的带支架管道分流器与传送带冲突', () => {
    const layout = resolveBaseLayout(
      makeBase(6, 6),
      {
        buildings: [{ kind: 'pipe_splitter', pos: [2, 2] }],
        belts: [belt],
      },
      heightMap,
    );
    expect(layout.errorCells.has('2,2')).toBe(true);
  });

  it('高架管道层归属与占位完全由 height_range 相对管道高度推导，与物流通道解耦', () => {
    const elevatedSensor = makeBuilding('elevated_sensor', {
      height_range: { min: 3, max: 3 },
      role: 'infrastructure',
    });
    const pipeSplitter = heightMap.get('pipe_splitter')!;
    const pipeAdmission = heightMap.get('pipe_admission')!;
    const beltSplitter = makeBuilding('belt_splitter', {
      height_range: { min: 1, max: 1 },
      role: { logistics: { channel: 'belt', kind: 'splitter' } },
    });

    // 纯悬空设备（无论是否为管道物流件）均归属 pipe 分层，写入 pipeFittingAt
    expect(pipeHeightBand(pipeAdmission, 3)).toBe('pipe');
    expect(isPipeLayerBuilding(pipeAdmission, 3)).toBe(true);
    expect(pipeHeightBand(elevatedSensor, 3)).toBe('pipe');
    expect(isPipeLayerBuilding(elevatedSensor, 3)).toBe(true);

    // 带支架管道分流器占高度 1~3，属于跨越管道的地面实体，但仍归管道图层开关控制
    expect(pipeHeightBand(pipeSplitter, 3)).toBe('above');
    expect(isPipeLayerBuilding(pipeSplitter, 3)).toBe(false);
    expect(isPipeControlledBuilding(pipeSplitter, 3)).toBe(true);

    // 地面低矮设备位于管道下方，归地面图层
    expect(pipeHeightBand(beltSplitter, 3)).toBe('below');
    expect(isPipeLayerBuilding(beltSplitter, 3)).toBe(false);
    expect(isPipeControlledBuilding(beltSplitter, 3)).toBe(false);

    const mapWithCustom = new Map(heightMap);
    mapWithCustom.set(elevatedSensor.id, elevatedSensor);
    const layout = resolveBaseLayout(
      makeBase(6, 6),
      {
        buildings: [
          { kind: 'pipe_splitter', pos: [1, 1] },
          { kind: 'elevated_sensor', pos: [3, 3] },
        ],
      },
      mapWithCustom,
    );
    expect(layout.groundBuildingAt[1 * 6 + 1]).toBe(0);
    expect(layout.pipeFittingAt[1 * 6 + 1]).toBe(-1);
    expect(layout.pipeFittingAt[3 * 6 + 3]).toBe(1);
    expect(layout.groundBuildingAt[3 * 6 + 3]).toBe(-1);
  });
});

describe('路径展开', () => {
  it('直线路径按端点展开为连续格', () => {
    const result = expandPathCells({
      in: 'north',
      out: 'north',
      pts: [[3, 1], [3, 4]],
    });
    expect(result.ok).toBe(true);
    if (!result.ok) return;
    expect(result.cells.map((c) => `${c.x},${c.y}`)).toEqual([
      '3,1',
      '3,2',
      '3,3',
      '3,4',
    ]);
  });

  it('折线路径连接各段且不重复端点', () => {
    const result = expandPathCells({
      in: 'north',
      out: 'east',
      pts: [[1, 1], [1, 3], [3, 3]],
    });
    expect(result.ok).toBe(true);
    if (!result.ok) return;
    expect(result.cells).toHaveLength(5);
    expect(result.cells[0]).toMatchObject({ x: 1, y: 1 });
    expect(result.cells[result.cells.length - 1]).toMatchObject({ x: 3, y: 3 });
  });

  it('空点集与斜线段显式报错且不静默截断，与 Rust expand_path 规则一致', () => {
    const emptyResult = expandPathCells({ in: 'north', out: 'south', pts: [] });
    expect(emptyResult).toEqual({
      ok: false,
      reason: '拐点列表不能为空',
      cells: [],
    });

    const diagonalResult = expandPathCells({
      in: 'north',
      out: 'east',
      pts: [[0, 0], [2, 3], [5, 3]],
    });
    expect(diagonalResult).toEqual({
      ok: false,
      reason: '线段 (0,0)→(2,3) 不是水平或垂直正交段',
      cells: [
        [0, 0],
        [2, 3],
      ],
    });

    const layout = resolveBaseLayout(
      makeBase(8, 8),
      {
        buildings: [],
        belts: [{ in: 'north', out: 'east', pts: [[1, 1], [3, 3], [5, 3]] }],
        pipes: [{ in: 'west', out: 'east', pts: [] }],
      },
      new Map(),
    );
    expect(layout.belts[0].cells).toEqual([]);
    expect(layout.belts[0].error).toBe('线段 (1,1)→(3,3) 不是水平或垂直正交段');
    expect(layout.pipes[0].cells).toEqual([]);
    expect(layout.pipes[0].error).toBe('拐点列表不能为空');
    expect(layout.pathErrors).toHaveLength(2);
    expect(layout.errorCells.has('1,1')).toBe(true);
    expect(layout.errorCells.has('3,3')).toBe(true);
  });
});

describe('基地展开', () => {
  const buildingMap = new Map([
    ['furnace', makeBuilding('furnace', { name: '精炼炉', width: 2, height: 1 })],
  ]);

  it('建筑旋转后按实际占地写入地面反查表', () => {
    const layout = resolveBaseLayout(
      makeBase(8, 8),
      { buildings: [{ kind: 'furnace', pos: [1, 1], rot: 90 }] },
      buildingMap,
    );
    expect(layout.buildings).toHaveLength(1);
    expect(layout.groundBuildingAt[1 * 8 + 1]).toBe(0);
    expect(layout.groundBuildingAt[2 * 8 + 1]).toBe(0);
    expect(layout.groundBuildingAt[1 * 8 + 2]).toBe(-1);
  });

  it('传送带写入地面链路反查表，且不与建筑混用', () => {
    const layout = resolveBaseLayout(
      makeBase(8, 8),
      {
        buildings: [{ kind: 'furnace', pos: [1, 1] }],
        belts: [{ in: 'north', out: 'north', pts: [[3, 1], [3, 3]] }],
      },
      buildingMap,
    );
    expect(layout.belts).toHaveLength(1);
    expect(layout.belts[0].cells.map((c) => `${c.x},${c.y}`)).toEqual([
      '3,1',
      '3,2',
      '3,3',
    ]);
    expect(layout.groundBeltAt[1 * 8 + 3]).toBe(0);
    expect(layout.groundBuildingAt[1 * 8 + 3]).toBe(-1);
  });

  it('建筑占地重叠进入错误格集合', () => {
    const layout = resolveBaseLayout(
      makeBase(8, 8),
      {
        buildings: [
          { kind: 'furnace', pos: [2, 2] },
          { kind: 'furnace', pos: [2, 2] },
        ],
      },
      buildingMap,
    );
    expect(layout.errorCells.has('2,2')).toBe(true);
  });

  it('存档混入未知建筑类型时，后续建筑索引与网格反查表仍严格对齐', () => {
    const layout = resolveBaseLayout(
      makeBase(8, 8),
      {
        buildings: [
          { kind: 'unknown_legacy_building', pos: [0, 0] },
          { kind: 'furnace', pos: [2, 2] },
        ],
      },
      buildingMap,
    );
    expect(layout.buildings).toHaveLength(1);
    expect(layout.buildings[0].index).toBe(0);
    expect(layout.groundBuildingAt[2 * 8 + 2]).toBe(0);
  });

  it('负横坐标的高架管道物流件不会跨行回绕污染上一行错误格', () => {
    const pipeMap = new Map([
      ...buildingMap,
      [
        'pipe_splitter',
        makeBuilding('pipe_splitter', {
          width: 1,
          height: 1,
          height_range: { min: 1, max: 3 },
          role: { logistics: { channel: 'pipe', kind: 'splitter' } },
        }),
      ],
    ]);
    const layout = resolveBaseLayout(
      makeBase(8, 8),
      {
        buildings: [
          { kind: 'furnace', pos: [6, 0] },
          { kind: 'pipe_splitter', pos: [-1, 1] },
        ],
      },
      pipeMap,
    );
    expect(layout.errorCells.size).toBe(0);
  });
});

describe('阵列虚拟设备', () => {
  const forge = makeBuilding('forge_of_luminance', {
    name: '明晦炉',
    width: 5,
    height: 5,
    role: 'formation_emitter',
    ranges: [
      {
        rect: { x: 0, y: 9, width: 5, height: 5 },
        match_rule: 'belt_cells',
        effect: { formation_zone: { slot: 0 } },
      },
    ],
  });
  const map = new Map([['forge_of_luminance', forge]]);

  it('相位缺省为明，关闭的明晦炉仍生成 5×5 阵列区与理论层数', () => {
    const layout = resolveBaseLayout(
      makeBase(16, 16),
      {
        buildings: [
          { kind: 'forge_of_luminance', pos: [1, 1], disabled: true },
        ],
      },
      map,
    );
    expect(layout.formations).toHaveLength(1);
    const formation = layout.formations[0];
    expect(formation.rect).toEqual({ x: 1, y: 10, width: 5, height: 5 });
    expect(formation.theoreticalKind).toBe('light');
    expect(formation.theoreticalLayers).toBe(1);
    expect(layout.formationAt[10 * 16 + 1]).toBe(0);
    expect(layout.formationAt[14 * 16 + 5]).toBe(0);
    expect(layout.formationAt[9 * 16 + 1]).toBe(-1);
    expect(layout.formationAt[10 * 16 + 6]).toBe(-1);
  });
});
