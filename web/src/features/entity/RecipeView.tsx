/**
 * 配方实体视图：周期、模式、环境、输入输出与可执行设备，均可继续点击跳转。
 */

import { Cog } from 'lucide-react';
import { Badge } from '@/ui/Badge';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { Section } from '@/ui/Section';
import { modeZh } from '@/domain/view/palette';
import {
  environmentKindLabel,
  formationKindLabel,
  formationKindOf,
  recipeKindLabel,
} from '@/domain/production/recipes';
import { pushEntity } from '@/store/entityNavStore';
import { BUILDING_MAP, ITEM_MAP, RECIPE_INDEX } from '@/domain/catalog/data';
import { formatAmount } from '@/features/recipe/format';
import { BuildingChip } from '@/features/recipe/BuildingChip';
import { ItemChip } from '@/features/recipe/ItemChip';
import { EntityHeader } from './EntityHeader';
import { RecipeOutcomeList } from '@/features/recipe/RecipeOutcomeList';

interface RecipeViewProps {
  recipeId: string;
}

export function RecipeView({ recipeId }: RecipeViewProps) {
  const recipe = RECIPE_INDEX.byId.get(recipeId);

  if (!recipe) {
    return <p className="text-xs text-muted-foreground">未找到配方：{recipeId}</p>;
  }

  const formationKind = formationKindOf(recipe);
  const environment = recipe.environment;
  const formation = recipe.formation;
  const specs: KVEntry[] = [
    { label: '引入版本', value: recipe.introduced_in, mono: true },
  ];
  if (recipe.building_mode) {
    specs.push({ label: '运行模式', value: modeZh(recipe.building_mode) });
  }

  return (
    <div className="space-y-4">
      <EntityHeader
        icon={<Cog className="h-6 w-6 text-muted-foreground" />}
        iconClassName="border border-border bg-secondary/40"
        name={recipe.name}
        id={recipe.id}
        badges={
          <>
            <Badge variant="secondary">{recipeKindLabel(recipe.kind)}</Badge>
            {formationKind && (
              <Badge variant="formation">
                {formationKindLabel(formationKind)}阵转化
              </Badge>
            )}
            <Badge variant="outline">
              周期 {formatAmount(recipe.duration_secs)}s
            </Badge>
          </>
        }
      />

      <KVGrid entries={specs} />

      <div className="grid grid-cols-2 gap-4">
        <Section title="INPUTS // 工艺输入">
          {recipe.inputs.length > 0 ? (
            <div className="flex flex-wrap gap-1">
              {recipe.inputs.map((input) => (
                <ItemChip
                  key={input.item}
                  itemId={input.item}
                  item={ITEM_MAP.get(input.item)}
                  amount={input.amount}
                  tone="input"
                  onPick={(id) => pushEntity({ kind: 'item', id })}
                />
              ))}
            </div>
          ) : (
            <p className="text-3xs text-muted-foreground">无工艺输入</p>
          )}
        </Section>

        <Section title="OUTPUTS // 工艺产出">
          {recipe.outputs.length > 0 ? (
            <RecipeOutcomeList
              recipe={recipe}
              itemMap={ITEM_MAP}
              onPickItem={(id) => pushEntity({ kind: 'item', id })}
            />
          ) : (
            <p className="text-3xs text-muted-foreground">无工艺产出</p>
          )}
        </Section>
      </div>

      {recipe.activation_inputs.length > 0 && (
        <Section title="ACTIVATION // 激活消耗">
          <div className="flex flex-wrap gap-1">
            {recipe.activation_inputs.map((input) => (
              <ItemChip
                key={input.item}
                itemId={input.item}
                item={ITEM_MAP.get(input.item)}
                perMin={input.per_min}
                trailing="rate"
                tone="activation"
                prefix="激活"
                onPick={(id) => pushEntity({ kind: 'item', id })}
              />
            ))}
          </div>
        </Section>
      )}

      {environment && (
        <Section title="ENVIRONMENT // 气体环境">
          <div className="flex flex-wrap items-center gap-2 text-3xs text-muted-foreground">
            <span>
              {environmentKindLabel(environment.kind)} · {environment.units} 单位
            </span>
          </div>
        </Section>
      )}

      {formation && (
        <Section title="FORMATION // 阵列需求">
          <div className="flex flex-wrap items-center gap-2 text-3xs text-muted-foreground">
            <span>
              {formationKindLabel(formation.kind)}阵 · {formation.units} 阵列单位
            </span>
          </div>
        </Section>
      )}

      <Section title="BUILDINGS // 可执行设备">
        <div className="flex flex-wrap gap-1">
          {recipe.buildings.map((buildingId) => (
            <BuildingChip
              key={buildingId}
              buildingId={buildingId}
              building={BUILDING_MAP.get(buildingId)}
              onPick={(id) => pushEntity({ kind: 'building', id })}
            />
          ))}
        </div>
      </Section>
    </div>
  );
}
