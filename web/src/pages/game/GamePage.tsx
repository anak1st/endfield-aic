/**
 * 游戏主舞台（`/game`）：
 *
 * - 只承载已加载存档的实时基地舞台；未同步到会话时显示占位并回到独立首页；
 * - 单击画布任意对象（建筑 / 传送带段 / 高架管道段）展开右侧悬浮信息侧栏；
 *   同格存在多个可见对象时先弹出选择列表。
 */

import { ChartLine, Layers, Package, X } from 'lucide-react';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { useNavigate } from 'react-router';
import { REGION_MAP } from '@/domain/catalog/data';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import type { HoverInfo, SelectionRef } from '@/domain/model/viewport';
import {
  type BuildTool,
  getAvailablePathTools,
  isSameBuildTool,
} from '@/domain/view/buildCatalog';
import { isProtocolCoreRole } from '@/domain/view/deviceRuntime';
import { TopDownViewport } from '@/engine/TopDownViewport';
import { SelectionPickerDialog } from '@/features/canvas/SelectionPickerDialog';
import { BottomHud } from '@/pages/game/BottomHud';
import { DeviceSidebar } from '@/pages/game/DeviceSidebar';
import { TopHud } from '@/pages/game/TopHud';
import { ProductionReportDialog } from '@/pages/game/ProductionReportDialog';
import { WarehouseDialog } from '@/pages/game/WarehouseDialog';
import { BLUEPRINTS_PATH, HOME_PATH } from '@/app/routes';
import { useDisplayPrefsStore } from '@/store/displayPrefsStore';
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
  const notice = useGameStore((s) => s.notice);
  const actionError = useGameStore((s) => s.actionError);
  const viewRegion = useGameStore((s) => s.viewRegion);
  const viewZone = useGameStore((s) => s.viewZone);

  const toggleWarehouse = useGameStore((s) => s.toggleWarehouse);
  const clearNotice = useGameStore((s) => s.clearNotice);
  const clearActionError = useGameStore((s) => s.clearActionError);
  const setInspect = useGameStore((s) => s.setInspect);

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
  /** 底部设备栏当前激活的建造工具（独立带/管或单件设备）。 */
  const [buildTool, setBuildTool] = useState<BuildTool | null>(null);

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

  // 切换存档、地区或基地后，旧的选中对象与建造工具不再代表当前画布
  useEffect(() => {
    setHover(null);
    setSelectedAnchor(null);
    setPicker(null);
    setBuildTool(null);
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

  /** 统一处理底部建造工具切换：进入建造态时收起已有设备侧栏，避免选中态冲突。 */
  const handleSelectBuildTool = useCallback(
    (tool: BuildTool | null) => {
      setBuildTool(tool);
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

  // 持有建造工具时，按 Esc 优先退出当前建造模式，不穿透到主菜单。
  useEffect(() => {
    if (!inGame || !buildTool || warehouseOpen || reportOpen || picker) {
      return;
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.key !== 'Escape') return;
      event.preventDefault();
      setBuildTool(null);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [inGame, buildTool, warehouseOpen, reportOpen, picker]);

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
                viewRotation={0}
                liveSim
                maxFps={renderFps}
                cameraCommand={cameraCommand}
                onSelect={(selection) => {
                  applySelection(selection);
                }}
                onSelectCandidates={setPicker}
                onHover={setHover}
              />
              <TopHud sidebarOpen={sidebarOpen} />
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
