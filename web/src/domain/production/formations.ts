/**
 * 阵列虚拟设备与现有阵列配方占位建筑之间的映射辅助。
 *
 * 虚拟设备的真实占地来自 5×5 阵列区；`array_*` 只用于挂接配方与复用图标。
 */

import { BUILDING_MAP } from '@/domain/catalog/data';
import type { FormationKind } from '@/domain/model/catalog';

/** 将阵列类型与阶数映射到对应阶数的阵列占位建筑标识。 */
export function formationBuildingId(
  kind: FormationKind,
  layers: number,
): string {
  const maxTier = kind === 'equilibrium' ? 2 : 4;
  const tier = Math.max(1, Math.min(layers, maxTier));
  return `array_${kind}_t${tier}`;
}

/** 返回阵列虚拟设备展示名称，名称沿用对应阶数的阵列定义。 */
export function formationBuildingTitle(
  kind: FormationKind,
  layers: number,
): string {
  const building = BUILDING_MAP.get(formationBuildingId(kind, layers));
  return building?.name ?? `${layers} 阶阵列`;
}
