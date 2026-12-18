/**
 * 游戏阵列虚拟设备侧栏：显示 5×5 阵列区的理论/实际层数、运行状态与转化配方。
 */

import { BUILDING_MAP, RECIPE_INDEX } from '@/domain/catalogData';
import { formationBuildingId } from '@/domain/formations';
import type { ResolvedFormation } from '@/domain/geometry';
import { formationPhaseLabel, recipesForBuilding } from '@/domain/recipes';
import { simFrameBuffer } from '@/domain/simBuffer';
import { useGameStore } from '@/store/gameStore';
import { Badge } from '@/ui/Badge';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';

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
  const buildingId = formationBuildingId(theoretical.phase, theoretical.layers);
  const building = BUILDING_MAP.get(buildingId);
  const recipes = building
    ? recipesForBuilding(RECIPE_INDEX, buildingId, 'normal')
    : [];

  if (mode === 'detail') {
    return (
      <ScrollArea className="min-h-0 flex-1">
        <div className="space-y-4 p-3">
          <Section title="ARRAY // 阵列区">
            <div className="flex flex-wrap gap-1">
              <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
                5×5 阵列区
              </Badge>
              <Badge variant="outline" className="px-1.5 py-0 text-3xs">
                虚拟设备
              </Badge>
            </div>
            <p className="mt-2 text-2xs text-muted-foreground">
              阵列区由明晦炉 / 分影明晦炉的来源配置产生，不作为 1×1 实体放置；虚拟设备占地与影响范围以整片 5×5 阵列区为准。
            </p>
          </Section>

          <Section title="RECIPES // 转化配方">
            {recipes.length === 0 ? (
              <p className="text-2xs text-muted-foreground">暂无可执行的阵列转化配方。</p>
            ) : (
              <div className="space-y-1.5">
                {recipes.map((recipe) => (
                  <div
                    key={recipe.id}
                    className="border border-border bg-background/60 px-2 py-1.5 text-xs text-foreground"
                  >
                    {recipe.name}
                  </div>
                ))}
              </div>
            )}
          </Section>
        </div>
      </ScrollArea>
    );
  }

  return (
    <ScrollArea className="min-h-0 flex-1">
      <div className="space-y-4 p-3">
        <div className="flex flex-wrap items-center gap-1.5">
          <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
            5×5 阵列区
          </Badge>
          <Badge variant="outline" className="px-1.5 py-0 text-3xs">
            虚拟设备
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
              <span className="text-3xs text-muted-foreground">层数</span>
              <Badge
                variant="environment"
                title="实际层数 / 理论层数"
                className="px-1.5 py-0 text-3xs"
              >
                {formationPhaseLabel(displayPhase)} {actualLayers}/{theoretical.layers}
              </Badge>
            </div>
            <div className="flex items-center justify-between gap-2">
              <span className="text-3xs text-muted-foreground">影响传送带</span>
              <span className="font-mono text-3xs text-foreground">
                {frame ? frame.belt_cell_count : '—'} 格
              </span>
            </div>
          </div>
        </Section>
      </div>
    </ScrollArea>
  );
}
