/**
 * 局内建造目录过滤与分类组织纯规则。
 *
 * 严格对齐后端 `editor::validate_placeable_in_base` 与 `validate_factory` 的地区/基地能力限制：
 * - 传送带与管道作为独立线路工具返回，不混入普通设备分类栏目；
 * - 自动过滤野外设备、虚拟阵列占位、协议核心以及当前地区/基地不支持的建筑。
 */

import type {
  BaseAreaDef,
  BuildingCategory,
  BuildingDef,
  PortKind,
  RegionDef,
} from '@/domain/model/catalog';
import { BUILDING_CATEGORY_ORDER } from '@/domain/view/catalogDisplay';
import { isProtocolCoreRole } from '@/domain/view/deviceRuntime';
import { CATEGORY_STYLES } from '@/domain/view/palette';

/** 局内当前激活的建造工具（独立线路工具或单件设备）。 */
export type BuildTool =
  | { kind: 'path'; channel: PortKind }
  | { kind: 'building'; buildingId: string };

/** 底部设备栏单个官方分类分组。 */
export interface DockCategoryGroup {
  category: BuildingCategory;
  label: string;
  accentCss: string;
  buildings: BuildingDef[];
}

/** 判断两个建造工具是否为同一选择。 */
export function isSameBuildTool(
  a: BuildTool | null,
  b: BuildTool | null,
): boolean {
  if (a === b) return true;
  if (!a || !b || a.kind !== b.kind) return false;
  return a.kind === 'path'
    ? b.kind === 'path' && a.channel === b.channel
    : b.kind === 'building' && a.buildingId === b.buildingId;
}

/** 返回当前地区可用的独立路径铺设工具（四号谷地仅传送带，武陵含传送带与管道）。 */
export function getAvailablePathTools(
  region: RegionDef | undefined,
): PortKind[] {
  return region && !region.supports_pipes ? ['belt'] : ['belt', 'pipe'];
}

/** 判断单个建筑是否可在当前地区与基地内作为普通设备手动建造。 */
export function isBuildableBaseDevice(
  def: BuildingDef,
  region: RegionDef | undefined,
  base: BaseAreaDef | undefined,
): boolean {
  if (def.placement === 'field') return false;
  if (def.role === 'virtual_formation') return false;
  if (isProtocolCoreRole(def.role)) return false;

  // 传送带与管道本体单独提供线路工具，不列入普通设备栏目
  if (
    typeof def.role === 'object' &&
    'logistics' in def.role &&
    def.role.logistics.kind === 'path'
  ) {
    return false;
  }

  if (region) {
    if (!region.supports_pipes) {
      const isPipeLogistics =
        typeof def.role === 'object' &&
        'logistics' in def.role &&
        def.role.logistics.channel === 'pipe';
      const isConduit = typeof def.role === 'object' && 'conduit' in def.role;
      if (isPipeLogistics || isConduit) return false;
    }
    if (
      !region.supports_gas_environment &&
      def.role === 'environment_emitter'
    ) {
      return false;
    }
    if (!region.supports_formations && def.role === 'formation_emitter') {
      return false;
    }
    const regionLimit = region.building_limits.find(
      ([kind]) => kind === def.id,
    );
    if (regionLimit && regionLimit[1] === 0) return false;
  }

  if (base) {
    if (
      base.warehouse_bus !== 'BuildableComponents' &&
      typeof def.role === 'object' &&
      'warehouse' in def.role &&
      (def.role.warehouse === 'bus_source' ||
        def.role.warehouse === 'bus_segment')
    ) {
      return false;
    }
    const baseLimit = base.building_limits.find(([kind]) => kind === def.id);
    if (baseLimit && baseLimit[1] === 0) return false;
  }

  return true;
}

/** 按官方建筑分类整理当前基地可建造的普通设备分组（不含空分类与路径原型）。 */
export function getDockBuildingGroups(
  region: RegionDef | undefined,
  base: BaseAreaDef | undefined,
  buildings: readonly BuildingDef[],
): DockCategoryGroup[] {
  const byCategory = new Map<BuildingCategory, BuildingDef[]>();
  for (const def of buildings) {
    if (!isBuildableBaseDevice(def, region, base)) continue;
    const list = byCategory.get(def.category);
    if (list) {
      list.push(def);
    } else {
      byCategory.set(def.category, [def]);
    }
  }

  const groups: DockCategoryGroup[] = [];
  for (const category of BUILDING_CATEGORY_ORDER) {
    const list = byCategory.get(category);
    if (!list || list.length === 0) continue;
    const style = CATEGORY_STYLES[category];
    groups.push({
      category,
      label: style.label,
      accentCss: style.accentCss,
      buildings: list,
    });
  }
  return groups;
}
