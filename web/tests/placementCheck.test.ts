/**
 * 前端实时建造与移动合法性预判测试：覆盖越界、高度区间碰撞、在线替换路径、移动忽略自身、
 * 地区数量上限、四号谷地固定外沿与武陵自建存取线硬校验。
 */

import { describe, expect, it } from 'vitest';
import { BUILDING_MAP, REGION_MAP } from '../src/domain/catalog/data';
import { resolveBaseLayout } from '../src/domain/layout/geometry';
import {
  centeredPlacementPos,
  checkBuildingPlacement,
} from '../src/domain/layout/placementCheck';

describe('实时建造与移动合法性预判', () => {
  const valley = REGION_MAP.get('valley_iv')!;
  const valleyHub = valley.bases[0];
  const wuling = REGION_MAP.get('wuling')!;
  const wulingCity = wuling.bases[0];

  it('按鼠标所在格居中计算放置左上角坐标', () => {
    const refining = BUILDING_MAP.get('refining_unit')!; // 3x3
    expect(centeredPlacementPos(refining, 0, [10, 10])).toEqual([9, 9]);
    const gear = BUILDING_MAP.get('gear_assembly_unit')!; // 6x4
    expect(centeredPlacementPos(gear, 0, [10, 10])).toEqual([7, 8]);
    expect(centeredPlacementPos(gear, 90, [10, 10])).toEqual([8, 7]);
  });

  it('拦截越界与建筑重叠，但移动建筑时忽略自身原占地', () => {
    const refining = BUILDING_MAP.get('refining_unit')!;
    const layout = resolveBaseLayout(
      valleyHub,
      { buildings: [{ kind: 'refining_unit', pos: [10, 10], rot: 0 }] },
      BUILDING_MAP,
    );

    const oob = checkBuildingPlacement({
      layout,
      region: valley,
      def: refining,
      pos: [-1, 10],
      rot: 0,
    });
    expect(oob.ok).toBe(false);
    expect(oob.reason).toContain('边界');

    const overlap = checkBuildingPlacement({
      layout,
      region: valley,
      def: refining,
      pos: [11, 10],
      rot: 0,
    });
    expect(overlap.ok).toBe(false);
    expect(overlap.conflictCells.length).toBeGreaterThan(0);

    // 移动下标 0 自身时允许与原位置部分重叠或原地旋转
    const selfMove = checkBuildingPlacement({
      layout,
      region: valley,
      def: refining,
      pos: [11, 10],
      rot: 90,
      ignoreBuildingIndex: 0,
    });
    expect(selfMove.ok).toBe(true);
  });

  it('允许同通道 1×1 物流功能件在线替换路径格，且支持纯悬空管道准入口跨越地面传送带', () => {
    const beltSplitter = BUILDING_MAP.get('belt_splitter')!;
    const pipeSplitter = BUILDING_MAP.get('pipe_splitter')!;
    const pipeAdmission = BUILDING_MAP.get('pipe_admission')!;
    const layout = resolveBaseLayout(
      wulingCity,
      {
        buildings: [],
        belts: [{ in: 'west', out: 'east', pts: [[5, 5], [8, 5]] }],
      },
      BUILDING_MAP,
    );

    // 传送带分流器放在地面传送带上 → 合法在线替换
    const replaceBelt = checkBuildingPlacement({
      layout,
      region: wuling,
      def: beltSplitter,
      pos: [6, 5],
      rot: 0,
    });
    expect(replaceBelt.ok).toBe(true);
    expect(replaceBelt.replacePath).toBe('belt');

    // 带支架管道分流器(h=1..3)放在地面传送带上 → 碰撞拦截
    const clashPipeSplitter = checkBuildingPlacement({
      layout,
      region: wuling,
      def: pipeSplitter,
      pos: [6, 5],
      rot: 0,
    });
    expect(clashPipeSplitter.ok).toBe(false);

    // 悬空管道准入口(h=3..3)放在地面传送带上 → 高度无交集，合法叠放
    const overBeltAdmission = checkBuildingPlacement({
      layout,
      region: wuling,
      def: pipeAdmission,
      pos: [6, 5],
      rot: 0,
    });
    expect(overBeltAdmission.ok).toBe(true);
    expect(overBeltAdmission.replacePath).toBeUndefined();
  });

  it('校验四号谷地固定外沿存取口朝向与武陵自建存取线连通性', () => {
    const unloader = BUILDING_MAP.get('warehouse_unloader')!;
    const busSource = BUILDING_MAP.get('warehouse_bus_source')!;
    const busSegment = BUILDING_MAP.get('warehouse_bus_segment')!;

    // 四号谷地枢纽区北边与西边为固定存取线
    const valleyLayout = resolveBaseLayout(
      valleyHub,
      { buildings: [] },
      BUILDING_MAP,
    );
    // 放基地内部被拦截
    expect(
      checkBuildingPlacement({
        layout: valleyLayout,
        region: valley,
        def: unloader,
        pos: [10, 10],
        rot: 0,
      }).ok,
    ).toBe(false);
    // 贴北边且朝南（rot=0 端口朝南，具体按定义验证）
    const validNorthRot = [0, 90, 180, 270].find(
      (rot) =>
        checkBuildingPlacement({
          layout: valleyLayout,
          region: valley,
          def: unloader,
          pos: [10, 0],
          rot,
        }).ok,
    );
    expect(validNorthRot).toBeDefined();

    // 武陵空基地直接摆孤立存取线基段 → 未连源桩拦截
    const emptyWuling = resolveBaseLayout(
      wulingCity,
      { buildings: [] },
      BUILDING_MAP,
    );
    expect(
      checkBuildingPlacement({
        layout: emptyWuling,
        region: wuling,
        def: busSegment,
        pos: [10, 10],
        rot: 0,
      }).ok,
    ).toBe(false);

    // 摆源桩合法，贴源桩摆基段合法
    expect(
      checkBuildingPlacement({
        layout: emptyWuling,
        region: wuling,
        def: busSource,
        pos: [10, 10],
        rot: 0,
      }).ok,
    ).toBe(true);
    const withSource = resolveBaseLayout(
      wulingCity,
      { buildings: [{ kind: 'warehouse_bus_source', pos: [10, 10], rot: 0 }] },
      BUILDING_MAP,
    );
    expect(
      checkBuildingPlacement({
        layout: withSource,
        region: wuling,
        def: busSegment,
        pos: [14, 10],
        rot: 0,
      }).ok,
    ).toBe(true);
  });

  it('校验武陵全区天有洪炉跨基地 16 台上限', () => {
    const forge = BUILDING_MAP.get('forge_of_the_sky')!;
    const layout = resolveBaseLayout(
      wulingCity,
      { buildings: [] },
      BUILDING_MAP,
    );
    const sixteenForges = Array.from({ length: 16 }, (_, i) => ({
      kind: 'forge_of_the_sky',
      pos: [i * 5, 0] as [number, number],
    }));

    const blocked = checkBuildingPlacement({
      layout,
      region: wuling,
      regionFactories: { other_zone: { buildings: sixteenForges } },
      def: forge,
      pos: [10, 10],
      rot: 0,
    });
    expect(blocked.ok).toBe(false);
    expect(blocked.reason).toContain('16');
  });
});
