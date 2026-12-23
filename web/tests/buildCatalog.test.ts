/**
 * 底部建造目录过滤与分类规则测试：核对四号谷地与武陵的地区过滤、带管分离与禁建项排除。
 */

import { describe, expect, it } from 'vitest';
import { BUILDINGS, REGION_MAP } from '../src/domain/catalog/data';
import {
  getAvailablePathTools,
  getDockBuildingGroups,
} from '../src/domain/view/buildCatalog';

describe('底部建造目录过滤与分类', () => {
  const valley = REGION_MAP.get('valley_iv')!;
  const valleyHub = valley.bases[0];
  const wuling = REGION_MAP.get('wuling')!;
  const wulingCity = wuling.bases[0];

  it('传送带与管道独立为线路工具，不混入普通设备栏目，且按地区能力显隐管道', () => {
    expect(getAvailablePathTools(valley)).toEqual(['belt']);
    expect(getAvailablePathTools(wuling)).toEqual(['belt', 'pipe']);

    for (const groups of [
      getDockBuildingGroups(valley, valleyHub, BUILDINGS),
      getDockBuildingGroups(wuling, wulingCity, BUILDINGS),
    ]) {
      const ids = groups.flatMap((g) => g.buildings.map((b) => b.id));
      expect(ids).not.toContain('belt');
      expect(ids).not.toContain('pipe');
    }
  });

  it('所有地区均排除野外建筑、虚拟阵列占位与协议核心', () => {
    const wulingGroups = getDockBuildingGroups(wuling, wulingCity, BUILDINGS);
    const ids = wulingGroups.flatMap((g) => g.buildings.map((b) => b.id));

    expect(ids).not.toContain('protocol_core');
    expect(ids).not.toContain('protocol_core_sub');
    expect(ids).not.toContain('mining_rig_electric');
    expect(ids).not.toContain('pump_fluid');
    expect(ids).not.toContain('array_light_t1');
    expect(ids).not.toContain('array_equilibrium_t1');

    // 武陵应包含管道功能件、暗管、存取线源桩/基段、明晦炉与气体散布机
    expect(ids).toContain('pipe_splitter');
    expect(ids).toContain('pipe_admission');
    expect(ids).toContain('conduit_inlet');
    expect(ids).toContain('warehouse_bus_source');
    expect(ids).toContain('warehouse_bus_segment');
    expect(ids).toContain('forge_of_luminance');
    expect(ids).toContain('gas_dispersing_unit');
  });

  it('四号谷地自动隐藏管道系、暗管、明晦炉、气体散布机与自建存取线组件', () => {
    const valleyGroups = getDockBuildingGroups(valley, valleyHub, BUILDINGS);
    const ids = valleyGroups.flatMap((g) => g.buildings.map((b) => b.id));
    const categories = valleyGroups.map((g) => g.category);

    expect(ids).toContain('belt_splitter');
    expect(ids).toContain('warehouse_unloader');
    expect(ids).toContain('refining_unit');
    expect(ids).toContain('relay_tower');

    expect(ids).not.toContain('pipe_splitter');
    expect(ids).not.toContain('pipe_admission');
    expect(ids).not.toContain('conduit_inlet');
    expect(ids).not.toContain('warehouse_bus_source');
    expect(ids).not.toContain('warehouse_bus_segment');
    expect(ids).not.toContain('forge_of_luminance');
    expect(ids).not.toContain('gas_dispersing_unit');

    // 四号谷地没有可建的功能设备，功能设备分类应自动隐藏
    expect(categories).not.toContain('functional');
    // 资源开采全为野外设备，基地设备栏不应出现资源开采分类
    expect(categories).not.toContain('resource_extraction');
  });
});
