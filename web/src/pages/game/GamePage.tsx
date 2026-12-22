/**
 * 游戏主舞台（`/game`）：
 *
 * - 只承载已加载存档的实时基地舞台；未同步到会话时显示占位并回到独立首页；
 * - 单击画布任意对象（建筑 / 传送带段 / 高架管道段）展开右侧悬浮信息侧栏；
 *   同格存在多个可见对象时先弹出选择列表。
 */

import { ChartLine, Layers, Package, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import type { HoverInfo, SelectionRef } from '@/domain/model/viewport';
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

/** 判断当前选中引用是否仍对应当前布局中的对象。 */
function selectionExists(
  layout: ResolvedBaseLayout,
  selection: SelectionRef | null,
): selection is SelectionRef {
  if (!selection) return false;
  if (selection.type === 'building') {
    return Boolean(layout.buildings[selection.index]);
  }
  if (selection.type === 'belt') return Boolean(layout.belts[selection.index]);
  if (selection.type === 'pipe') return Boolean(layout.pipes[selection.index]);
  return Boolean(layout.formations[selection.index]);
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
  /** 当前单击选中的画布对象（建筑、传送带段或高架管道段）。 */
  const [inspected, setInspected] = useState<SelectionRef | null>(null);
  /** 同格多对象时的候选列表；非空时展示选择弹窗。 */
  const [picker, setPicker] = useState<SelectionRef[] | null>(null);
  /** 是否在画布上同时高亮当前选中设备的上下游链路（默认开启）。 */
  const [traceEnabled, setTraceEnabled] = useState(true);
  /** 是否显示局内生产报表。 */
  const [reportOpen, setReportOpen] = useState(false);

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

  // 切换存档、地区或基地后，旧的选中对象不再代表当前画布
  useEffect(() => {
    setHover(null);
    setInspected(null);
    setPicker(null);
    setInspect(null);
  }, [session?.session_id, viewRegion, viewZone, setInspect]);

  // 离开主舞台时停止检视，避免后台继续携带设备详情帧
  useEffect(() => () => setInspect(null), [setInspect]);

  // 切档或退出会话时关闭生产报表，避免下一次进入时意外弹出旧面板。
  useEffect(() => {
    setReportOpen(false);
  }, [session?.session_id]);

  /** 统一处理画布选中：同步本地选中对象与服务端设备检视坐标。 */
  const applySelection = (next: SelectionRef | null) => {
    setPicker(null);
    setInspected(next);
    if (next?.type === 'building' && layout) {
      const building = layout.buildings[next.index];
      setInspect(building ? [building.x, building.y] : null);
    } else {
      setInspect(null);
    }
  };

  const inGame = Boolean(session && layout && topology);
  const selectedRef =
    inGame && layout && selectionExists(layout, inspected) ? inspected : null;
  const sidebarOpen = selectedRef !== null;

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
                selection={inspected}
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
                  key={`game-device:${selectedRef.type}:${selectedRef.index}`}
                  selection={selectedRef}
                  layout={layout}
                  topology={topology}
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
