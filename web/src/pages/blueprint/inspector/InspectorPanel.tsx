/**
 * 右侧检视面板顶层分发壳：根据当前选中对象路由至建筑详情、路径详情或基地概览。
 */

import { Map as MapIcon } from 'lucide-react';
import { BUILDING_MAP, ITEM_MAP, RECIPE_INDEX } from '@/domain/catalogData';
import type { SelectionRef } from '@/domain/types';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useBlueprintViewStore } from '@/store/blueprintViewStore';
import { openEntity } from '@/store/entityNavStore';
import { PanelEmptyState } from '@/ui/PanelEmptyState';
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
  const baseLoading = useBlueprintStore((s) => s.baseLoading);
  const baseError = useBlueprintStore((s) => s.baseError);

  const selection = useBlueprintViewStore((s) => s.selection);
  const traceEnabled = useBlueprintViewStore((s) => s.traceEnabled);
  const setSelection = useBlueprintViewStore((s) => s.setSelection);
  const toggleTrace = useBlueprintViewStore((s) => s.toggleTrace);
  const focusCell = useBlueprintViewStore((s) => s.focusCell);

  if (!layout || !topology) {
    return (
      <PanelEmptyState
        code="INSPECTOR // STANDBY"
        icon={MapIcon}
        title={
          baseError
            ? '蓝图未能加载'
            : baseLoading
              ? '正在展开基地数据'
              : '等待基地就绪'
        }
        description={
          baseError
            ? '修复或重新加载蓝图后，此处将显示基地规格、校验报告与实体详情。'
            : '展开完成后点击画布建筑、传送带或管道，可在此查看实时连通与配方详情。'
        }
      />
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
      const instance =
        activeRegionId && activeZone
          ? { region: activeRegionId, zone: activeZone, index: building.index }
          : undefined;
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
          onOpenRecipe={(recipeId) =>
            openEntity({ kind: 'recipe', id: recipeId })
          }
          onOpenBuilding={(buildingId) =>
            openEntity({ kind: 'building', id: buildingId })
          }
          onInspectSelf={() =>
            openEntity({ kind: 'building', id: building.def.id, instance })
          }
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
      onOpenBuilding={(buildingId) =>
        openEntity({ kind: 'building', id: buildingId })
      }
    />
  );
}
