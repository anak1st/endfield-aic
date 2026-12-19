/**
 * 选中 5×5 阵列虚拟设备时的右侧静态详情。
 */

import { X } from 'lucide-react';
import {
  BUILDING_MAP,
  ITEM_MAP,
  RECIPE_INDEX,
} from '@/domain/catalog/data';
import {
  formationBuildingId,
  formationBuildingTitle,
} from '@/domain/production/formations';
import type { ResolvedFormation } from '@/domain/layout/geometry';
import { CATEGORY_STYLES } from '@/domain/view/palette';
import { formationKindLabel, recipesForBuilding } from '@/domain/production/recipes';
import { RecipeList } from '@/features/recipe/RecipeList';
import { openEntity } from '@/store/entityNavStore';
import { Button } from '@/ui/Button';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Badge } from '@/ui/Badge';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';

interface FormationDetailProps {
  formation: ResolvedFormation;
  onClose: () => void;
}

export function FormationDetail({ formation, onClose }: FormationDetailProps) {
  const buildingId = formationBuildingId(
    formation.theoreticalKind,
    formation.theoreticalLayers,
  );
  const building = BUILDING_MAP.get(buildingId);
  const recipes = recipesForBuilding(RECIPE_INDEX, buildingId, 'normal');
  const entries: KVEntry[] = [
    { label: '类型', value: `${formationKindLabel(formation.theoreticalKind)}阵` },
    { label: '阶数', value: `${formation.theoreticalLayers} 阶`, mono: true },
    { label: '占地', value: '5 × 5 格', mono: true },
    { label: '位置', value: `[${formation.rect.x}, ${formation.rect.y}]`, mono: true },
  ];

  return (
    <div className="flex h-full w-full flex-col">
      <div className="border-b border-border px-3 py-2">
        <div className="flex items-start justify-between gap-2">
          <div className="flex min-w-0 items-center gap-2">
            <div className="flex h-10 w-10 shrink-0 items-center justify-center border border-border bg-muted/40 p-0.5">
              <BuildingIcon
                buildingId={buildingId}
                alt={formationBuildingTitle(
                  formation.theoreticalKind,
                  formation.theoreticalLayers,
                )}
                className="h-full w-full"
              />
            </div>
            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <span
                  className="h-2 w-2 shrink-0"
                  style={{
                    backgroundColor: building
                      ? CATEGORY_STYLES[building.category].accentCss
                      : undefined,
                  }}
                />
                <h2 className="truncate text-sm font-semibold text-foreground">
                  {formationBuildingTitle(
                    formation.theoreticalKind,
                    formation.theoreticalLayers,
                  )}
                </h2>
              </div>
              <p className="font-mono truncate text-3xs text-muted-foreground">
                {buildingId}
              </p>
            </div>
          </div>
          <Button
            size="icon-sm"
            variant="ghost"
            title="取消选中 (ESC)"
            aria-label="取消选中"
            onClick={onClose}
          >
            <X className="h-3.5 w-3.5" />
          </Button>
        </div>
        <div className="mt-1.5 flex flex-wrap items-center gap-1">
          <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
            {building ? CATEGORY_STYLES[building.category].label : '虚拟设备'}
          </Badge>
          <Badge variant="outline" className="px-1.5 py-0 text-3xs">
            5×5 阵列区
          </Badge>
        </div>
      </div>

      <ScrollArea className="min-h-0 flex-1">
        <div className="space-y-4 p-3">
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
