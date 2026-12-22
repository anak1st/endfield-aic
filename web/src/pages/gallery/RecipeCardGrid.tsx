/**
 * 图鉴「配方」子页卡片网格：展示单条配方的工艺输入产出流、执行设备与周期节拍。
 */

import { ArrowRight, Sparkles, Trash2, Zap } from 'lucide-react';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import { modeZh } from '@/domain/view/palette';
import {
  cyclesPerMin,
  formationKindLabel,
  formationKindOf,
  formatChance,
  recipeMaintenanceLabel,
  recipeKindKey,
  recipeKindLabel,
  recipeOutcomeChance,
  recipePowerW,
} from '@/domain/production/recipes';
import type { BuildingDef, ItemDef, RecipeDef } from '@/domain/model/catalog';
import { formatAmount, formatPerMin } from '@/features/recipe/format';
import { Badge } from '@/ui/Badge';
import { AssetImage } from '@/ui/AssetImage';
import {
  GALLERY_CARD_HEIGHT_CLASS,
  RECIPE_KIND_ACCENT,
} from './galleryCardStyle';

interface RecipeCardGridProps {
  recipes: RecipeDef[];
  itemMap: ReadonlyMap<string, ItemDef>;
  buildingMap: ReadonlyMap<string, BuildingDef>;
  selectedId: string | null;
  onSelect: (recipe: RecipeDef) => void;
}

/** 缩略图右下角/右上角共用的数量与概率角标样式。 */
const THUMB_META_CLASS =
  'font-mono absolute bg-card/92 px-1 text-3xs leading-4 tabular-nums text-muted-foreground';

/** 配方卡片内单个物品的紧凑图标块。 */
function RecipeItemThumb({
  itemId,
  item,
  badgeText,
  chance = null,
  tone,
}: {
  itemId: string;
  item?: ItemDef;
  badgeText: string;
  chance?: number | null;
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
      className={`relative flex h-15 w-15 shrink-0 items-center justify-center rounded-[2px] border ${borderClass}`}
    >
      <AssetImage
        src={itemIconUrl(itemId)}
        alt={item?.name ?? itemId}
        className="h-full w-full object-contain"
        fallbackText=""
      />
      <span className={`${THUMB_META_CLASS} bottom-0 right-0`}>{badgeText}</span>
      {chance !== null && (
        <span className={`${THUMB_META_CLASS} right-0 top-0`}>
          {formatChance(chance)}
        </span>
      )}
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
    <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 xl:grid-cols-3">
      {recipes.map((recipe) => {
        const active = selectedId === recipe.id;
        const formationKind = formationKindOf(recipe);
        const powerW = recipePowerW(recipe);
        const emissionLabel = recipeMaintenanceLabel(recipe);
        const hasInputs =
          recipe.inputs.length > 0 || recipe.activation_inputs.length > 0;
        const cycles = formatPerMin(cyclesPerMin(recipe));

        return (
          <button
            key={recipe.id}
            type="button"
            aria-pressed={active}
            onClick={() => onSelect(recipe)}
            className={`flex flex-col rounded-[2px] border bg-card p-2.5 text-left transition-colors cursor-pointer ${GALLERY_CARD_HEIGHT_CLASS} ${
              active
                ? 'border-foreground shadow-[inset_0_0_0_1.5px_var(--signal)]'
                : 'border-border hover:border-foreground/40'
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <div className="flex items-center gap-2">
                  <span
                    className="h-2 w-2 shrink-0"
                    style={{
                      backgroundColor:
                        RECIPE_KIND_ACCENT[recipeKindKey(recipe.kind)],
                    }}
                  />
                  <span className="truncate text-2xs font-semibold text-foreground">
                    {recipe.name}
                  </span>
                </div>
                <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                  {recipe.id}
                </div>
              </div>
              <div className="flex shrink-0 items-center gap-1">
                {formationKind && (
                  <Badge variant="formation">
                    {formationKindLabel(formationKind)}阵
                  </Badge>
                )}
                <Badge variant="secondary">
                  {recipeKindLabel(recipe.kind)}
                </Badge>
              </div>
            </div>

            {/* 物料流：输入图标 → 输出图标或特殊结果（纯底色展台，无多余横线） */}
            <div className="mt-2.5 grid min-h-14 flex-1 grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-x-1.5 px-0 py-0">
              <div className="flex min-w-0 flex-wrap items-center justify-center gap-1.5">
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

              <ArrowRight aria-hidden className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />

              <div className="flex min-w-0 flex-wrap items-center justify-center gap-1.5">
                {recipe.outputs.length > 0 ? (
                  recipe.outputs.map((outcome, outcomeIndex) => {
                    const chance = recipeOutcomeChance(recipe, outcomeIndex);
                    return (
                      <div
                        key={`out-group-${outcomeIndex}`}
                        role="group"
                        aria-label={
                          chance === null
                            ? undefined
                            : `${formatChance(chance)} 概率的产出结果`
                        }
                        className={`flex min-w-0 flex-wrap items-center justify-end gap-1.5 ${
                          outcomeIndex > 0
                            ? 'border-l border-foreground/30 pl-1.5'
                            : ''
                        }`}
                      >
                        {outcome.outputs.map((output) => (
                          <RecipeItemThumb
                            key={`out-${output.item}-${outcomeIndex}`}
                            itemId={output.item}
                            item={itemMap.get(output.item)}
                            badgeText={`×${formatAmount(output.amount)}`}
                            chance={chance}
                            tone="output"
                          />
                        ))}
                      </div>
                    );
                  })
                ) : powerW !== null ? (
                  <span className="inline-flex h-6 items-center gap-1 rounded-[2px] border border-amber-500/40 bg-amber-500/10 px-2 font-mono text-2xs font-medium text-amber-700">
                    <Zap className="h-3.5 w-3.5" />
                    功率 {powerW}
                  </span>
                ) : emissionLabel ? (
                  <span className="inline-flex h-6 items-center gap-1 rounded-[2px] border border-border bg-card px-2 text-3xs text-foreground">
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
