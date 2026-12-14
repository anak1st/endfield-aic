/**
 * 右侧检视面板顶层分发壳：根据当前选中对象路由至建筑详情、路径详情或基地概览。
 */

import { BUILDING_MAP, ITEM_MAP, RECIPE_INDEX } from '@/domain/catalogData';
import type { SelectionRef } from '@/domain/types';
import { useBlueprintStore } from '@/store/blueprintStore';
import { openEntity } from '@/store/entityNavStore';
import { useWorkspaceStore } from '@/store/workspaceStore';
import { BaseOverview } from './BaseOverview';
import { BuildingDetail } from './BuildingDetail';
import { PathDetail } from './PathDetail';
import { getSelectionFocusCell } from './Shared';

export function InspectorPanel() {
  const activeRegionId = useBlueprintStore((s) => s.activeRegionId);
  const activeZone = useBlueprintStore((s) => s.activeZone);
  const regionCache = useBlueprintStore((s) => s.regionCache);
  const layout = useBlueprintStore((s) => s.layout);
  const topology = useBlueprintStore((s) => s.topology);
  const selection = useWorkspaceStore((s) => s.selection);
  const traceEnabled = useWorkspaceStore((s) => s.traceEnabled);
  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const toggleTrace = useWorkspaceStore((s) => s.toggleTrace);
  const focusCell = useWorkspaceStore((s) => s.focusCell);

  if (!layout || !topology) {
    return (
      <aside className="flex h-full w-full items-center justify-center text-xs text-muted-foreground">
        等待加载基地数据...
      </aside>
    );
  }

  const jumpToRef = (ref: SelectionRef) => {
    setSelection(ref);
    const cell = getSelectionFocusCell(layout, ref);
    if (cell) focusCell(cell[0], cell[1]);
  };

  if (selection?.type === 'building') {
    const building = layout.buildings[selection.index];
    if (building) {
      return (
        <BuildingDetail
          key={`building:${selection.index}`}
          building={building}
          layout={layout}
          topology={topology}
          itemMap={ITEM_MAP}
          buildingMap={BUILDING_MAP}
          recipeIndex={RECIPE_INDEX}
          selection={selection}
          traceEnabled={traceEnabled}
          onClose={() => setSelection(null)}
          onToggleTrace={toggleTrace}
          onJumpTo={jumpToRef}
          onPickItem={(itemId) => openEntity({ kind: 'item', id: itemId })}
          onOpenRecipe={(recipeId) => openEntity({ kind: 'recipe', id: recipeId })}
          onOpenBuilding={(buildingId) => openEntity({ kind: 'building', id: buildingId })}
        />
      );
    }
  }

  if (selection?.type === 'belt' || selection?.type === 'pipe') {
    const isPipe = selection.type === 'pipe';
    const segment = isPipe
      ? layout.pipes[selection.index]
      : layout.belts[selection.index];
    const link = isPipe
      ? topology.pipeLinks.get(selection.index)
      : topology.beltLinks.get(selection.index);
    if (segment) {
      return (
        <PathDetail
          isPipe={isPipe}
          segment={segment}
          link={link}
          layout={layout}
          traceEnabled={traceEnabled}
          onClose={() => setSelection(null)}
          onToggleTrace={toggleTrace}
          onJumpTo={jumpToRef}
        />
      );
    }
  }

  const regionData = activeRegionId ? regionCache[activeRegionId] : undefined;
  const validation = regionData?.validations.find((v) => v.zone === activeZone);

  return (
    <BaseOverview
      key={activeZone ?? 'overview'}
      layout={layout}
      validation={validation}
      buildingMap={BUILDING_MAP}
      onFocusCell={focusCell}
    />
  );
}
