/**
 * 图鉴「配方」子页卡片网格：展示单条配方的工艺输入产出流、执行设备与周期节拍。
 */

import { ArrowRight, Sparkles, Trash2, Zap } from 'lucide-react';
import { itemIconUrl } from '@/domain/catalog';
import { modeZh } from '@/domain/palette';
import {
  cyclesPerMin,
  formationPhaseLabel,
  formationPhaseOf,
  formatChance,
  recipeEnvironmentEmissionLabel,
  recipeKindLabel,
  recipeOutputViews,
  recipePowerW,
} from '@/domain/recipes';
import type { BuildingDef, ItemDef, RecipeDef } from '@/domain/types';
import { formatAmount, formatPerMin } from '@/features/recipe/format';
import { Badge } from '@/ui/Badge';
import { ASSET_STAGE_STYLE, AssetImage } from './AssetImage';

interface RecipeCardGridProps {
  recipes: RecipeDef[];
  itemMap: ReadonlyMap<string, ItemDef>;
  buildingMap: ReadonlyMap<string, BuildingDef>;
  selectedId: string | null;
  onSelect: (recipe: RecipeDef) => void;
}

/** 配方卡片内单个物品的紧凑图标块。 */
function RecipeItemThumb({
  itemId,
  item,
  badgeText,
  tone,
}: {
  itemId: string;
  item?: ItemDef;
  badgeText: string;
  tone: 'input' | 'output' | 'activation';
}) {
  const borderClass =
    tone === 'output'
      ? 'border-foreground/30 bg-card'
      : tone === 'activation'
        ? 'border-amber-500/40 bg-amber-500/5'
        : 'border-border/80 bg-background/80';

  return (
    <div
      title={item?.name ?? itemId}
      className={`relative flex h-11 w-11 shrink-0 items-center justify-center border p-1 ${borderClass}`}
    >
      <AssetImage
        src={itemIconUrl(itemId)}
        alt={item?.name ?? itemId}
        className="h-full w-full object-contain"
        fallbackText=""
      />
      <span className="font-mono absolute bottom-0 right-0 bg-card/92 px-1 text-[10px] leading-tight text-foreground">
        {badgeText}
      </span>
    </div>
  );
}

/** 配方卡片执行设备的简短展示文案。 */
function formatBuildingNames(
  buildingIds: readonly string[],
  buildingMap: ReadonlyMap<string, BuildingDef>,
): string {
  if (buildingIds.length === 0) return '—';
  const names = buildingIds.map((id) => buildingMap.get(id)?.name ?? id);
  if (names.length <= 2) return names.join(' / ');
  return `${names[0]} 等 ${names.length} 种`;
}

export function RecipeCardGrid({
  recipes,
  itemMap,
  buildingMap,
  selectedId,
  onSelect,
}: RecipeCardGridProps) {
  if (recipes.length === 0) {
    return (
      <div className="flex h-64 items-center justify-center text-xs text-muted-foreground">
        当前筛选下没有匹配的配方
      </div>
    );
  }

  return (
    <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-4">
      {recipes.map((recipe) => {
        const active = selectedId === recipe.id;
        const phase = formationPhaseOf(recipe);
        const powerW = recipePowerW(recipe);
        const emissionLabel = recipeEnvironmentEmissionLabel(recipe);
        const hasInputs =
          recipe.inputs.length > 0 || recipe.activation_inputs.length > 0;
        const cycles = formatPerMin(cyclesPerMin(recipe));
        const outputs = recipeOutputViews(recipe);

        return (
          <button
            key={recipe.id}
            type="button"
            onClick={() => onSelect(recipe)}
            className={`flex flex-col border bg-card p-2.5 text-left transition-colors cursor-pointer ${
              active
                ? 'border-foreground shadow-[inset_0_0_0_1.5px_var(--signal)]'
                : 'border-border hover:border-foreground/40'
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <div className="truncate text-2xs font-semibold text-foreground">
                  {recipe.name}
                </div>
                <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                  {recipe.id}
                </div>
              </div>
              <div className="flex shrink-0 items-center gap-1">
                {phase && (
                  <Badge variant="outline">
                    {formationPhaseLabel(phase)}阵列
                  </Badge>
                )}
                <Badge variant="secondary">
                  {recipeKindLabel(recipe.kind)}
                </Badge>
              </div>
            </div>

            {/* 物料流：输入图标 → 输出图标或特殊结果（纯底色展台，无多余横线） */}
            <div
              className="mt-2.5 flex min-h-14 items-center gap-2 px-2.5 py-1.5"
              style={ASSET_STAGE_STYLE}
            >
              <div className="flex min-w-0 flex-1 flex-wrap items-center gap-1.5">
                {hasInputs ? (
                  <>
                    {recipe.inputs.map((input) => (
                      <RecipeItemThumb
                        key={`in-${input.item}`}
                        itemId={input.item}
                        item={itemMap.get(input.item)}
                        badgeText={`×${formatAmount(input.amount)}`}
                        tone="input"
                      />
                    ))}
                    {recipe.activation_inputs.map((input) => (
                      <RecipeItemThumb
                        key={`act-${input.item}`}
                        itemId={input.item}
                        item={itemMap.get(input.item)}
                        badgeText={`${formatPerMin(input.per_min)}/m`}
                        tone="activation"
                      />
                    ))}
                  </>
                ) : (
                  <span className="font-mono text-3xs text-muted-foreground">
                    无原料输入
                  </span>
                )}
              </div>

              <ArrowRight className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />

              <div className="flex shrink-0 flex-wrap items-center justify-end gap-1.5">
                {outputs.length > 0 ? (
                  outputs.map((output, index) => (
                    <RecipeItemThumb
                      key={`out-${output.item}-${index}`}
                      itemId={output.item}
                      item={itemMap.get(output.item)}
                      badgeText={`×${formatAmount(output.amount)}${output.chance !== null ? ` · ${formatChance(output.chance)}` : ''}`}
                      tone="output"
                    />
                  ))
                ) : powerW !== null ? (
                  <span className="inline-flex items-center gap-1 border border-amber-500/40 bg-amber-500/10 px-2 py-1 font-mono text-2xs font-medium text-amber-700">
                    <Zap className="h-3.5 w-3.5" />
                    {powerW}W
                  </span>
                ) : emissionLabel ? (
                  <span className="inline-flex items-center gap-1 border border-border bg-card px-2 py-1 text-3xs text-foreground">
                    <Sparkles className="h-3 w-3 text-muted-foreground" />
                    {emissionLabel}
                  </span>
                ) : (
                  <span className="inline-flex items-center gap-1 text-3xs text-muted-foreground">
                    <Trash2 className="h-3 w-3" />
                    消耗处理
                  </span>
                )}
              </div>
            </div>

            <div className="mt-2 flex flex-wrap items-center gap-x-1.5 gap-y-0.5 text-3xs text-muted-foreground">
              <span className="truncate text-foreground/85">
                {formatBuildingNames(recipe.buildings, buildingMap)}
              </span>
              {recipe.building_mode && recipe.building_mode !== 'normal' && (
                <>
                  <span>·</span>
                  <span>{modeZh(recipe.building_mode)}</span>
                </>
              )}
              <span className="ml-auto shrink-0 font-mono">
                {formatAmount(recipe.duration_secs)}s · {cycles}/分
              </span>
            </div>
          </button>
        );
      })}
    </div>
  );
}
