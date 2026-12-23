/**
 * 游戏主舞台（`/game`）：
 *
 * - 只承载已加载存档的实时基地舞台；未同步到会话时显示占位并回到独立首页；
 * - 单击画布任意对象（建筑 / 传送带段 / 高架管道段）展开右侧悬浮信息侧栏；
 *   同格存在多个可见对象时先弹出选择列表。
 */

import { ChartLine, Layers, Package, X } from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { BUILDING_MAP, REGION_MAP } from '@/domain/catalog/data';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import {
  type PathBendMode,
  type PathCellCheckResult,
  type PlannedPathResult,
  rotateSingleCellDirection,
} from '@/domain/layout/pathPlanner';
import type { PlacementCheckResult } from '@/domain/layout/placementCheck';
import type { Direction } from '@/domain/model/catalog';
import type { HoverInfo, SelectionRef } from '@/domain/model/viewport';
import {
  type BuildTool,
  getAvailablePathTools,
  isSameBuildTool,
} from '@/domain/view/buildCatalog';
import { isProtocolCoreRole } from '@/domain/view/deviceRuntime';
import { TopDownViewport } from '@/engine/TopDownViewport';
import type {
  BuildingGhostPreviewState,
  BuildingGhostSpec,
  PathGhostPreviewState,
  PathGhostSpec,
} from '@/engine/types';
import { SelectionPickerDialog } from '@/features/canvas/SelectionPickerDialog';
import { BottomHud } from '@/pages/game/BottomHud';
import { DeviceSidebar } from '@/pages/game/DeviceSidebar';
import { TopHud } from '@/pages/game/TopHud';
import { ProductionReportDialog } from '@/pages/game/ProductionReportDialog';
import { WarehouseDialog } from '@/pages/game/WarehouseDialog';
import { BLUEPRINTS_PATH, HOME_PATH } from '@/app/routes';
import { useDisplayPrefsStore } from '@/store/displayPrefsStore';
import { useEntityNavStore } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { useNavOriginStore } from '@/store/navOriginStore';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

/** 跨实时布局增量编辑不漂移的语义选中锚点。 */
type SelectionAnchor =
  | { type: 'building'; pos: [number, number]; kind: string }
  | { type: 'belt'; cell: [number, number] }
  | { type: 'pipe'; cell: [number, number] }
  | { type: 'formation'; rect: [number, number, number, number] };

/** 将画布选中引用转换为与数组下标无关的语义锚点。 */
function selectionToAnchor(
  layout: ResolvedBaseLayout,
  selection: SelectionRef | null,
): SelectionAnchor | null {
  if (!selection) return null;
  if (selection.type === 'building') {
    const building = layout.buildings[selection.index];
    return building
      ? { type: 'building', pos: [building.x, building.y], kind: building.def.id }
      : null;
  }
  if (selection.type === 'belt') {
    const seg = layout.belts[selection.index];
    const cell =
      selection.cell ??
      (seg?.cells[0] ? ([seg.cells[0].x, seg.cells[0].y] as [number, number]) : null);
    return seg && cell ? { type: 'belt', cell } : null;
  }
  if (selection.type === 'pipe') {
    const seg = layout.pipes[selection.index];
    const cell =
      selection.cell ??
      (seg?.cells[0] ? ([seg.cells[0].x, seg.cells[0].y] as [number, number]) : null);
    return seg && cell ? { type: 'pipe', cell } : null;
  }
  const formation = layout.formations[selection.index];
  return formation
    ? {
        type: 'formation',
        rect: [
          formation.rect.x,
          formation.rect.y,
          formation.rect.width,
          formation.rect.height,
        ],
      }
    : null;
}

