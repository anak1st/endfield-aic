/**
 * 配方与物品的静态双向索引（纯领域逻辑，不依赖任何渲染与状态库）。
 *
 * 说明：
 * - 服务端只暴露原生配方定义，索引在前端一次性构建，避免为派生查询新增接口；
 * - 「产出 / 消耗」遵循配方本体声明，包含激活消耗，不做净产出过滤，
 *   净产出优先级的判定属于规划器，不用于展示；
 * - 设备的候选配方按运行模式过滤，模式为 `null` 的配方对全部模式生效。
 */

import type {
  BuildingMode,
  EnvironmentKind,
  FormationPhase,
  GasKind,
  RecipeDef,
  RecipeKind,
} from './types';

/** 单个输出条目在前端展示用的派生视图。 */
export interface RecipeOutputView {
  item: string;
  amount: number;
  primary: boolean;
  /** 多结果配方中的发生概率（0..1）；确定性配方为 null。 */
  chance: number | null;
}

/** 一个产出结果的发生概率；确定性配方返回 null。 */
export function recipeOutcomeChance(
  recipe: RecipeDef,
  outcomeIndex: number,
): number | null {
  if (recipe.outputs.length <= 1) return null;
  const totalWeight = recipe.outputs.reduce((sum, outcome) => sum + outcome.weight, 0);
  const outcome = recipe.outputs[outcomeIndex];
  if (!outcome || totalWeight <= 0) return null;
  return outcome.weight / totalWeight;
}

/** 将配方的互斥产出结果展开为展示条目；随机结果带上发生概率。 */
export function recipeOutputViews(recipe: RecipeDef): RecipeOutputView[] {
  return recipe.outputs.flatMap((outcome, outcomeIndex) => {
    const chance = recipeOutcomeChance(recipe, outcomeIndex);
    return outcome.outputs.map((output) => ({ ...output, chance }));
  });
}

/** 将 0..1 的概率格式化为简短百分比。 */
export function formatChance(chance: number): string {
  return `${Number((chance * 100).toFixed(1))}%`;
}

/** 配方涉及的全部产出物品（去重，保持首次出现顺序）。 */
export function recipeOutputItems(recipe: RecipeDef): string[] {
  return [...new Set(recipe.outputs.flatMap((outcome) => outcome.outputs.map((output) => output.item)))];
}

/** 按权重期望计算单周期指定物品的产出量。 */
export function recipeExpectedOutputAmount(recipe: RecipeDef, itemId: string): number {
  const totalWeight = recipe.outputs.reduce((sum, outcome) => sum + outcome.weight, 0);
  if (totalWeight <= 0) return 0;
  return recipe.outputs.reduce(
    (sum, outcome) =>
      sum +
      (outcome.outputs
        .filter((output) => output.item === itemId)
        .reduce((amount, output) => amount + output.amount, 0) *
        outcome.weight) /
        totalWeight,
    0,
  );
}

/** 配方静态索引：全量、按设备、按产出物品与按消耗物品四种查询入口。 */
export interface RecipeIndex {
  all: RecipeDef[];
  byId: Map<string, RecipeDef>;
  byBuilding: Map<string, RecipeDef[]>;
  producing: Map<string, RecipeDef[]>;
  consuming: Map<string, RecipeDef[]>;
}

/** 构建空索引（目录尚未加载时的占位值）。 */
export function emptyRecipeIndex(): RecipeIndex {
  return {
    all: [],
    byId: new Map(),
    byBuilding: new Map(),
    producing: new Map(),
    consuming: new Map(),
  };
}

/** 追加到多值映射的辅助函数。 */
function pushTo(map: Map<string, RecipeDef[]>, key: string, recipe: RecipeDef): void {
  const list = map.get(key);
  if (list) {
    list.push(recipe);
  } else {
    map.set(key, [recipe]);
  }
}

/** 由全量配方定义构建双向索引。 */
export function buildRecipeIndex(recipes: readonly RecipeDef[]): RecipeIndex {
  const index = emptyRecipeIndex();
  index.all = [...recipes];
  for (const recipe of recipes) {
    index.byId.set(recipe.id, recipe);
    for (const building of recipe.buildings) {
      pushTo(index.byBuilding, building, recipe);
    }
    for (const input of recipe.inputs) {
      pushTo(index.consuming, input.item, recipe);
    }
    for (const activation of recipe.activation_inputs) {
      pushTo(index.consuming, activation.item, recipe);
    }
    for (const itemId of recipeOutputItems(recipe)) {
      pushTo(index.producing, itemId, recipe);
    }
  }
  return index;
}

/** 单台设备满载时每分钟执行的周期数。 */
export function cyclesPerMin(recipe: RecipeDef): number {
  return recipe.duration_secs > 0 ? 60 / recipe.duration_secs : 0;
}

/** 单周期数量折算为每分钟速率。 */
export function amountPerMin(recipe: RecipeDef, amount: number): number {
  return amount * cyclesPerMin(recipe);
}

