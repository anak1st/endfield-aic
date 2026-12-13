/**
 * 设备实体视图：属性、模式、端口摘要与候选配方；带实例时可回定位到蓝图。
 */

import { Badge } from '@/ui/Badge';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { buildingIconUrl } from '@/domain/catalog';
import type { EntityInstanceRef } from '@/domain/entity';
import { CATEGORY_STYLES, directionZh, modeZh } from '@/domain/palette';
import { recipesForBuilding } from '@/domain/recipes';
import { pushEntity } from '@/shell/overlayStore';
import { useWorkspaceStore } from '@/shell/workspaceStore';
import { RecipeCard } from '@/features/recipe/RecipeCard';
import { EntitySection } from './EntitySection';

interface BuildingViewProps {
  buildingId: string;
  instance?: EntityInstanceRef;
}

export function BuildingView({ buildingId, instance }: BuildingViewProps) {
  const itemMap = useWorkspaceStore((s) => s.itemMap);
  const buildingMap = useWorkspaceStore((s) => s.buildingMap);
  const recipeIndex = useWorkspaceStore((s) => s.recipeIndex);
  const def = buildingMap.get(buildingId);

  if (!def) {
    return <p className="text-xs text-muted-foreground">未找到设备：{buildingId}</p>;
  }

  const catStyle = CATEGORY_STYLES[def.category];
  const recipes = recipesForBuilding(recipeIndex, def.id);
  const ports = def.ports;
  const beltPorts = ports.filter((port) => port.kind === 'belt').length;
  const pipePorts = ports.length - beltPorts;
  const specs: KVEntry[] = [
    { label: '碰撞占地', value: `${def.width} × ${def.height}`, mono: true },
    { label: '运行模式', value: def.modes.map(modeZh).join(' / ') },
    { label: '端口数量', value: `${ports.length} 个`, mono: true },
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

      <EntitySection title="RECIPE // 可执行配方" count={recipes.length}>
        {recipes.length > 0 ? (
          <div className="grid grid-cols-2 items-start gap-2">
            {recipes.map((recipe) => (
              <RecipeCard
                key={recipe.id}
                recipe={recipe}
                itemMap={itemMap}
                buildingMap={buildingMap}
                onPickItem={(id) => pushEntity({ kind: 'item', id })}
                onOpenRecipe={(id) => pushEntity({ kind: 'recipe', id })}
                onOpenBuilding={(id) => pushEntity({ kind: 'building', id })}
              />
            ))}
          </div>
        ) : (
          <p className="text-3xs text-muted-foreground">
            该设备没有配方类作业（物流、供电或仓储设备）。
          </p>
        )}
      </EntitySection>

      <EntitySection title="PORTS // 物理端口" count={ports.length}>
        <div className="mb-1 flex gap-2 text-3xs text-muted-foreground">
          <span>传送带 {beltPorts}</span>
          <span>管道 {pipePorts}</span>
          {instance && <span>· 详情见画布检视</span>}
        </div>
        <div className="space-y-1">
          {ports.slice(0, 8).map((port) => (
            <div
              key={`${port.x}-${port.y}-${port.dir}-${port.flow}`}
              className="flex items-center justify-between gap-2 border border-border bg-background/60 px-2 py-1 text-3xs"
            >
              <span>
                {port.kind === 'pipe' ? '管' : '带'}·
                {port.flow === 'input' ? '入' : port.flow === 'activation_input' ? '激活' : '出'}
              </span>
              <span className="font-mono text-muted-foreground">
                ({port.x},{port.y}) {directionZh(port.dir)}
              </span>
            </div>
          ))}
          {ports.length > 8 && (
            <div className="text-3xs text-muted-foreground">另有 {ports.length - 8} 个端口未列出</div>
          )}
        </div>
      </EntitySection>
    </div>
  );
}
