/**
 * 图鉴右侧检视面板的配方详情主体：展示产出预览、核心参数、工艺输入输出与可执行设备。
 */

import { Cog, GitFork, Sparkles, TableProperties, Zap } from 'lucide-react';
import { itemIconUrl } from '@/domain/catalog';
import { candidateRecipesForItem } from '@/domain/itemTree';
import { modeZh } from '@/domain/palette';
import {
  amountPerMin,
  cyclesPerMin,
  environmentKindLabel,
  formationPhaseLabel,
  formationPhaseOf,
  formatChance,
  recipeEnvironmentEmissionLabel,
  recipeKindLabel,
  recipeOutputViews,
  recipePrimaryOutput,
  recipePowerW,
} from '@/domain/recipes';
import type { BuildingDef, ItemDef, RecipeDef } from '@/domain/types';
import { BuildingChip } from '@/features/recipe/BuildingChip';
import { formatAmount, formatPerMin } from '@/features/recipe/format';
import { ItemChip } from '@/features/recipe/ItemChip';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { Section } from '@/ui/Section';
import { ASSET_STAGE_STYLE, AssetImage } from './AssetImage';

interface RecipeDetailBodyProps {
  recipe: RecipeDef;
  itemMap: ReadonlyMap<string, ItemDef>;
  buildingMap: ReadonlyMap<string, BuildingDef>;
  onPickItem: (itemId: string) => void;
  onOpenBuilding: (buildingId: string) => void;
  onOpenItemChain: (itemId: string) => void;
  onAnalyzeItem: (itemId: string) => void;
}

/** 预览区高度（与建筑、物品详情保持一致）。 */
const PREVIEW_HEIGHT = 128;

