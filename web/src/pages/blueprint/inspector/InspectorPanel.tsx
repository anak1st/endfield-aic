/**
 * 右侧检视面板顶层分发壳：根据当前选中对象路由至建筑详情、路径详情或基地概览。
 */

import type { SelectionRef } from '@/domain/types';
import { ItemDetail } from '@/features/recipe/ItemDetail';
import { useWorkspaceStore } from '@/shell/workspaceStore';
import { BaseOverview } from './BaseOverview';
import { BuildingDetail } from './BuildingDetail';
import { PathDetail } from './PathDetail';
import { getSelectionFocusCell } from './Shared';

export function InspectorPanel() {
  const activeRegionId = useWorkspaceStore((s) => s.activeRegionId);
  const activeZone = useWorkspaceStore((s) => s.activeZone);
  const regionCache = useWorkspaceStore((s) => s.regionCache);
  const layout = useWorkspaceStore((s) => s.activeLayout);
  const topology = useWorkspaceStore((s) => s.activeTopology);
  const itemMap = useWorkspaceStore((s) => s.itemMap);
  const buildingMap = useWorkspaceStore((s) => s.buildingMap);
  const recipeIndex = useWorkspaceStore((s) => s.recipeIndex);
  const selection = useWorkspaceStore((s) => s.selection);
  const traceEnabled = useWorkspaceStore((s) => s.traceEnabled);
  const itemDetailId = useWorkspaceStore((s) => s.itemDetailId);
  const itemDetailHistory = useWorkspaceStore((s) => s.itemDetailHistory);
  const openItemDetail = useWorkspaceStore((s) => s.openItemDetail);
  const closeItemDetail = useWorkspaceStore((s) => s.closeItemDetail);
  const backItemDetail = useWorkspaceStore((s) => s.backItemDetail);
  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const toggleTrace = useWorkspaceStore((s) => s.toggleTrace);
  const focusCell = useWorkspaceStore((s) => s.focusCell);

  const detailItem = itemDetailId ? itemMap.get(itemDetailId) : undefined;
  if (detailItem) {
    return (
      <ItemDetail
        item={detailItem}
        index={recipeIndex}
        itemMap={itemMap}
        buildingMap={buildingMap}
        onPickItem={openItemDetail}
        onBack={itemDetailHistory.length > 0 ? backItemDetail : undefined}
        onClose={closeItemDetail}
      />
    );
  }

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
          onPickItem={openItemDetail}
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