/** 在最新布局中按语义锚点重新解析画布选中引用（删除或拆分后返回 `null`）。 */
function resolveAnchor(
  layout: ResolvedBaseLayout,
  anchor: SelectionAnchor | null,
): SelectionRef | null {
  if (!anchor) return null;
  if (anchor.type === 'building') {
    const index = layout.buildings.findIndex(
      (b) =>
        b.x === anchor.pos[0] &&
        b.y === anchor.pos[1] &&
        b.def.id === anchor.kind,
    );
    return index >= 0 ? { type: 'building', index } : null;
  }
  if (anchor.type === 'belt' || anchor.type === 'pipe') {
    const [x, y] = anchor.cell;
    if (x < 0 || y < 0 || x >= layout.width || y >= layout.height) return null;
    const flat = y * layout.width + x;
    const index =
      anchor.type === 'belt'
        ? layout.groundBeltAt[flat]
        : layout.pipeSegmentAt[flat];
    return index >= 0 ? { type: anchor.type, index, cell: anchor.cell } : null;
  }
  const index = layout.formations.findIndex(
    (f) =>
      f.rect.x === anchor.rect[0] &&
      f.rect.y === anchor.rect[1] &&
      f.rect.width === anchor.rect[2] &&
      f.rect.height === anchor.rect[3],
  );
  return index >= 0 ? { type: 'formation', index } : null;
}

/** 判断键盘事件是否落在可输入控件内。 */
function isEditableElement(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLSelectElement ||
    target.isContentEditable
  );
}

