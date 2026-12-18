/**
 * 游戏阵列虚拟设备侧栏：显示 5×5 阵列区的状态、运行通道与候选配方。
 */

import { BUILDING_MAP, ITEM_MAP, RECIPE_INDEX } from '@/domain/catalogData';
import {
  activeFormationRecipes,
  formationBuildingId,
} from '@/domain/formations';
import type { ResolvedFormation } from '@/domain/geometry';
import {
  SIM_TICKS_PER_SEC,
  type ChannelProgressFrame,
} from '@/domain/gameTypes';
import { CATEGORY_STYLES } from '@/domain/palette';
import { formationPhaseLabel, recipesForBuilding } from '@/domain/recipes';
import { simFrameBuffer } from '@/domain/simBuffer';
import { RecipeList } from '@/features/recipe/RecipeList';
import { openEntity } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Badge } from '@/ui/Badge';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import { ChannelProgressRow } from './GameDeviceRuntimePanel';

interface GameFormationPanelProps {
  formation: ResolvedFormation;
  mode: 'run' | 'detail';
}

/** 阵列虚拟设备的运行 / 静态详情。 */
export function GameFormationPanel({
  formation,
  mode,
}: GameFormationPanelProps) {
  useGameStore((state) => state.tick);
  const frame = simFrameBuffer.formations.find(
    (item) =>
      item.rect[0] === formation.rect.x &&
      item.rect[1] === formation.rect.y &&
      item.rect[2] === formation.rect.width &&
      item.rect[3] === formation.rect.height,
  );
  const theoretical = {
    phase: formation.theoreticalPhase,
    layers: formation.theoreticalLayers,
  };
  const actual = frame?.actual ?? null;
  const displayPhase = actual?.phase ?? theoretical.phase;
  const actualLayers = actual?.layers ?? 0;
  const detailPhase = actual?.phase ?? theoretical.phase;
  const detailLayers = actual?.layers ?? theoretical.layers;
  const buildingId = formationBuildingId(detailPhase, detailLayers);
  const building = BUILDING_MAP.get(buildingId);
  const recipes = building
    ? recipesForBuilding(RECIPE_INDEX, buildingId, 'normal')
    : [];
  const currentRecipes = activeFormationRecipes(
    [
      formation.rect.x,
      formation.rect.y,
      formation.rect.width,
      formation.rect.height,
    ],
    actual,
    simFrameBuffer.cellItems,
  );
  const channels: ChannelProgressFrame[] = currentRecipes.map((recipe) => {
    const total = Math.max(
      1,
      Math.round(recipe.duration_secs * SIM_TICKS_PER_SEC),
    );
    return {
      recipe: recipe.id,
      remaining_ticks: total - (simFrameBuffer.tick % total),
      total_ticks: total,
      blocked: false,
      stale: false,
    };
  });

  if (mode === 'detail') {
    const entries: KVEntry[] = [
      { label: '相位', value: formationPhaseLabel(detailPhase) },
      { label: '层数', value: String(detailLayers), mono: true },
      { label: '占地', value: '5 × 5 格', mono: true },
      {
        label: '位置',
        value: `[${formation.rect.x}, ${formation.rect.y}]`,
        mono: true,
      },
    ];
    return (
      <div className="flex h-full min-h-0 flex-col">
        <div className="flex shrink-0 flex-wrap items-center gap-1 border-b border-border px-3 py-2">
          <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
            {building ? CATEGORY_STYLES[building.category].label : '虚拟设备'}
          </Badge>
          <Badge variant="outline" className="px-1.5 py-0 text-3xs">
            5×5 阵列区
          </Badge>
        </div>
        <ScrollArea className="min-h-0 flex-1">
          <div className="space-y-3 p-3">
            <KVGrid entries={entries} />
            <Section title="RECIPE // 候选配方">
              <RecipeList
                recipes={recipes}
                itemMap={ITEM_MAP}
                buildingMap={BUILDING_MAP}
                limit={3}
                empty="暂无阵列转化配方"
                onPickItem={(itemId) =>
                  openEntity({ kind: 'item', id: itemId })
                }
                onOpenRecipe={(recipeId) =>
                  openEntity({ kind: 'recipe', id: recipeId })
                }
                onOpenBuilding={(buildingId) =>
                  openEntity({ kind: 'building', id: buildingId })
                }
              />
            </Section>
          </div>
        </ScrollArea>
      </div>
    );
  }

  return (
    <ScrollArea className="min-h-0 flex-1">
      <div className="space-y-4 p-3">
        <div className="flex flex-wrap items-center gap-1.5">
          <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
            5×5 阵列区
          </Badge>
          <Badge
            variant={actual ? 'success' : 'outline'}
            className="px-1.5 py-0 text-3xs"
          >
            {actual ? '运行中' : '未运行'}
          </Badge>
        </div>

        <Section title="ARRAY // 阵列状态">
          <div className="space-y-2 border border-border bg-background/60 p-2.5">
            <div className="flex items-center justify-between gap-2">
              <span className="text-3xs text-muted-foreground">
                相位与层数
              </span>
              <Badge
                variant="environment"
                title="实际层数 / 理论层数"
                className="px-1.5 py-0 text-3xs"
              >
                {formationPhaseLabel(displayPhase)} {actualLayers}/
                {theoretical.layers}
              </Badge>
            </div>
            <div className="flex items-center justify-between gap-2">
              <span className="text-3xs text-muted-foreground">
                影响传送带
              </span>
              <span className="font-mono text-3xs text-foreground">
                {frame ? frame.belt_cell_count : '—'} 格
              </span>
            </div>
          </div>
        </Section>

        <Section title="CHANNEL // 运行通道">
          {channels.length === 0 ? (
            <p className="text-2xs text-muted-foreground">
              当前没有正在运行的配方。
            </p>
          ) : (
            <div className="space-y-1.5">
              {channels.map((channel, index) => (
                <ChannelProgressRow
                  key={`${channel.recipe}-${index}`}
                  channel={channel}
                  interpolate={actual !== null}
                />
              ))}
            </div>
          )}
        </Section>
      </div>
    </ScrollArea>
  );
}
