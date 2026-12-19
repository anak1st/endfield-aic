/**
 * 配方产出结果：固定配方直接展示物品条；随机配方按结果分组，概率写在每条物品按钮内部。
 *
 * 概率是整条结果的权重，不是每个物品各自独立概率；结果之间用一条竖线分隔，不再套卡片。
 */

import {
  amountPerMin,
  formatChance,
  recipeOutcomeChance,
} from '@/domain/production/recipes';
import type { ItemDef, RecipeDef } from '@/domain/model/catalog';
import { cn } from '@/ui/cn';
import { ItemChip } from './ItemChip';

interface RecipeOutcomeListProps {
  recipe: RecipeDef;
  itemMap: ReadonlyMap<string, ItemDef>;
  onPickItem?: (itemId: string) => void;
  className?: string;
}

export function RecipeOutcomeList({
  recipe,
  itemMap,
  onPickItem,
  className,
}: RecipeOutcomeListProps) {
  return (
    <div className={cn('flex min-w-0 flex-wrap items-center gap-x-1 gap-y-1', className)}>
      {recipe.outputs.map((outcome, outcomeIndex) => {
        const chance = recipeOutcomeChance(recipe, outcomeIndex);
        return (
          <div
            key={outcomeIndex}
            role="group"
            className={cn(
              'flex min-w-0 flex-wrap items-center gap-1',
              outcomeIndex > 0 && 'border-l border-border pl-1',
            )}
            aria-label={
              chance === null
                ? undefined
                : `${formatChance(chance)} 概率的产出结果`
            }
          >
            {outcome.outputs.map((output) => (
              <ItemChip
                key={`${outcomeIndex}-${output.item}`}
                itemId={output.item}
                item={itemMap.get(output.item)}
                amount={output.amount}
                perMin={amountPerMin(recipe, output.amount)}
                probability={chance}
                tone="output"
                onPick={onPickItem}
              />
            ))}
          </div>
        );
      })}
    </div>
  );
}
