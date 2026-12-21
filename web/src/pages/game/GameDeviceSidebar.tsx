/**
 * 游戏设备侧栏：悬浮在主舞台右侧的设备/路径信息面板。
 *
 * 顶栏与蓝图页 `PageHeader` 同高，播放控制保持原位置；
 * 中段显示当前选中对象的身份与页签；
 * 建筑提供「运行 / 设备」页签，路径提供「运行 / 路径」页签。
 */

import { GitBranch, Route, X } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import {
  BELT_CAPACITY_PER_MIN,
  BUILDING_MAP,
  ITEM_MAP,
  PIPE_CAPACITY_PER_MIN,
  RECIPE_INDEX,
} from '@/domain/catalog/data';
import { formationBuildingId, formationBuildingTitle } from '@/domain/production/formations';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import { CATEGORY_STYLES, modeZh } from '@/domain/view/palette';
import type { StaticTopology } from '@/domain/layout/topology';
import type { SelectionRef } from '@/domain/model/catalog';
import { BuildingDetail } from '@/pages/blueprint/inspector/BuildingDetail';
import { PathDetail } from '@/pages/blueprint/inspector/PathDetail';
import { openEntity } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { SidePanel } from '@/ui/SidePanel';
import { Z_LAYER } from '@/ui/layers';
import { GameDeviceRuntimePanel } from './GameDeviceRuntimePanel';
import { GameFormationPanel } from './GameFormationPanel';
import { GamePathRuntimePanel } from './GamePathRuntimePanel';
import { GamePlaybackControls } from './GamePlaybackControls';

interface GameDeviceSidebarProps {
  /** 当前选中的画布对象（建筑、传送带段或高架管道段）。 */
  selection: SelectionRef;
  /** 当前基地布局，用于解析选中对象的身份。 */
  layout: ResolvedBaseLayout;
  /** 当前基地的静态拓扑，用于端口与上下游详情。 */
  topology: StaticTopology;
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

export function GameDeviceSidebar({
  selection,
  layout,
  topology,
  onClose,
  onSelect,
}: GameDeviceSidebarProps) {
  const [tab, setTab] = useState<SidebarTab>('run');
  const identity = resolveIdentity(selection, layout);
  if (!identity) return null;
  const { title, id, icon } = identity;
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

  return (
    <div
      className={`pointer-events-auto absolute inset-y-0 right-0 ${Z_LAYER.POPOVER} flex shadow-[-10px_0_30px_rgba(20,22,25,0.12)]`}
    >
      <SidePanel contentKey={`game-device:${selection.type}:${selection.index}`}>
        <div className="flex h-full min-h-0 flex-col">
          {/* 顶段：与蓝图页顶栏同高；播放控制保持原主舞台右上位置，左侧用中文点明用途 */}
          <header className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-border bg-card px-4">
            <span className="truncate text-sm font-semibold leading-none text-foreground">
              播放控制
            </span>
            <GamePlaybackControls className="shadow-none backdrop-blur-none" />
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
                type="button"
                role="tab"
                aria-selected={tab === 'run'}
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
                type="button"
                role="tab"
                aria-selected={tab === 'detail'}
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

          <div className="flex min-h-0 flex-1 flex-col">
            {tab === 'run' ? (
              building ? (
                <GameDeviceRuntimePanel building={building} layout={layout} />
              ) : segment ? (
                <GamePathRuntimePanel
                  segment={segment}
                  isPipe={selection.type === 'pipe'}
                />
              ) : formation ? (
                <GameFormationPanel formation={formation} mode="run" />
              ) : null
            ) : formation ? (
              <GameFormationPanel formation={formation} mode="detail" />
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
        </div>
      </SidePanel>
    </div>
  );
}
