/**
 * 右侧检视面板顶层分发壳：根据当前选中对象路由至建筑详情、路径详情或基地概览。
 */

import type { SelectionRef } from '@/domain/types';
import { useCatalogStore } from '@/store/catalogStore';
import { openEntity } from '@/store/entityNavStore';
import { useWorkspaceStore } from '@/store/workspaceStore';
import { BaseOverview } from './BaseOverview';
import { BuildingDetail } from './BuildingDetail';
import { PathDetail } from './PathDetail';
import { getSelectionFocusCell } from './Shared';

export function InspectorPanel() {
  const activeRegionId = useCatalogStore((s) => s.activeRegionId);
  const activeZone = useCatalogStore((s) => s.activeZone);
  const regionCache = useCatalogStore((s) => s.regionCache);
  const layout = useCatalogStore((s) => s.activeLayout);
  const topology = useCatalogStore((s) => s.activeTopology);
  const itemMap = useCatalogStore((s) => s.itemMap);
  const buildingMap = useCatalogStore((s) => s.buildingMap);
  const recipeIndex = useCatalogStore((s) => s.recipeIndex);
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
          itemMap={itemMap}
          buildingMap={buildingMap}
          recipeIndex={recipeIndex}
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
      buildingMap={buildingMap}
      onFocusCell={focusCell}
    />
  );
}
