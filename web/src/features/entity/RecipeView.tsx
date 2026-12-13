/**
 * 配方实体视图：周期、模式、环境、输入输出与可执行设备，均可继续点击跳转。
 */

import { Cog } from 'lucide-react';
import { Badge } from '@/ui/Badge';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { buildingIconUrl, itemIconUrl } from '@/domain/catalog';
import { modeZh } from '@/domain/palette';
import {
  environmentKindLabel,
  formationPhaseLabel,
  formationPhaseOf,
  recipeKindLabel,
} from '@/domain/recipes';
import { pushEntity } from '@/shell/overlayStore';
import { useWorkspaceStore } from '@/shell/workspaceStore';
import { formatAmount, formatPerMin } from '@/features/recipe/format';
import { EntitySection } from './EntitySection';

interface RecipeViewProps {
  recipeId: string;
}

export function RecipeView({ recipeId }: RecipeViewProps) {
  const itemMap = useWorkspaceStore((s) => s.itemMap);
  const buildingMap = useWorkspaceStore((s) => s.buildingMap);
  const recipeIndex = useWorkspaceStore((s) => s.recipeIndex);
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
      <EntitySection title="INPUTS // 工艺输入" count={recipe.inputs.length}>
        {recipe.inputs.length > 0 ? (
          <div className="flex flex-wrap gap-1">
            {recipe.inputs.map((input) => (
              <button
                key={input.item}
                type="button"
                onClick={() => pushEntity({ kind: 'item', id: input.item })}
                className="inline-flex items-center gap-1 border border-border bg-background/60 px-1.5 text-3xs leading-5 hover:bg-accent cursor-pointer"
                title={`查看物品：${itemMap.get(input.item)?.name ?? input.item}`}
              >
                <img
                  src={itemIconUrl(input.item)}
                  alt=""
                  className="h-3.5 w-3.5 object-contain"
                />
                <span>{itemMap.get(input.item)?.name ?? input.item}</span>
                <span className="font-mono text-3xs text-muted-foreground">
                  ×{formatAmount(input.amount)}
                </span>
              </button>
            ))}
          </div>
        ) : (
          <p className="text-3xs text-muted-foreground">无工艺输入</p>
        )}
      </EntitySection>

      <EntitySection title="OUTPUTS // 工艺产出" count={recipe.outputs.length}>
        {recipe.outputs.length > 0 ? (
          <div className="flex flex-wrap gap-1">
            {recipe.outputs.map((output) => (
              <button
                key={output.item}
                type="button"
                onClick={() => pushEntity({ kind: 'item', id: output.item })}
                className="inline-flex items-center gap-1 border border-border bg-card px-1.5 text-3xs leading-5 hover:bg-accent cursor-pointer"
                title={`查看物品：${itemMap.get(output.item)?.name ?? output.item}`}
              >
                <img
                  src={itemIconUrl(output.item)}
                  alt=""
                  className="h-3.5 w-3.5 object-contain"
                />
                <span>{itemMap.get(output.item)?.name ?? output.item}</span>
                <span className="font-mono text-3xs text-muted-foreground">
                  ×{formatAmount(output.amount)}
                </span>
              </button>
            ))}
          </div>
        ) : (
          <p className="text-3xs text-muted-foreground">无工艺产出</p>
        )}
      </EntitySection>
      </div>

      {recipe.activation_inputs.length > 0 && (
        <EntitySection title="ACTIVATION // 激活消耗" count={recipe.activation_inputs.length}>
          <div className="space-y-1 text-3xs text-muted-foreground">
            {recipe.activation_inputs.map((input) => (
              <button
                key={input.item}
                type="button"
                onClick={() => pushEntity({ kind: 'item', id: input.item })}
                className="flex w-full items-center justify-between gap-2 border border-border bg-background/60 px-2 py-1 text-left hover:bg-accent cursor-pointer"
              >
                <span className="flex min-w-0 items-center gap-1.5 text-foreground">
                  <img
                    src={itemIconUrl(input.item)}
                    alt=""
                    className="h-3.5 w-3.5 object-contain"
                  />
                  <span className="truncate">
                    {itemMap.get(input.item)?.name ?? input.item}
                  </span>
                </span>
                <span className="font-mono shrink-0">{formatPerMin(input.per_min)} / min</span>
              </button>
            ))}
          </div>
        </EntitySection>
      )}

      {environment && (
        <EntitySection title="ENVIRONMENT // 环境">
          <div className="flex flex-wrap items-center gap-2 text-3xs text-muted-foreground">
            <button
              type="button"
              onClick={() => pushEntity({ kind: 'building', id: environment.emitter })}
              className="inline-flex items-center gap-1.5 border border-border bg-card px-1.5 py-0.5 text-3xs text-foreground hover:bg-accent cursor-pointer"
              title={`查看设备：${buildingMap.get(environment.emitter)?.name ?? environment.emitter}`}
            >
              <img
                src={buildingIconUrl(environment.emitter)}
                alt=""
                className="h-4 w-4 object-contain"
              />
              <span>{buildingMap.get(environment.emitter)?.name ?? environment.emitter}</span>
            </button>
            <span>
              {environmentKindLabel(environment.kind)} · {environment.units} 单位
            </span>
          </div>
        </EntitySection>
      )}

      <EntitySection title="BUILDINGS // 可执行设备" count={recipe.buildings.length}>
        <div className="flex flex-wrap gap-1">
          {recipe.buildings.map((buildingId) => {
            const def = buildingMap.get(buildingId);
            return (
              <button
                key={buildingId}
                type="button"
                onClick={() => pushEntity({ kind: 'building', id: buildingId })}
                className="inline-flex items-center gap-1.5 border border-border bg-card px-1.5 py-0.5 text-3xs hover:bg-accent cursor-pointer"
                title={`查看设备：${def?.name ?? buildingId}`}
              >
                <img
                  src={buildingIconUrl(buildingId)}
                  alt=""
                  className="h-4 w-4 object-contain"
                />
                <span>{def?.name ?? buildingId}</span>
              </button>
            );
          })}
        </div>
      </EntitySection>
    </div>
  );
}