export function RecipeDetailBody({
  recipe,
  itemMap,
  buildingMap,
  onPickItem,
  onOpenBuilding,
  onOpenItemChain,
  onAnalyzeItem,
}: RecipeDetailBodyProps) {
  const phase = formationPhaseOf(recipe);
  const powerW = recipePowerW(recipe);
  const emissionLabel = recipeEnvironmentEmissionLabel(recipe);
  const cycles = formatPerMin(cyclesPerMin(recipe));
  const outputs = recipeOutputViews(recipe);
  const primaryOutputId = recipePrimaryOutput(recipe);
  const canTracePrimary =
    primaryOutputId !== null &&
    candidateRecipesForItem(primaryOutputId).length > 0;

  const specs: KVEntry[] = [
    {
      label: '配方大类',
      value: phase
        ? `${recipeKindLabel(recipe.kind)}（${formationPhaseLabel(phase)}阵列）`
        : recipeKindLabel(recipe.kind),
    },
    {
      label: '单次周期',
      value: `${formatAmount(recipe.duration_secs)}s · ${cycles} 次/分`,
      mono: true,
    },
    { label: '引入版本', value: recipe.introduced_in, mono: true },
  ];
  if (recipe.building_mode) {
    specs.push({ label: '运行模式', value: modeZh(recipe.building_mode) });
  }
  if (powerW !== null) {
    specs.push({ label: '发电功率', value: `${powerW} W`, mono: true });
  }
  if (emissionLabel) {
    specs.push({ label: '维持环境', value: emissionLabel });
  }

  return (
    <>
      <section>
        <div
          className="flex items-center justify-center gap-3 rounded-[2px] p-3"
          style={{ height: PREVIEW_HEIGHT, ...ASSET_STAGE_STYLE }}
        >
          {outputs.length > 0 ? (
            outputs.map((output, index) => {
              const item = itemMap.get(output.item);
              return (
                <button
                  key={`${output.item}-${index}`}
                  type="button"
                  title={`查看产出物品：${item?.name ?? output.item}`}
                  onClick={() => onPickItem(output.item)}
                  className="flex h-full max-w-24 flex-col items-center justify-center gap-1 cursor-pointer transition-transform hover:scale-105"
                >
                  <AssetImage
                    src={itemIconUrl(output.item)}
                    alt={item?.name ?? output.item}
                    className="h-20 w-20 object-contain"
                  />
                  <span className="font-mono bg-card/90 px-1.5 text-3xs text-foreground">
                    ×{formatAmount(output.amount)}
                    {output.chance !== null && ` · ${formatChance(output.chance)}`}
                  </span>
                </button>
              );
            })
          ) : powerW !== null ? (
            <div className="flex flex-col items-center gap-1.5 text-amber-700">
              <Zap className="h-9 w-9" />
              <span className="font-mono text-sm font-semibold">{powerW} W</span>
            </div>
          ) : emissionLabel ? (
            <div className="flex flex-col items-center gap-1.5 text-foreground">
              <Sparkles className="h-8 w-8 text-muted-foreground" />
              <span className="text-xs font-medium">{emissionLabel}</span>
            </div>
          ) : (
            <Cog className="h-9 w-9 text-muted-foreground" />
          )}
        </div>

        {canTracePrimary && primaryOutputId && (
          <div className="mt-2 grid grid-cols-2 gap-2">
            <Button
              size="default"
              variant="outline"
              onClick={() => onOpenItemChain(primaryOutputId)}
            >
              <GitFork className="h-3.5 w-3.5" />
              <span>横向合成树</span>
            </Button>
            <Button
              size="default"
              variant="signal"
              onClick={() => onAnalyzeItem(primaryOutputId)}
            >
              <TableProperties className="h-3.5 w-3.5" />
              <span>配方分析</span>
            </Button>
          </div>
        )}
      </section>

      <KVGrid entries={specs} />

      <Section title="INPUTS // 工艺输入">
        {recipe.inputs.length > 0 ? (
          <div className="flex flex-wrap gap-1.5">
            {recipe.inputs.map((input) => (
              <ItemChip
                key={input.item}
                itemId={input.item}
                item={itemMap.get(input.item)}
                amount={input.amount}
                perMin={amountPerMin(recipe, input.amount)}
                tone="input"
                onPick={onPickItem}
              />
            ))}
          </div>
        ) : (
          <p className="text-3xs text-muted-foreground">无工艺输入</p>
        )}
      </Section>

      {recipe.activation_inputs.length > 0 && (
        <Section title="ACTIVATION // 激活消耗">
          <div className="flex flex-wrap gap-1.5">
            {recipe.activation_inputs.map((input) => (
              <ItemChip
                key={input.item}
                itemId={input.item}
                item={itemMap.get(input.item)}
                perMin={input.per_min}
                trailing="rate"
                tone="activation"
                prefix="激活"
                onPick={onPickItem}
              />
            ))}
          </div>
        </Section>
      )}

      <Section title="OUTPUTS // 工艺产出">
        {outputs.length > 0 ? (
          <div className="flex flex-wrap gap-1.5">
            {outputs.map((output, index) => (
              <div key={`${output.item}-${index}`} className="inline-flex items-center gap-1">
                {output.chance !== null && (
                  <span className="font-mono text-3xs text-muted-foreground">
                    {formatChance(output.chance)}
                  </span>
                )}
                <ItemChip
                  itemId={output.item}
                  item={itemMap.get(output.item)}
                  amount={output.amount}
                  perMin={amountPerMin(recipe, output.amount)}
                  tone="output"
                  onPick={onPickItem}
                />
              </div>
            ))}
          </div>
        ) : (
          <p className="text-3xs text-muted-foreground">无物品产出</p>
        )}
      </Section>

      {recipe.environment && (
        <Section title="ENVIRONMENT // 环境需求">
          <div className="flex flex-wrap items-center gap-2 text-3xs text-muted-foreground">
            <span>
              {environmentKindLabel(recipe.environment.kind)} ·{' '}
              {recipe.environment.units} 单位
            </span>
          </div>
        </Section>
      )}

      <Section title="BUILDINGS // 可执行设备">
        <div className="flex flex-wrap gap-1.5">
          {recipe.buildings.map((buildingId) => (
            <BuildingChip
              key={buildingId}
              buildingId={buildingId}
              building={buildingMap.get(buildingId)}
              onPick={onOpenBuilding}
            />
          ))}
        </div>
      </Section>
    </>
  );
}