/** 判断配方是否可在指定运行模式下执行。 */
export function recipeAllowsMode(recipe: RecipeDef, mode: BuildingMode): boolean {
  return recipe.building_mode === null || recipe.building_mode === mode;
}

/** 查询指定设备（可限定运行模式）的候选配方列表。 */
export function recipesForBuilding(
  index: RecipeIndex,
  buildingId: string,
  mode?: BuildingMode,
): RecipeDef[] {
  const list = index.byBuilding.get(buildingId) ?? [];
  return mode ? list.filter((recipe) => recipeAllowsMode(recipe, mode)) : list;
}

/** 查询会产出指定物品的全部配方。 */
export function recipesProducing(index: RecipeIndex, itemId: string): RecipeDef[] {
  return index.producing.get(itemId) ?? [];
}

/** 查询会消耗指定物品（含激活消耗）的全部配方。 */
export function recipesConsuming(index: RecipeIndex, itemId: string): RecipeDef[] {
  return index.consuming.get(itemId) ?? [];
}

/** 判断配方大类是否为阵列原地转化，并返回相位。 */
export function formationPhaseOf(recipe: RecipeDef): FormationPhase | null {
  return typeof recipe.kind === 'object' && 'formation' in recipe.kind
    ? recipe.kind.formation.phase
    : null;
}

/** 配方大类键值，用于列表筛选与分组。 */
export type RecipeKindKey =
  | 'crafting'
  | 'extraction'
  | 'formation'
  | 'power_generation'
  | 'environment_maintenance'
  | 'formation_maintenance'
  | 'disposal';

/** 配方大类展示顺序。 */
export const RECIPE_KIND_ORDER: readonly RecipeKindKey[] = [
  'crafting',
  'extraction',
  'formation',
  'power_generation',
  'environment_maintenance',
  'formation_maintenance',
  'disposal',
];

/** 配方大类键值对应的中文短标签。 */
export const RECIPE_KIND_LABELS: Record<RecipeKindKey, string> = {
  crafting: '加工',
  extraction: '采集',
  formation: '阵列转化',
  power_generation: '发电',
  environment_maintenance: '环境维持',
  formation_maintenance: '阵列维持',
  disposal: '处理',
};

/** 提取配方大类键值。 */
export function recipeKindKey(kind: RecipeKind): RecipeKindKey {
  if (typeof kind === 'string') return kind;
  if ('formation' in kind) return 'formation';
  if ('power_generation' in kind) return 'power_generation';
  return 'environment_maintenance';
}

/** 配方大类的中文短标签。 */
export function recipeKindLabel(kind: RecipeKind): string {
  return RECIPE_KIND_LABELS[recipeKindKey(kind)];
}

/** 发电配方的额定功率（W）；非发电配方返回 `null`。 */
export function recipePowerW(recipe: RecipeDef): number | null {
  return typeof recipe.kind === 'object' && 'power_generation' in recipe.kind
    ? recipe.kind.power_generation.power_w
    : null;
}

/** 维持配方的作用标签：气体环境维持返回环境名称，阵列维持返回“明晦阵列”。 */
export function recipeMaintenanceLabel(recipe: RecipeDef): string | null {
  if (recipe.kind === 'formation_maintenance') return '明晦阵列';
  if (
    typeof recipe.kind !== 'object' ||
    !('environment_maintenance' in recipe.kind)
  ) {
    return null;
  }
  return environmentKindLabel(recipe.kind.environment_maintenance.gas);
}

/** 返回配方主产物：优先显式声明，单产物配方回退到唯一产物。 */
export function recipePrimaryOutput(recipe: RecipeDef): string | null {
  return recipeOutputViews(recipe).find((output) => output.primary)?.item ?? null;
}

/** 指定物品是否在该配方的某个产出结果中被标为主产物。 */
export function recipeHasPrimaryOutput(recipe: RecipeDef, itemId: string): boolean {
  return recipe.outputs.some((outcome) =>
    outcome.outputs.some((output) => output.item === itemId && output.primary),
  );
}

/** 气体环境状态的中文标签。 */
export function gasEnvironmentLabel(kind: GasKind): string {
  switch (kind) {
    case 'inert_gas':
      return '稳定环境';
    case 'acid_gas':
      return '酸性环境';
    case 'water_vapor':
      return '湿润环境';
    case 'xiragen':
      return '息壤环境';
  }
}

/** 环境域类别的中文标签。 */
export function environmentKindLabel(kind: EnvironmentKind): string {
  switch (kind) {
    case 'inert_gas':
      return '惰气';
    case 'acid_gas':
      return '酸气';
    case 'water_vapor':
      return '水蒸气';
    case 'xiragen':
      return '息壤气';
  }
}

/** 阵列相位的中文标签。 */
export function formationPhaseLabel(phase: FormationPhase): string {
  if (phase === 'light') return '明';
  if (phase === 'dark') return '晦';
  return '衡';
}
