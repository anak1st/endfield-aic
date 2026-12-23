/**
 * 游戏设备侧栏：悬浮在主舞台右侧的设备/路径信息面板。
 *
 * 顶栏与蓝图页 `PageHeader` 同高，播放控制保持原位置；
 * 中段显示当前选中对象的身份与页签；
 * 建筑提供「运行 / 设备」页签，路径提供「运行 / 路径」页签。
 */

import { GitBranch, Route, Trash2, X } from 'lucide-react';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import {
  BELT_CAPACITY_PER_MIN,
  BUILDING_MAP,
  ITEM_MAP,
  PIPE_CAPACITY_PER_MIN,
  RECIPE_INDEX,
} from '@/domain/catalog/data';
import { formationBuildingId, formationBuildingTitle } from '@/domain/production/formations';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import { isProtocolCoreRole } from '@/domain/view/deviceRuntime';
import { CATEGORY_STYLES, modeZh } from '@/domain/view/palette';
import type { StaticTopology } from '@/domain/layout/topology';
import type { SelectionRef } from '@/domain/model/viewport';
import { BuildingDetail } from '@/features/inspector/BuildingDetail';
import { PathDetail } from '@/features/inspector/PathDetail';
import { openEntity } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { SidePanel } from '@/ui/SidePanel';
import { Z_LAYER } from '@/ui/layers';
import { DeleteBuildingDialog, DeletePathDialog } from './DeleteTargetDialogs';
import { DeviceRuntimePanel } from './DeviceRuntimePanel';
import { FormationPanel } from './FormationPanel';
import { PathRuntimePanel } from './PathRuntimePanel';
import { PlaybackControls } from './PlaybackControls';

interface DeviceSidebarProps {
  /** 当前选中的画布对象（建筑、传送带段或高架管道段）。 */
  selection: SelectionRef;
  /** 当前基地布局，用于解析选中对象的身份。 */
  layout: ResolvedBaseLayout;
  /** 当前基地的静态拓扑，用于端口与上下游详情。 */
  topology: StaticTopology;
  /** 由外部快捷键递增的删除请求序号，触发打开对应的删除确认/选择弹窗。 */
  deleteRequestSeq?: number;
  /** 关闭侧栏。 */
  onClose: () => void;
  /** 跳转到相邻建筑或路径。 */
  onSelect: (selection: SelectionRef) => void;
}

type SidebarTab = 'run' | 'detail';

function resolveIdentity(
  selection: SelectionRef,
  layout: ResolvedBaseLayout,
): { title: string; id: string; icon: ReactNode } | null {
  if (selection.type === 'building') {
    const building = layout.buildings[selection.index];
    if (!building) return null;
    return {
      title: building.def.name,
      id: building.def.id,
      icon: (
        <BuildingIcon
          buildingId={building.def.id}
          alt={building.def.name}
          className="h-full w-full"
          fallbackIconClassName="h-4 w-4"
        />
      ),
    };
  }
  if (selection.type === 'belt') {
    if (!layout.belts[selection.index]) return null;
    return {
      title: '地面传送带',
      id: 'belt',
      icon: <Route className="h-4 w-4 text-foreground" />,
    };
  }
  if (selection.type === 'formation') {
    const formation = layout.formations[selection.index];
    if (!formation) return null;
    const buildingId = formationBuildingId(
      formation.theoreticalKind,
      formation.theoreticalLayers,
    );
    return {
      title: formationBuildingTitle(
        formation.theoreticalKind,
        formation.theoreticalLayers,
      ),
      id: buildingId,
      icon: (
        <BuildingIcon
          buildingId={buildingId}
          alt={formationBuildingTitle(
            formation.theoreticalKind,
            formation.theoreticalLayers,
          )}
          className="h-full w-full"
          fallbackIconClassName="h-4 w-4"
        />
      ),
    };
  }
  if (!layout.pipes[selection.index]) return null;
  return {
    title: '高架管道',
    id: 'pipe',
    icon: <GitBranch className="h-4 w-4 text-foreground" />,
  };
}