export function GamePage() {
  const navigate = useNavigate();
  const enterFromGame = useNavOriginStore((s) => s.enterFromGame);

  const session = useGameStore((s) => s.session);
  const sessionReady = useGameStore((s) => s.sessionReady);
  const layout = useGameStore((s) => s.layout);
  const topology = useGameStore((s) => s.topology);
  const layers = useGameStore((s) => s.layers);
  const cameraCommand = useGameStore((s) => s.cameraCommand);
  const warehouseOpen = useGameStore((s) => s.warehouseOpen);
  const entityOpen = useEntityNavStore((s) => s.stack.length > 0);
  const notice = useGameStore((s) => s.notice);
  const actionError = useGameStore((s) => s.actionError);
  const viewRegion = useGameStore((s) => s.viewRegion);
  const viewZone = useGameStore((s) => s.viewZone);

  const toggleWarehouse = useGameStore((s) => s.toggleWarehouse);
  const clearNotice = useGameStore((s) => s.clearNotice);
  const clearActionError = useGameStore((s) => s.clearActionError);
  const setInspect = useGameStore((s) => s.setInspect);
  const placeBuilding = useGameStore((s) => s.placeBuilding);
  const moveBuilding = useGameStore((s) => s.moveBuilding);
  const placePath = useGameStore((s) => s.placePath);

  const [hover, setHover] = useState<HoverInfo | null>(null);
  const renderFps = useDisplayPrefsStore((s) => s.renderFps);
  /** 当前单击选中的画布对象语义锚点（增删建筑或拆分路径后不会因下标变化串台）。 */
  const [selectedAnchor, setSelectedAnchor] = useState<SelectionAnchor | null>(
    null,
  );
  /** 键盘 Delete/Backspace 触发侧栏打开删除弹窗的递增序号。 */
  const [deleteRequestSeq, setDeleteRequestSeq] = useState(0);
  /** 同格多对象时的候选列表；非空时展示选择弹窗。 */
  const [picker, setPicker] = useState<SelectionRef[] | null>(null);
  /** 是否在画布上同时高亮当前选中设备的上下游链路（默认开启）。 */
  const [traceEnabled, setTraceEnabled] = useState(true);
  /** 是否显示局内生产报表。 */
  const [reportOpen, setReportOpen] = useState(false);
  /** 当前地图视角顺时针旋转角度（0 / 90 / 180 / 270）。 */
  const [viewRotation, setViewRotation] = useState(0);
  /** 底部设备栏当前激活的建造工具（独立带/管或单件设备）。 */
  const [buildTool, setBuildTool] = useState<BuildTool | null>(null);
  /** 当前放置建筑工具的顺时针旋转角度（0 / 90 / 180 / 270）。 */
  const [buildRot, setBuildRot] = useState(0);
  /** 长按已有建筑进入的移动/旋转编辑态。 */
  const [movingBuilding, setMovingBuilding] = useState<{
    pos: [number, number];
    kind: string;
    rot: number;
  } | null>(null);
  /** 画布幽灵在当前悬停格的实时坐标与合法性反馈。 */
  const [ghostPreview, setGhostPreview] =
    useState<BuildingGhostPreviewState | null>(null);
  /** 传送带/管道两步铺设态的已锚定起点格。 */
  const [pathStart, setPathStart] = useState<[number, number] | null>(null);
  /** 传送带/管道折线弯折顺序（R 切换）。 */
  const [pathBend, setPathBend] = useState<PathBendMode>('horizontal_first');
  /** 传送带/管道单格铺设时的默认出口朝向（R 旋转）。 */
  const [singleCellOut, setSingleCellOut] = useState<Direction>('east');
  /** 路径幽灵的实时预览反馈。 */
  const [pathPreview, setPathPreview] = useState<PathGhostPreviewState | null>(
    null,
  );
  const committingBuildRef = useRef(false);

  useEffect(() => {
    if (!notice) return;
    const timer = window.setTimeout(clearNotice, 3000);
    return () => window.clearTimeout(timer);
  }, [notice, clearNotice]);

  useEffect(() => {
    if (sessionReady && !session) {
      navigate(HOME_PATH, { replace: true });
    }
  }, [navigate, session, sessionReady]);

  // 切换存档、地区或基地后，旧的选中对象、建造工具与移动编辑态不再代表当前画布
  useEffect(() => {
    setHover(null);
    setSelectedAnchor(null);
    setPicker(null);
    setBuildTool(null);
    setBuildRot(0);
    setViewRotation(0);
    setMovingBuilding(null);
    setGhostPreview(null);
    setPathStart(null);
    setPathPreview(null);
    setInspect(null);
  }, [session?.session_id, viewRegion, viewZone, setInspect]);

  // 离开主舞台时停止检视，避免后台继续携带设备详情帧
  useEffect(() => () => setInspect(null), [setInspect]);

  // 切档或退出会话时关闭生产报表，避免下一次进入时意外弹出旧面板。
  useEffect(() => {
    setReportOpen(false);
  }, [session?.session_id]);

  /** 统一处理画布选中：同步本地语义锚点与服务端设备检视坐标。 */
  const applySelection = useCallback(
    (next: SelectionRef | null) => {
      setPicker(null);
      const anchor = layout ? selectionToAnchor(layout, next) : null;
      setSelectedAnchor(anchor);
      if (anchor?.type === 'building') {
        setInspect(anchor.pos);
      } else {
        setInspect(null);
      }
    },
    [layout, setInspect],
  );

  /** 统一处理底部建造工具切换：进入建造态时收起已有设备侧栏与移动态，避免状态冲突。 */
  const handleSelectBuildTool = useCallback(
    (tool: BuildTool | null) => {
      setMovingBuilding(null);
      setBuildTool(tool);
      setBuildRot(0);
      setPathStart(null);
      setPathPreview(null);
      if (tool !== null) {
        applySelection(null);
      }
    },
    [applySelection],
  );

  const inGame = Boolean(session && layout && topology);
  const selectedRef = useMemo(
    () => (inGame && layout ? resolveAnchor(layout, selectedAnchor) : null),
    [inGame, layout, selectedAnchor],
  );
  const sidebarOpen = selectedRef !== null;

  const regionDef = viewRegion ? REGION_MAP.get(viewRegion) : undefined;
  const regionFactories =
    session && viewRegion ? session.regions[viewRegion]?.bases : undefined;

  const movingResolved = useMemo(() => {
    if (!movingBuilding || !layout) return null;
    const hit = layout.buildings.find(
      (b) =>
        b.x === movingBuilding.pos[0] &&
        b.y === movingBuilding.pos[1] &&
        b.def.id === movingBuilding.kind,
    );
    return hit ?? null;
  }, [layout, movingBuilding]);

  // 若正在移动的建筑已被删除或位置失效，自动退出移动编辑态。
  useEffect(() => {
    if (movingBuilding && !movingResolved) {
      setMovingBuilding(null);
    }
  }, [movingBuilding, movingResolved]);

  /** 传给视口的当前建筑幽灵配置（移动态优先于新建态）。 */
  const buildingGhost: BuildingGhostSpec | null = useMemo(() => {
    if (!inGame) return null;
    if (movingBuilding && movingResolved) {
      return {
        def: movingResolved.def,
        rot: movingBuilding.rot,
        region: regionDef,
        regionFactories,
        movingIndex: movingResolved.index,
        mode: movingResolved.mode,
        formations: movingResolved.placement.formations,
      };
    }
    if (buildTool?.kind === 'building') {
      const def = BUILDING_MAP.get(buildTool.buildingId);
      if (!def) return null;
      return {
        def,
        rot: buildRot,
        region: regionDef,
        regionFactories,
      };
    }
    return null;
  }, [
    inGame,
    movingBuilding,
    movingResolved,
    buildTool,
    buildRot,
    regionDef,
    regionFactories,
  ]);

  /** 传给视口的当前路径铺设幽灵配置。 */
  const pathGhost: PathGhostSpec | null = useMemo(() => {
    if (!inGame || movingBuilding || buildTool?.kind !== 'path') return null;
    return {
      channel: buildTool.channel,
      start: pathStart,
      bend: pathBend,
      singleCellOut,
    };
  }, [inGame, movingBuilding, buildTool, pathStart, pathBend, singleCellOut]);

  /** 长按画布上已有建筑：附带选中该设备并进入移动/旋转编辑态。 */
  const handleLongPressBuilding = useCallback(
    (buildingIndex: number) => {
      if (!layout) return;
      const target = layout.buildings[buildingIndex];
      if (!target) return;
      setBuildTool(null);
      setBuildRot(0);
      setPathStart(null);
      setPathPreview(null);
      applySelection({ type: 'building', index: buildingIndex });
      setMovingBuilding({
        pos: [target.x, target.y],
        kind: target.def.id,
        rot: target.rot,
      });
    },
    [layout, applySelection],
  );

  /** 传送带/管道两步点击铺设：第一步锚定起点，第二步提交路径并自动释放起点以便继续铺设。 */
  const handleCommitPathStep = useCallback(
    async (
      cell: [number, number],
      planned: PlannedPathResult | null,
      startCheck: PathCellCheckResult,
    ) => {
      if (committingBuildRef.current) return;
      if (!pathStart) {
        if (!startCheck.ok) return;
        setPathStart(cell);
        return;
      }
      if (!planned || !planned.ok) return;
      committingBuildRef.current = true;
      try {
        const ok = await placePath({
          channel: planned.channel,
          dirIn: planned.dirIn,
          dirOut: planned.dirOut,
          pts: planned.pts,
        });
        if (ok) {
          setPathStart(null);
        }
      } finally {
        committingBuildRef.current = false;
      }
    },
    [pathStart, placePath],
  );

  /** 在放置态或移动态下左键单击画布提交落位。 */
  const handleCommitBuildingGhost = useCallback(
    async (pos: [number, number], check: PlacementCheckResult) => {
      if (committingBuildRef.current || !check.ok) return;

      if (movingBuilding && movingResolved) {
        const sameSpot =
          pos[0] === movingBuilding.pos[0] &&
          pos[1] === movingBuilding.pos[1] &&
          movingBuilding.rot === movingResolved.rot;
        if (sameSpot) {
          setMovingBuilding(null);
          return;
        }
        committingBuildRef.current = true;
        try {
          const ok = await moveBuilding({
            pos: movingBuilding.pos,
            kind: movingBuilding.kind,
            newPos: pos,
            newRot: movingBuilding.rot,
          });
          if (ok) {
            setMovingBuilding(null);
            setSelectedAnchor({
              type: 'building',
              pos,
              kind: movingBuilding.kind,
            });
            setInspect(pos);
          }
        } finally {
          committingBuildRef.current = false;
        }
        return;
      }

      if (buildTool?.kind === 'building') {
        committingBuildRef.current = true;
        try {
          await placeBuilding({
            kind: buildTool.buildingId,
            pos,
            rot: buildRot,
          });
        } finally {
          committingBuildRef.current = false;
        }
      }
    },
    [
      movingBuilding,
      movingResolved,
      buildTool,
      buildRot,
      moveBuilding,
      placeBuilding,
      setInspect,
    ],
  );

  // 局内键盘快捷键统一收口：
  // - Esc 按层级退出：弹窗/浮层 → 路径起点锚定 → 移动编辑态/建造模式 → 关闭设备侧栏 → 落回 Shell 打开主菜单；
  // - R 按上下文顺时针旋转 90°：移动态/放置态旋转建筑 → 已定起点路径切换弯折/单格朝向 → 其余画布态旋转整张地图视角。
  useEffect(() => {
    if (!inGame || warehouseOpen || reportOpen || picker || entityOpen) {
      return;
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || isEditableElement(event.target)) return;
      if (event.key === 'Escape') {
        if (
          document.querySelector(
            '[role="dialog"], [role="alertdialog"], [data-radix-popper-content-wrapper]',
          )
        ) {
          return;
        }
        if (movingBuilding) {
          event.preventDefault();
          event.stopImmediatePropagation();
          setMovingBuilding(null);
        } else if (pathStart) {
          event.preventDefault();
          event.stopImmediatePropagation();
          setPathStart(null);
        } else if (buildTool) {
          event.preventDefault();
          event.stopImmediatePropagation();
          setBuildTool(null);
        } else if (selectedAnchor) {
          event.preventDefault();
          event.stopImmediatePropagation();
          applySelection(null);
        }
        return;
      }
      if (
        (event.key === 'r' || event.key === 'R') &&
        !event.ctrlKey &&
        !event.metaKey &&
        !event.altKey
      ) {
        if (document.querySelector('[role="dialog"], [role="alertdialog"]')) {
          return;
        }
        event.preventDefault();
        if (movingBuilding) {
          setMovingBuilding((prev) =>
            prev ? { ...prev, rot: (prev.rot + 90) % 360 } : null,
          );
        } else if (buildTool?.kind === 'building') {
          setBuildRot((prev) => (prev + 90) % 360);
        } else if (buildTool?.kind === 'path' && pathStart) {
          if (pathPreview?.planned?.cells.length === 1) {
            setSingleCellOut((prev) => rotateSingleCellDirection(prev));
          } else {
            setPathBend((prev) =>
              prev === 'horizontal_first'
                ? 'vertical_first'
                : 'horizontal_first',
            );
          }
        } else {
          setViewRotation((prev) => (prev + 90) % 360);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [
    inGame,
    movingBuilding,
    buildTool,
    pathStart,
    pathPreview,
    selectedAnchor,
    applySelection,
    warehouseOpen,
    reportOpen,
    picker,
    entityOpen,
  ]);

  // 快捷切换独立线路工具：1 传送带，2 管道（仅支持管道的地区生效）。
  useEffect(() => {
    if (!inGame || warehouseOpen || reportOpen || picker) {
      return;
    }
    const regionDef = viewRegion ? REGION_MAP.get(viewRegion) : undefined;
    const availablePaths = getAvailablePathTools(regionDef);
    const onKeyDown = (event: KeyboardEvent) => {
      if (
        event.defaultPrevented ||
        event.ctrlKey ||
        event.metaKey ||
        event.altKey ||
        isEditableElement(event.target)
      ) {
        return;
      }
      if (event.key === '1' && availablePaths.includes('belt')) {
        event.preventDefault();
        const next: BuildTool = { kind: 'path', channel: 'belt' };
        handleSelectBuildTool(isSameBuildTool(buildTool, next) ? null : next);
      } else if (event.key === '2' && availablePaths.includes('pipe')) {
        event.preventDefault();
        const next: BuildTool = { kind: 'path', channel: 'pipe' };
        handleSelectBuildTool(isSameBuildTool(buildTool, next) ? null : next);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    inGame,
    viewRegion,
    buildTool,
    warehouseOpen,
    reportOpen,
    picker,
    handleSelectBuildTool,
  ]);

  // 选中可删除对象时，按 Delete/Backspace 弹出对应的删除确认或路径删除形式选择弹窗。
  useEffect(() => {
    if (!inGame || !layout || !selectedRef || warehouseOpen || reportOpen || picker) {
      return;
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (
        event.defaultPrevented ||
        event.ctrlKey ||
        event.metaKey ||
        event.altKey ||
        isEditableElement(event.target)
      ) {
        return;
      }
      if (event.key === 'Delete' || event.key === 'Backspace') {
        if (selectedRef.type === 'building') {
          const building = layout.buildings[selectedRef.index];
          if (!building || isProtocolCoreRole(building.def.role)) return;
          event.preventDefault();
          setDeleteRequestSeq((seq) => seq + 1);
        } else if (selectedRef.type === 'belt' || selectedRef.type === 'pipe') {
          event.preventDefault();
          setDeleteRequestSeq((seq) => seq + 1);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [inGame, layout, selectedRef, warehouseOpen, reportOpen, picker]);

  return (
    <div className="relative flex h-full w-full flex-1 overflow-hidden bg-background">
      {inGame && layout && topology ? (
        <>
          <div className="flex min-h-0 min-w-0 flex-1 overflow-hidden">
            <div className="relative min-w-0 flex-1">
              <TopDownViewport
                layout={layout}
                topology={topology}
                layers={layers}
                selection={selectedRef}
                traceEnabled={traceEnabled}
                viewRotation={viewRotation}
                liveSim
                maxFps={renderFps}
                cameraCommand={cameraCommand}
                buildingGhost={buildingGhost}
                onCommitBuildingGhost={(pos, check) => {
                  void handleCommitBuildingGhost(pos, check);
                }}
                onGhostPreviewChange={setGhostPreview}
                pathGhost={pathGhost}
                onCommitPathStep={(cell, planned, startCheck) => {
                  void handleCommitPathStep(cell, planned, startCheck);
                }}
                onPathPreviewChange={setPathPreview}
                onLongPressBuilding={handleLongPressBuilding}
                onSelect={(selection) => {
                  applySelection(selection);
                }}
                onSelectCandidates={setPicker}
                onHover={setHover}
              />
              <TopHud sidebarOpen={sidebarOpen} />

              {/* 建造 / 长按移动编辑态的单行实时操作提示条 */}
              {buildingGhost && (
                <div
                  role="status"
                  className={`pointer-events-none absolute left-1/2 top-14 -translate-x-1/2 ${Z_LAYER.HUD} flex items-center gap-2 rounded-[2px] border border-border bg-card px-3 py-1 text-xs text-foreground shadow-sm`}
                >
                  <span className="font-semibold">
                    {buildingGhost.movingIndex !== undefined ? '移动' : '摆放'}「
                    {buildingGhost.def.name}」
                  </span>
                  <span className="text-2xs text-muted-foreground">
                    R 旋转 ·{' '}
                    {buildingGhost.movingIndex !== undefined
                      ? '左键落位 · Esc 取消'
                      : '左键放置 · Esc 退出'}
                  </span>
                  {ghostPreview &&
                    (!ghostPreview.check.ok ||
                      ghostPreview.check.replacePath) && (
                      <span
                        className={cn(
                          'border-l border-border pl-2 text-2xs font-medium',
                          !ghostPreview.check.ok
                            ? 'text-destructive'
                            : 'text-amber-700',
                        )}
                      >
                        {!ghostPreview.check.ok
                          ? ghostPreview.check.reason
                          : `将打断并替换该格${ghostPreview.check.replacePath === 'pipe' ? '管道' : '传送带'}`}
                      </span>
                    )}
                </div>
              )}

              {/* 传送带 / 管道两步铺设态的单行实时操作提示条 */}
              {pathGhost && (
                <div
                  role="status"
                  className={`pointer-events-none absolute left-1/2 top-14 -translate-x-1/2 ${Z_LAYER.HUD} flex items-center gap-2 rounded-[2px] border border-border bg-card px-3 py-1 text-xs text-foreground shadow-sm`}
                >
                  <span className="font-semibold">
                    铺设{pathGhost.channel === 'pipe' ? '高架管道' : '传送带'}
                  </span>
                  {pathGhost.start ? (
                    <>
                      <span className="text-2xs text-muted-foreground">
                        {pathPreview?.planned?.awaitingDirection
                          ? '移动鼠标选择拉出方向 · Esc 重选起点'
                          : `${
                              pathPreview?.planned?.cells.length === 1
                                ? 'R 旋转方向'
                                : 'R 切换弯折'
                            } · 左键确认 · Esc 重选起点`}
                      </span>
                      {pathPreview?.planned &&
                        !pathPreview.planned.awaitingDirection &&
                        !pathPreview.planned.ok && (
                          <span className="border-l border-border pl-2 text-2xs font-medium text-destructive">
                            {pathPreview.planned.reason}
                          </span>
                        )}
                      {pathPreview?.planned?.ok &&
                        pathPreview.planned.bridgeCells.length > 0 && (
                          <span className="border-l border-border pl-2 text-2xs font-medium text-sky-700">
                            交叉处自动生成桥接器
                          </span>
                        )}
                    </>
                  ) : (
                    <>
                      <span className="text-2xs text-muted-foreground">
                        左键选起点 · Esc 退出
                      </span>
                      {pathPreview?.startCheck && !pathPreview.startCheck.ok && (
                        <span className="border-l border-border pl-2 text-2xs font-medium text-destructive">
                          {pathPreview.startCheck.reason}
                        </span>
                      )}
                    </>
                  )}
                </div>
              )}

              <BottomHud
                hover={hover}
                sidebarOpen={sidebarOpen}
                traceEnabled={traceEnabled}
                onToggleTrace={() => setTraceEnabled((value) => !value)}
                activeTool={buildTool}
                onSelectTool={handleSelectBuildTool}
              />

              {/* 局内左侧居中竖排快捷入口：仓库 / 报表 / 蓝图 */}
              <div
                className={`absolute left-4 top-1/2 -translate-y-1/2 ${Z_LAYER.HUD} flex flex-col gap-2`}
              >
                <button
                  type="button"
                  onClick={() => toggleWarehouse()}
                  title="打开当前地区仓库"
                  className={cn(
                    'group relative flex w-14 flex-col items-center gap-1.5 border bg-card/95 py-2.5 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors cursor-pointer',
                    warehouseOpen
                      ? 'border-foreground'
                      : 'border-border hover:border-foreground/60 hover:bg-card',
                  )}
                >
                  <span
                    className={cn(
                      'absolute inset-y-0 left-0 w-[2px] transition-colors',
                      warehouseOpen
                        ? 'bg-signal'
                        : 'bg-transparent group-hover:bg-signal',
                    )}
                  />
                  <span className="flex h-7 w-7 items-center justify-center border border-border bg-background transition-colors group-hover:border-foreground/50">
                    <Package className="h-4 w-4 text-foreground" />
                  </span>
                  <span className="text-2xs font-semibold leading-none tracking-wide">
                    仓库
                  </span>
                </button>

                <button
                  type="button"
                  aria-haspopup="dialog"
                  onClick={() => setReportOpen(true)}
                  title="打开生产报表（历史曲线 / 现状 / 理论）"
                  className="group relative flex w-14 flex-col items-center gap-1.5 border border-border bg-card/95 py-2.5 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/60 hover:bg-card cursor-pointer"
                >
                  <span className="absolute inset-y-0 left-0 w-[2px] bg-transparent transition-colors group-hover:bg-signal" />
                  <span className="flex h-7 w-7 items-center justify-center border border-border bg-background transition-colors group-hover:border-foreground/50">
                    <ChartLine className="h-4 w-4 text-foreground" />
                  </span>
                  <span className="text-2xs font-semibold leading-none tracking-wide">
                    报表
                  </span>
                </button>

                <button
                  type="button"
                  onClick={() => {
                    enterFromGame();
                    navigate(BLUEPRINTS_PATH);
                  }}
                  title="打开蓝图库"
                  className="group relative flex w-14 flex-col items-center gap-1.5 border border-border bg-card/95 py-2.5 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/60 hover:bg-card cursor-pointer"
                >
                  <span className="absolute inset-y-0 left-0 w-[2px] bg-transparent transition-colors group-hover:bg-signal" />
                  <span className="flex h-7 w-7 items-center justify-center border border-border bg-background transition-colors group-hover:border-foreground/50">
                    <Layers className="h-4 w-4 text-foreground" />
                  </span>
                  <span className="text-2xs font-semibold leading-none tracking-wide">
                    蓝图
                  </span>
                </button>
              </div>

              {sidebarOpen && selectedRef && layout && (
                <DeviceSidebar
                  key={`game-device:${selectedAnchor?.type}:${
                    selectedAnchor?.type === 'building'
                      ? `${selectedAnchor.kind}:${selectedAnchor.pos[0]},${selectedAnchor.pos[1]}`
                      : selectedAnchor?.type === 'belt' ||
                          selectedAnchor?.type === 'pipe'
                        ? `${selectedAnchor.cell[0]},${selectedAnchor.cell[1]}`
                        : selectedRef.index
                  }`}
                  selection={selectedRef}
                  layout={layout}
                  topology={topology}
                  deleteRequestSeq={deleteRequestSeq}
                  onClose={() => applySelection(null)}
                  onSelect={applySelection}
                />
              )}
              {layout && (
                <SelectionPickerDialog
                  layout={layout}
                  candidates={picker}
                  onOpenChange={(open) => {
                    if (!open) setPicker(null);
                  }}
                  onSelect={(next) => {
                    applySelection(next);
                  }}
                />
              )}
            </div>
          </div>

          <WarehouseDialog />
          <ProductionReportDialog
            open={reportOpen}
            onOpenChange={setReportOpen}
          />
        </>
      ) : (
        <div className="flex h-full w-full flex-1 items-center justify-center bg-background">
          {!sessionReady && (
            <span className="font-mono text-2xs text-muted-foreground">
              正在连接…
            </span>
          )}
        </div>
      )}

      {/* 轻量通知与错误浮条 */}
      {(notice || actionError) && (
        <div
          role={actionError ? 'alert' : 'status'}
          className={`fixed left-1/2 top-12 -translate-x-1/2 ${Z_LAYER.POPOVER} flex items-center gap-2 rounded-[2px] border px-3 py-1.5 text-xs shadow-md backdrop-blur-xs ${
            actionError
              ? 'border-destructive/50 bg-card text-destructive'
              : 'border-border bg-card/95 text-foreground'
          }`}
        >
          <span>{actionError ?? notice}</span>
          <button
            type="button"
            aria-label="关闭提示"
            onClick={() => {
              if (actionError) clearActionError();
              else clearNotice();
            }}
            className="text-muted-foreground hover:text-foreground cursor-pointer"
          >
            <X className="h-3 w-3" />
          </button>
        </div>
      )}
    </div>
  );
}
