/**
 * 配方实体视图：周期、模式、环境、输入输出与可执行设备，均可继续点击跳转。
 */

import { Cog } from 'lucide-react';
import { Badge } from '@/ui/Badge';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { Section } from '@/ui/Section';
import { modeZh } from '@/domain/palette';
import {
  environmentKindLabel,
  formationPhaseLabel,
  formationPhaseOf,
  recipeKindLabel,
} from '@/domain/recipes';
import { pushEntity } from '@/store/entityNavStore';
import { useCatalogStore } from '@/store/catalogStore';
import { formatAmount, formatPerMin } from '@/features/recipe/format';
import { BuildingChip } from '@/features/recipe/BuildingChip';
import { ItemChip } from '@/features/recipe/ItemChip';

interface RecipeViewProps {
  recipeId: string;
}

export function RecipeView({ recipeId }: RecipeViewProps) {
  const itemMap = useCatalogStore((s) => s.itemMap);
  const buildingMap = useCatalogStore((s) => s.buildingMap);
  const recipeIndex = useCatalogStore((s) => s.recipeIndex);
  const recipe = recipeIndex.byId.get(recipeId);

  if (!recipe) {
    return <p className="text-xs text-muted-foreground">未找到配方：{recipeId}</p>;
  }

  const phase = formationPhaseOf(recipe);
  const environment = recipe.environment;
  const specs: KVEntry[] = [
    { label: '引入版本', value: recipe.introduced_in, mono: true },
  ];
  if (recipe.building_mode) {
    specs.push({ label: '运行模式', value: modeZh(recipe.building_mode) });
  }

  return (
    <div className="space-y-4">
      <header className="flex items-stretch gap-3">
        <div className="flex w-14 shrink-0 items-center justify-center border border-border bg-secondary/40">
          <Cog className="h-6 w-6 text-muted-foreground" />
        </div>
        <div className="min-w-0">
          <h2 className="text-base font-semibold text-foreground">{recipe.name}</h2>
          <p className="font-mono text-3xs text-muted-foreground">{recipe.id}</p>
          <div className="mt-1.5 flex flex-wrap items-center gap-1">
            <Badge variant="secondary">{recipeKindLabel(recipe.kind)}</Badge>
            {phase && <Badge variant="outline">{formationPhaseLabel(phase)}阵列转化</Badge>}
            <Badge variant="outline">周期 {formatAmount(recipe.duration_secs)}s</Badge>
          </div>
        </div>
      </header>

      <KVGrid entries={specs} />

      <div className="grid grid-cols-2 gap-4">
        <Section title="INPUTS // 工艺输入" count={recipe.inputs.length}>
          {recipe.inputs.length > 0 ? (
            <div className="flex flex-wrap gap-1">
              {recipe.inputs.map((input) => (
                <ItemChip
                  key={input.item}
                  itemId={input.item}
                  item={itemMap.get(input.item)}
                  amount={input.amount}
                  tone="input"
                  dense
                  onPick={(id) => pushEntity({ kind: 'item', id })}
                />
              ))}
            </div>
          ) : (
            <p className="text-3xs text-muted-foreground">无工艺输入</p>
          )}
        </Section>

        <Section title="OUTPUTS // 工艺产出" count={recipe.outputs.length}>
          {recipe.outputs.length > 0 ? (
            <div className="flex flex-wrap gap-1">
              {recipe.outputs.map((output) => (
                <ItemChip
                  key={output.item}
                  itemId={output.item}
                  item={itemMap.get(output.item)}
                  amount={output.amount}
                  tone="output"
                  dense
                  onPick={(id) => pushEntity({ kind: 'item', id })}
                />
              ))}
            </div>
          ) : (
            <p className="text-3xs text-muted-foreground">无工艺产出</p>
          )}
        </Section>
      </div>

      {recipe.activation_inputs.length > 0 && (
        <Section title="ACTIVATION // 激活消耗" count={recipe.activation_inputs.length}>
          <div className="flex flex-wrap gap-1">
            {recipe.activation_inputs.map((input) => (
              <div
                key={input.item}
                className="flex w-full items-center justify-between gap-2 border border-border bg-background/60 px-2 py-1"
              >
                <ItemChip
                  itemId={input.item}
                  item={itemMap.get(input.item)}
                  dense
                  bordered={false}
                  onPick={(id) => pushEntity({ kind: 'item', id })}
                />
                <span className="font-mono shrink-0 text-3xs text-muted-foreground">
                  {formatPerMin(input.per_min)} / min
                </span>
              </div>
            ))}
          </div>
        </Section>
      )}

      {environment && (
        <Section title="ENVIRONMENT // 环境">
          <div className="flex flex-wrap items-center gap-2 text-3xs text-muted-foreground">
            <BuildingChip
              buildingId={environment.emitter}
              building={buildingMap.get(environment.emitter)}
              onPick={(id) => pushEntity({ kind: 'building', id })}
            />
            <span>
              {environmentKindLabel(environment.kind)} · {environment.units} 单位
            </span>
          </div>
        </Section>
      )}

      <Section title="BUILDINGS // 可执行设备" count={recipe.buildings.length}>
        <div className="flex flex-wrap gap-1">
          {recipe.buildings.map((buildingId) => (
            <BuildingChip
              key={buildingId}
              buildingId={buildingId}
              building={buildingMap.get(buildingId)}
              onPick={(id) => pushEntity({ kind: 'building', id })}
            />
          ))}
        </div>
      </Section>
    </div>
  );
}
