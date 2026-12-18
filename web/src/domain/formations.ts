/**
 * 阵列虚拟设备与现有阵列配方占位建筑之间的映射辅助。
 *
 * 虚拟设备的真实占地来自 5×5 阵列区；`array_*` 只用于挂接配方与复用图标。
 */

import { BUILDING_MAP, RECIPE_INDEX } from './catalogData';
import type { CellItemFrame, FormationPhaseFrame } from './gameTypes';
import { recipesForBuilding } from './recipes';
import type { FormationPhase, RecipeDef } from './types';

/** 将理论相位与层数映射到对应阶数的阵列占位建筑标识。 */
export function formationBuildingId(
  phase: FormationPhase,
  layers: number,
): string {
  const maxTier = phase === 'equilibrium' ? 2 : 4;
  const tier = Math.max(1, Math.min(layers, maxTier));
  return `array_${phase}_t${tier}`;
}

/** 返回阵列虚拟设备展示名称，名称沿用对应阶数的阵列定义。 */
export function formationBuildingTitle(
  phase: FormationPhase,
  layers: number,
): string {
  const building = BUILDING_MAP.get(formationBuildingId(phase, layers));
  return building?.name ?? `${layers} 阶阵列`;
}

/** 根据阵列区内当前物品与虚拟设备实际相位层数，返回正在执行的转化配方。 */
export function activeFormationRecipes(
  rect: readonly [number, number, number, number],
  actual: FormationPhaseFrame | null,
  cellItems: readonly CellItemFrame[],
): RecipeDef[] {
  if (!actual) return [];
  const [rectX, rectY, rectWidth, rectHeight] = rect;
  const itemsInside = new Set<string>();
  for (const cellItem of cellItems) {
    if (
      cellItem.channel === 'belt' &&
      cellItem.x >= rectX &&
      cellItem.x < rectX + rectWidth &&
      cellItem.y >= rectY &&
      cellItem.y < rectY + rectHeight
    ) {
      itemsInside.add(cellItem.item_id);
    }
  }
  if (itemsInside.size === 0) return [];
  const buildingId = formationBuildingId(actual.phase, actual.layers);
  return recipesForBuilding(RECIPE_INDEX, buildingId, 'normal').filter(
    (recipe) => recipe.inputs.some((input) => itemsInside.has(input.item)),
  );
}