export function DeviceSidebar({
  selection,
  layout,
  topology,
  deleteRequestSeq = 0,
  onClose,
  onSelect,
}: DeviceSidebarProps) {
  const [tab, setTab] = useState<SidebarTab>('run');
  const [deleteDialogOpen, setDeleteDialogOpen] = useState(false);
  const [actionBusy, setActionBusy] = useState(false);
  const tabPrefix = useId();
  const deleteBuilding = useGameStore((s) => s.deleteBuilding);
  const deletePathCell = useGameStore((s) => s.deletePathCell);
  const deletePathSegment = useGameStore((s) => s.deletePathSegment);

  const identity = resolveIdentity(selection, layout);
  const isPath = selection.type === 'belt' || selection.type === 'pipe';
  const building =
    selection.type === 'building' ? layout.buildings[selection.index] : null;
  const formation =
    selection.type === 'formation' ? layout.formations[selection.index] : null;
  const segment =
    selection.type === 'belt'
      ? layout.belts[selection.index]
      : selection.type === 'pipe'
        ? layout.pipes[selection.index]
        : null;
  const link =
    selection.type === 'pipe'
      ? topology.pipeLinks.get(selection.index)
      : selection.type === 'belt'
        ? topology.beltLinks.get(selection.index)
        : undefined;

  const isCore = building ? isProtocolCoreRole(building.def.role) : false;
  const canOpenDeleteDialog = Boolean((building && !isCore) || (isPath && segment));

  // 切换选中对象时保留侧栏外框、顶栏与底栏静止，仅重置页签、删除弹窗与中间详情态
  const selectionIdentityKey =
    selection.type === 'building' && building
      ? `building:${building.def.id}:${building.x},${building.y}`
      : selection.type === 'belt' || selection.type === 'pipe'
        ? `${selection.type}:${selection.cell ? `${selection.cell[0]},${selection.cell[1]}` : selection.index}`
        : `${selection.type}:${selection.index}`;
  const prevSelectionKeyRef = useRef(selectionIdentityKey);
  useEffect(() => {
    if (prevSelectionKeyRef.current === selectionIdentityKey) return;
    prevSelectionKeyRef.current = selectionIdentityKey;
    setTab('run');
    setDeleteDialogOpen(false);
  }, [selectionIdentityKey]);

  const lastDeleteSeqRef = useRef(deleteRequestSeq);
  useEffect(() => {
    if (deleteRequestSeq === lastDeleteSeqRef.current) return;
    lastDeleteSeqRef.current = deleteRequestSeq;
    if (canOpenDeleteDialog) {
      setDeleteDialogOpen(true);
    }
  }, [deleteRequestSeq, canOpenDeleteDialog]);

  if (!identity) return null;
  const { title, id, icon } = identity;

  const pathCell: [number, number] | null =
    isPath && segment
      ? (selection.cell ??
        (segment.cells[0] ? [segment.cells[0].x, segment.cells[0].y] : null))
      : null;

  const runDeleteAction = async (fn: () => Promise<boolean>) => {
    if (actionBusy) return;
    setActionBusy(true);
    try {
      const ok = await fn();
      if (ok) {
        setDeleteDialogOpen(false);
        onClose();
      } else {
        setDeleteDialogOpen(false);
      }
    } finally {
      setActionBusy(false);
    }
  };

  const runTabId = `${tabPrefix}-tab-run`;
  const detailTabId = `${tabPrefix}-tab-detail`;
  const runPanelId = `${tabPrefix}-panel-run`;
  const detailPanelId = `${tabPrefix}-panel-detail`;

  return (
    <div
      className={`pointer-events-auto absolute inset-y-0 right-0 ${Z_LAYER.POPOVER} aic-drawer-in flex shadow-[-10px_0_30px_rgba(20,22,25,0.12)]`}
    >
      <SidePanel>
        <div className="flex h-full min-h-0 flex-col">
          {/* 顶段：与蓝图页顶栏同高；播放控制保持原主舞台右上位置，左侧用中文点明用途 */}
          <header className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-border bg-card px-4">
            <span className="truncate text-sm font-semibold leading-none text-foreground">
              播放控制
            </span>
            <PlaybackControls className="shadow-none backdrop-blur-none" />
          </header>

          {/* 中段：设备身份与页签；关闭按钮下移到设备名称右侧 */}
          <div className="shrink-0 border-b border-border px-4 pt-4">
            <div className="flex items-start gap-2 pb-3">
              <div className="flex min-w-0 flex-1 items-center gap-3">
                <div className="flex h-10 w-10 shrink-0 items-center justify-center border border-border bg-muted/40 p-0.5">
                  {icon}
                </div>
                <div className="min-w-0">
                  <div className="truncate text-sm font-semibold leading-tight text-foreground">
                    {title}
                  </div>
                  <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                    {id}
                  </div>
                </div>
              </div>
              <Button
                size="icon-sm"
                variant="ghost"
                className="shrink-0"
                title="关闭侧栏"
                aria-label="关闭侧栏"
                onClick={onClose}
              >
                <X className="h-3.5 w-3.5" />
              </Button>
            </div>
            <div
              role="tablist"
              aria-label={isPath ? '路径信息页签' : '设备信息页签'}
              className="flex items-center gap-5 text-xs"
            >
              <button
                id={runTabId}
                type="button"
                role="tab"
                aria-selected={tab === 'run'}
                aria-controls={runPanelId}
                className={`border-b-2 pb-2 transition-colors cursor-pointer ${
                  tab === 'run'
                    ? 'border-foreground font-semibold text-foreground'
                    : 'border-transparent text-muted-foreground hover:text-foreground'
                }`}
                onClick={() => setTab('run')}
              >
                运行
              </button>
              <button
                id={detailTabId}
                type="button"
                role="tab"
                aria-selected={tab === 'detail'}
                aria-controls={detailPanelId}
                className={`border-b-2 pb-2 transition-colors cursor-pointer ${
                  tab === 'detail'
                    ? 'border-foreground font-semibold text-foreground'
                    : 'border-transparent text-muted-foreground hover:text-foreground'
                }`}
                onClick={() => setTab('detail')}
              >
                {isPath ? '路径' : '设备'}
              </button>
            </div>
          </div>

          <div
            id={tab === 'run' ? runPanelId : detailPanelId}
            role="tabpanel"
            aria-labelledby={tab === 'run' ? runTabId : detailTabId}
            className="flex min-h-0 flex-1 flex-col"
          >
            {tab === 'run' ? (
              building ? (
                <DeviceRuntimePanel
                  key={selectionIdentityKey}
                  building={building}
                  layout={layout}
                />
              ) : segment ? (
                <PathRuntimePanel
                  segment={segment}
                  isPipe={selection.type === 'pipe'}
                />
              ) : formation ? (
                <FormationPanel formation={formation} mode="run" />
              ) : null
            ) : formation ? (
              <FormationPanel formation={formation} mode="detail" />
            ) : building ? (
              <div className="flex h-full min-h-0 flex-col">
                <div className="flex shrink-0 flex-wrap items-center gap-1 border-b border-border px-3 py-2">
                  <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
                    {CATEGORY_STYLES[building.def.category].label}
                  </Badge>
                  {building.def.modes.length > 1 && (
                    <Badge variant="outline" className="px-1.5 py-0 text-3xs">
                      {modeZh(building.mode)}模式
                    </Badge>
                  )}
                  {building.disabled && (
                    <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
                      手动停机
                    </Badge>
                  )}
                  {building.unpowered && (
                    <Badge variant="destructive" className="px-1.5 py-0 text-3xs">
                      未覆盖供电
                    </Badge>
                  )}
                </div>
                <div className="flex min-h-0 flex-1 flex-col">
                  <BuildingDetail
                    hideHeader
                    building={building}
                    layout={layout}
                    topology={topology}
                    itemMap={ITEM_MAP}
                    buildingMap={BUILDING_MAP}
                    recipeIndex={RECIPE_INDEX}
                    selection={selection}
                    onClose={onClose}
                    onJumpTo={onSelect}
                    onPickItem={(itemId) =>
                      openEntity({ kind: 'item', id: itemId })
                    }
                    onOpenRecipe={(recipeId) =>
                      openEntity({ kind: 'recipe', id: recipeId })
                    }
                    onOpenBuilding={(buildingId) =>
                      openEntity({ kind: 'building', id: buildingId })
                    }
                    onInspectSelf={() =>
                      openEntity({
                        kind: 'building',
                        id: building.def.id,
                        instance: {
                          region: layout.baseDef.region,
                          zone: layout.baseDef.zone,
                          index: building.index,
                        },
                      })
                    }
                  />
                </div>
              </div>
            ) : segment ? (
              <div className="flex h-full min-h-0 flex-col">
                <div className="flex shrink-0 flex-wrap items-center gap-1 border-b border-border px-3 py-2">
                  <Badge variant="outline" className="px-1.5 py-0 text-3xs">
                    输送上限{' '}
                    {selection.type === 'pipe'
                      ? PIPE_CAPACITY_PER_MIN
                      : BELT_CAPACITY_PER_MIN}{' '}
                    / min
                  </Badge>
                </div>
                <div className="flex min-h-0 flex-1 flex-col">
                  <PathDetail
                    hideHeader
                    isPipe={selection.type === 'pipe'}
                    segment={segment}
                    link={link}
                    layout={layout}
                    onClose={onClose}
                    onJumpTo={onSelect}
                  />
                </div>
              </div>
            ) : null}
          </div>

          {/* 底部固定危险操作区：与关闭按钮和页签物理隔离，避免误触 */}
          {(building || (isPath && segment && pathCell)) && (
            <footer className="shrink-0 border-t border-border bg-card px-4 py-2.5">
              <Button
                size="default"
                variant="outline"
                disabled={actionBusy || isCore}
                title={
                  isCore
                    ? '协议核心不可删除，每座基地必须保留一台'
                    : isPath
                      ? `删除${selection.type === 'pipe' ? '高架管道' : '地面传送带'} (Delete)`
                      : '删除设备 (Delete)'
                }
                onClick={() => setDeleteDialogOpen(true)}
                className={
                  isCore
                    ? 'w-full justify-center'
                    : 'w-full justify-center border-destructive/35 text-destructive hover:border-destructive/60 hover:bg-destructive/10 hover:text-destructive'
                }
              >
                <Trash2 className="h-3.5 w-3.5" />
                <span>
                  {isCore
                    ? '协议核心不可删除'
                    : isPath
                      ? selection.type === 'pipe'
                        ? '删除管道'
                        : '删除传送带'
                      : '删除设备'}
                </span>
              </Button>
            </footer>
          )}
        </div>
      </SidePanel>

      {building && !isCore && (
        <DeleteBuildingDialog
          open={deleteDialogOpen}
          building={building}
          busy={actionBusy}
          onOpenChange={setDeleteDialogOpen}
          onConfirm={() => {
            void runDeleteAction(() =>
              deleteBuilding({
                pos: [building.x, building.y],
                kind: building.def.id,
              }),
            );
          }}
        />
      )}

      {isPath && segment && pathCell && (
        <DeletePathDialog
          open={deleteDialogOpen}
          isPipe={selection.type === 'pipe'}
          segment={segment}
          cell={pathCell}
          busy={actionBusy}
          onOpenChange={setDeleteDialogOpen}
          onDeleteCell={() => {
            void runDeleteAction(() =>
              deletePathCell({
                channel: selection.type === 'pipe' ? 'pipe' : 'belt',
                cell: pathCell,
              }),
            );
          }}
          onDeleteSegment={() => {
            void runDeleteAction(() =>
              deletePathSegment({
                channel: selection.type === 'pipe' ? 'pipe' : 'belt',
                cell: pathCell,
              }),
            );
          }}
        />
      )}
    </div>
  );
}
