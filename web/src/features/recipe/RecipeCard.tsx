/**
 * 单条配方的紧凑展示卡。
 *
 * 结构固定为三段：设备 / 输入 / 输出，三段均可点击；
 * 空段用与物品条同高的占位符，保证标签与相邻内容对齐；
 * 周期与循环节拍单独成行并带标签，避免数字挤在一起失去语义。
 */

import { Cog, Zap } from 'lucide-react';
import { Badge } from '@/ui/Badge';
import {
  amountPerMin,
  cyclesPerMin,
  environmentKindLabel,
  formationKindLabel,
  formationKindOf,
  recipeKindLabel,
} from '@/domain/production/recipes';
import { modeZh } from '@/domain/view/palette';
import type { BuildingDef, ItemDef, RecipeDef } from '@/domain/model/catalog';
import { BuildingChip } from './BuildingChip';
import { ItemChip } from './ItemChip';
import { RecipeOutcomeList } from './RecipeOutcomeList';
import { formatAmount, formatPerMin } from './format';

interface RecipeCardProps {
  recipe: RecipeDef;
  itemMap: ReadonlyMap<string, ItemDef>;
  buildingMap?: ReadonlyMap<string, BuildingDef>;
  onPickItem?: (itemId: string) => void;
  /** 点击配方名称时进入配方详情；未提供时名称不可点击。 */
  onOpenRecipe?: (recipeId: string) => void;
  /** 点击设备名时进入设备详情；未提供时设备名不可点击。 */
  onOpenBuilding?: (buildingId: string) => void;
}

/** 标签与物品条共用行高，保证文字基线与右侧内容一致。 */
const LABEL_CLASS = 'flex h-6 items-center text-3xs text-muted-foreground';

/** 空段占位：与物品条同高，避免空行把卡片撑高或让标签悬空。 */
function EmptySlot() {
  return <span className="inline-flex h-6 items-center text-3xs text-muted-foreground/70">—</span>;
}

export function RecipeCard({
  recipe,
  itemMap,
  buildingMap,
  onPickItem,
  onOpenRecipe,
  onOpenBuilding,
}: RecipeCardProps) {
  const formationKind = formationKindOf(recipe);
  const power =
    typeof recipe.kind === 'object' && 'power_generation' in recipe.kind
      ? recipe.kind.power_generation.power_w
      : null;
  const environment = recipe.environment;
  const formation = recipe.formation;
  const cycles = formatPerMin(cyclesPerMin(recipe));
  const hasInputs =
    recipe.inputs.length > 0 || recipe.activation_inputs.length > 0;

  return (
    <div className="flex h-full flex-col rounded-[2px] border border-l-2 border-border border-l-foreground/60 bg-card px-2 py-1.5">
      <div className="flex min-h-5 min-w-0 items-center gap-1.5">
        <span className="inline-flex shrink-0 items-center gap-1 font-mono text-3xs uppercase tracking-wider text-muted-foreground">
          <Cog className="h-3 w-3" />
          配方
        </span>
        {onOpenRecipe ? (
          <button
            type="button"
            onClick={() => onOpenRecipe(recipe.id)}
            className="min-w-0 truncate text-left text-2xs font-medium text-foreground underline decoration-border underline-offset-2 hover:decoration-foreground cursor-pointer"
            title={`查看配方：${recipe.name}`}
          >
            {recipe.name}
          </button>
        ) : (
          <span className="truncate text-2xs font-medium text-foreground">
            {recipe.name}
          </span>
        )}
        <Badge variant="secondary" className="ml-auto">
          {recipeKindLabel(recipe.kind)}
        </Badge>
      </div>

      <div className="mt-1 grid grid-cols-[1.75rem_minmax(0,1fr)] items-start gap-x-1.5 gap-y-1">
        <span className={LABEL_CLASS}>设备</span>
        <div className="flex min-h-6 min-w-0 flex-wrap items-center gap-1">
          {recipe.buildings.length > 0 ? (
            recipe.buildings.map((buildingId) => (
              <BuildingChip
                key={buildingId}
                buildingId={buildingId}
                building={buildingMap?.get(buildingId)}
                onPick={onOpenBuilding}
                tone="muted"
              />
            ))
          ) : (
            <EmptySlot />
          )}
          {formationKind && (
            <Badge variant="formation">
              {formationKindLabel(formationKind)}阵
            </Badge>
          )}
          {environment && (
            <Badge variant="environment">
              环境·{environmentKindLabel(environment.kind)} ×{environment.units}
            </Badge>
          )}
          {formation && (
            <Badge variant="formation">
              阵列·{formationKindLabel(formation.kind)} ×{formation.units} 单位
            </Badge>
          )}
        </div>

        <span className={LABEL_CLASS}>输入</span>
        <div className="flex min-h-6 min-w-0 flex-wrap items-center gap-1">
          {hasInputs ? (
            <>
              {recipe.inputs.map((input) => (
                <ItemChip
                  key={`in-${input.item}`}
                  itemId={input.item}
                  item={itemMap.get(input.item)}
                  amount={input.amount}
                  perMin={amountPerMin(recipe, input.amount)}
                  tone="input"
                  onPick={onPickItem}
                />
              ))}
              {recipe.activation_inputs.map((input) => (
                <ItemChip
                  key={`act-${input.item}`}
                  itemId={input.item}
                  item={itemMap.get(input.item)}
                  perMin={input.per_min}
                  trailing="rate"
                  tone="activation"
                  prefix="激活"
                  onPick={onPickItem}
                />
              ))}
            </>
          ) : (
            <EmptySlot />
          )}
        </div>

        <span className={LABEL_CLASS}>输出</span>
        <div className="flex min-h-6 min-w-0 flex-wrap items-center gap-1.5">
          {recipe.outputs.length > 0 ? (
            <RecipeOutcomeList
              recipe={recipe}
              itemMap={itemMap}
              onPickItem={onPickItem}
            />
          ) : (
            <EmptySlot />
          )}
        </div>
      </div>

      <div className="mt-auto pt-1.5">
        <div className="flex min-h-5 flex-wrap items-center gap-x-3 gap-y-0.5 border-t border-border/60 pt-1.5 text-3xs text-muted-foreground">
          {recipe.building_mode && recipe.building_mode !== 'normal' && (
            <span>
              模式{' '}
              <span className="font-mono text-foreground">
                {modeZh(recipe.building_mode)}
              </span>
            </span>
          )}
          <span>
            周期 <span className="font-mono text-foreground">{formatAmount(recipe.duration_secs)}s</span>
          </span>
          <span>
            循环 <span className="font-mono text-foreground">{cycles}</span> 次/分
          </span>
          {power !== null && (
            <span className="inline-flex items-center gap-0.5 text-amber-700">
              <Zap className="h-3 w-3" />
              功率 {power}
            </span>
          )}
        </div>
      </div>
    </div>
  );
}
