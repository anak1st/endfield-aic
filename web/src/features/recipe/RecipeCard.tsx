/**
 * 单条配方的紧凑展示卡：设备/周期/输入输出/环境与激活消耗，物品条目点击可跳转详情。
 */

import { ArrowRight, Zap } from 'lucide-react';
import { Badge } from '@/ui/Badge';
import {
  amountPerMin,
  cyclesPerMin,
  environmentKindLabel,
  formationPhaseLabel,
  formationPhaseOf,
  recipeKindLabel,
} from '@/domain/recipes';
import { modeZh } from '@/domain/palette';
import type { BuildingDef, ItemDef, RecipeDef } from '@/domain/types';
import { ItemChip } from './ItemChip';
import { formatAmount, formatPerMin } from './format';

interface RecipeCardProps {
  recipe: RecipeDef;
  itemMap: Map<string, ItemDef>;
  buildingMap?: Map<string, BuildingDef>;
  onPickItem?: (itemId: string) => void;
}

/** 配方主设备的展示名：优先取建筑中文名，缺失时回退内部 ID。 */
function primaryBuildingLabel(
  recipe: RecipeDef,
  buildingMap: Map<string, BuildingDef> | undefined,
): string {
  const id = recipe.buildings[0];
  if (!id) return '未声明设备';
  return buildingMap?.get(id)?.name ?? id;
}

export function RecipeCard({
  recipe,
  itemMap,
  buildingMap,
  onPickItem,
}: RecipeCardProps) {
  const phase = formationPhaseOf(recipe);
  const power =
    typeof recipe.kind === 'object' && 'power_generation' in recipe.kind
      ? recipe.kind.power_generation.power_w
      : null;
  const environment = recipe.environment;
  const emitterName = environment
    ? (buildingMap?.get(environment.emitter)?.name ?? environment.emitter)
    : '';
  const perCycle = formatPerMin(cyclesPerMin(recipe));

  return (
    <div className="rounded-[2px] border border-border bg-card px-2 py-1.5">
      <div className="flex items-center justify-between gap-2">
        <span className="truncate text-2xs font-medium text-foreground">
          {recipe.name}
        </span>
        <span className="font-mono shrink-0 text-2xs text-muted-foreground">
          {formatAmount(recipe.duration_secs)}s
        </span>
      </div>

      <div className="mt-0.5 flex items-center gap-1 text-3xs text-muted-foreground">
        <Badge variant="secondary" className="px-1 py-0 text-3xs">
          {recipeKindLabel(recipe.kind)}
        </Badge>
        {phase && (
          <Badge variant="outline" className="px-1 py-0 text-3xs">
            {formationPhaseLabel(phase)}阵列
          </Badge>
        )}
        {recipe.building_mode && recipe.building_mode !== 'normal' && (
          <Badge variant="outline" className="px-1 py-0 text-3xs">
            {modeZh(recipe.building_mode)}
          </Badge>
        )}
        <span className="truncate">{primaryBuildingLabel(recipe, buildingMap)}</span>
        <span className="font-mono shrink-0">×{perCycle}/min</span>
        {power !== null && (
          <span className="ml-auto flex shrink-0 items-center gap-0.5 text-amber-700">
            <Zap className="h-3 w-3" />
            {power}W
          </span>
        )}
      </div>

      <div className="mt-1.5 flex flex-wrap items-center gap-1">
        {recipe.inputs.length > 0 ? (
          recipe.inputs.map((input) => (
            <ItemChip
              key={`in-${input.item}`}
              itemId={input.item}
              item={itemMap.get(input.item)}
              amount={input.amount}
              perMin={amountPerMin(recipe, input.amount)}
              tone="input"
              onPick={onPickItem}
            />
          ))
        ) : (
          <span className="text-3xs text-muted-foreground">无工艺输入</span>
        )}
        <ArrowRight className="h-3 w-3 shrink-0 text-muted-foreground" />
        {recipe.outputs.length > 0 ? (
          recipe.outputs.map((output) => (
            <ItemChip
              key={`out-${output.item}`}
              itemId={output.item}
              item={itemMap.get(output.item)}
              amount={output.amount}
              perMin={amountPerMin(recipe, output.amount)}
              tone="output"
              onPick={onPickItem}
            />
          ))
        ) : (
          <span className="text-3xs text-muted-foreground">无产物</span>
        )}
      </div>

      {(environment || recipe.activation_inputs.length > 0) && (
        <div className="mt-1 space-y-0.5 border-t border-border/60 pt-1 text-3xs text-muted-foreground">
          {environment && (
            <div className="truncate">
              环境：{environmentKindLabel(environment.kind)} · {emitterName} ×
              {environment.units}
            </div>
          )}
          {recipe.activation_inputs.length > 0 && (
            <div className="truncate">
              激活：
              {recipe.activation_inputs
                .map(
                  (input) =>
                    `${itemMap.get(input.item)?.name ?? input.item} ${formatPerMin(input.per_min)}/min`,
                )
                .join(' · ')}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
