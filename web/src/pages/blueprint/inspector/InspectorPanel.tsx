/**
 * 右侧检视面板顶层分发壳：根据当前选中对象路由至建筑详情、路径详情或蓝图概览与使用建议。
 */

import { Map as MapIcon } from 'lucide-react';
import { BUILDING_MAP, ITEM_MAP, RECIPE_INDEX } from '@/domain/catalog/data';
import type { SelectionRef } from '@/domain/model/viewport';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useBlueprintViewStore } from '@/store/blueprintViewStore';
import { openEntity } from '@/store/entityNavStore';
import { PanelEmptyState } from '@/ui/PanelEmptyState';
import { Section } from '@/ui/Section';
import { BuildingDetail } from '@/features/inspector/BuildingDetail';
import { PathDetail } from '@/features/inspector/PathDetail';
import { getSelectionFocusCell } from '@/features/inspector/Shared';
import { BaseOverview } from './BaseOverview';
import { FormationDetail } from './FormationDetail';

export function InspectorPanel() {
  const activeDetail = useBlueprintStore((s) => s.activeDetail);
  const layout = useBlueprintStore((s) => s.layout);
  const topology = useBlueprintStore((s) => s.topology);
  const detailLoading = useBlueprintStore((s) => s.detailLoading);
  const detailError = useBlueprintStore((s) => s.detailError);

  const selection = useBlueprintViewStore((s) => s.selection);
  const setSelection = useBlueprintViewStore((s) => s.setSelection);
  const focusCell = useBlueprintViewStore((s) => s.focusCell);

  if (!layout || !topology) {
    return (
      <PanelEmptyState
        code="INSPECTOR // STANDBY"
        icon={MapIcon}
        title={
          detailError
            ? '蓝图未能加载'
            : detailLoading
              ? '正在展开蓝图数据'
              : '等待蓝图就绪'
        }
        description={
          detailError
            ? '修复或重新加载蓝图后，此处将显示规格、建议与实体详情。'
            : '展开完成后，点击画布上的建筑、传送带或管道，可在此查看连接关系与配方详情。'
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
      const intended = activeDetail?.blueprint.requirements?.intended;
      const instance = intended
        ? {
            region: intended.region,
            zone: intended.zone,
            index: building.index,
          }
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
          onClose={() => setSelection(null)}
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

  if (selection?.type === 'formation') {
    const formation = layout.formations[selection.index];
    if (formation) {
      return (
        <FormationDetail
          key={`formation:${selection.index}`}
          formation={formation}
          onClose={() => setSelection(null)}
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
          onClose={() => setSelection(null)}
          onJumpTo={jumpToRef}
        />
      );
    }
  }

  const req = activeDetail?.blueprint.requirements;
  const hasSuggestions = Boolean(
    req &&
      (req.core ||
        (req.initial_stock && Object.keys(req.initial_stock).length > 0) ||
        (req.stash && req.stash.length > 0) ||
        (req.boundary && req.boundary.length > 0)),
  );

  return (
    <div className="flex h-full flex-col overflow-hidden">
      <div className="min-h-0 flex-1 overflow-hidden">
        <BaseOverview
          key={activeDetail?.id ?? 'overview'}
          layout={layout}
          validation={activeDetail?.validation}
          buildingMap={BUILDING_MAP}
          onFocusCell={focusCell}
          onOpenBuilding={(buildingId) =>
            openEntity({ kind: 'building', id: buildingId })
          }
        />
      </div>
      {hasSuggestions && req && (
        <div className="shrink-0 border-t border-border bg-muted/25 px-4 py-3">
          <Section title="摆放与启动建议">
            <div className="space-y-1.5 text-xs text-muted-foreground">
              {req.core && (
                <button
                  type="button"
                  onClick={() => focusCell(req.core!.pos[0], req.core!.pos[1])}
                  className="flex w-full items-center justify-between rounded-[2px] border border-border bg-card px-2.5 py-1.5 text-left transition-colors hover:border-foreground/50 cursor-pointer"
                >
                  <span className="font-medium text-foreground">
                    建议协议核心位置
                  </span>
                  <span className="font-mono text-2xs">
                    ({req.core.pos[0]}, {req.core.pos[1]})
                    {req.core.rot ? ` · ${req.core.rot}°` : ''}
                  </span>
                </button>
              )}
              {req.boundary && req.boundary.length > 0 && (
                <div className="flex items-center justify-between px-1">
                  <span>外部液气 / 排污接口</span>
                  <span className="font-mono text-foreground">
                    {req.boundary.length} 处
                  </span>
                </div>
              )}
              {req.stash && req.stash.length > 0 && (
                <div className="flex items-center justify-between px-1">
                  <span>启动箱内预装建议</span>
                  <span className="font-mono text-foreground">
                    {req.stash.length} 台
                  </span>
                </div>
              )}
              {req.initial_stock &&
                Object.keys(req.initial_stock).length > 0 && (
                  <div className="flex items-center justify-between px-1">
                    <span>建议总仓启动底料</span>
                    <span className="font-mono text-foreground">
                      {Object.keys(req.initial_stock).length} 种
                    </span>
                  </div>
                )}
            </div>
          </Section>
        </div>
      )}
    </div>
  );
}
