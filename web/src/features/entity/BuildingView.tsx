/**
 * 设备实体视图：属性、模式、端口摘要与候选配方；带实例时显示实例位置。
 */

import { Badge } from '@/ui/Badge';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { Section } from '@/ui/Section';
import { buildingIconUrl } from '@/domain/catalog';
import type { EntityInstanceRef } from '@/domain/entity';
import { CATEGORY_STYLES, modeZh } from '@/domain/palette';
import { recipesForBuilding } from '@/domain/recipes';
import { useCatalogStore } from '@/store/catalogStore';
import { pushEntity } from '@/store/entityNavStore';
import {
  EMPTY_BUILDING_RECIPES,
  RecipeList,
} from '@/features/recipe/RecipeList';
import { PortGroups } from './PortGroups';

interface BuildingViewProps {
  buildingId: string;
  instance?: EntityInstanceRef;
}

export function BuildingView({ buildingId, instance }: BuildingViewProps) {
  const itemMap = useCatalogStore((s) => s.itemMap);
  const buildingMap = useCatalogStore((s) => s.buildingMap);
  const recipeIndex = useCatalogStore((s) => s.recipeIndex);
  const def = buildingMap.get(buildingId);

  if (!def) {
    return <p className="text-xs text-muted-foreground">未找到设备：{buildingId}</p>;
  }

  const catStyle = CATEGORY_STYLES[def.category];
  const recipes = recipesForBuilding(recipeIndex, def.id);
  const ports = def.ports;
  const specs: KVEntry[] = [
    { label: '碰撞占地', value: `${def.width} × ${def.height}`, mono: true },
    { label: '运行模式', value: def.modes.map(modeZh).join(' / ') },
    { label: '引入版本', value: def.introduced_in, mono: true },
  ];

  return (
    <div className="space-y-4">
      <header className="flex items-stretch gap-3">
        <div className="flex w-14 shrink-0 items-center justify-center border border-border bg-muted/40 p-1">
          <img
            src={buildingIconUrl(def.id)}
            alt={def.name}
            className="h-full w-full object-contain"
          />
        </div>
        <div className="min-w-0">
          <h2 className="truncate text-base font-semibold text-foreground">{def.name}</h2>
          <p className="font-mono text-3xs text-muted-foreground">{def.id}</p>
          <div className="mt-1.5 flex flex-wrap items-center gap-1">
            <Badge variant="secondary">{catStyle.label}</Badge>
            <Badge variant="outline">
              {def.width} × {def.height}
            </Badge>
          </div>
        </div>
      </header>

      {instance && (
        <div className="border border-border bg-background/60 px-2 py-1.5">
          <span className="font-mono text-3xs text-muted-foreground">
            实例：{instance.region} / {instance.zone} · #{instance.index}
          </span>
        </div>
      )}

      <KVGrid entries={specs} />

      <Section title="RECIPE // 可执行配方" count={recipes.length}>
        <RecipeList
          recipes={recipes}
          itemMap={itemMap}
          buildingMap={buildingMap}
          columns={2}
          empty={EMPTY_BUILDING_RECIPES}
          onPickItem={(id) => pushEntity({ kind: 'item', id })}
          onOpenRecipe={(id) => pushEntity({ kind: 'recipe', id })}
          onOpenBuilding={(id) => pushEntity({ kind: 'building', id })}
        />
      </Section>

      {ports.length > 0 && (
        <Section title="PORTS // 物理端口" count={ports.length}>
          {instance && (
            <p className="mb-1 text-3xs text-muted-foreground">
              连线详情见画布检视
            </p>
          )}
          <PortGroups ports={ports} variant="dialog" />
        </Section>
      )}
    </div>
  );
}
