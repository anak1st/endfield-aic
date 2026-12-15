/**
 * 游戏主舞台（`/`）：
 *
 * - 未加载存档时：呈现全屏游戏开始界面；
 * - 已加载存档时：挂载实时 2Hz 基地俯视画布、顶部弹性 HUD、底部遥测与右侧快捷入口（仓库 / 存档 / 蓝图）。
 */

import { Archive, Layers, Package, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router';
import type { HoverInfo } from '@/domain/types';
import { TopDownViewport } from '@/engine/TopDownViewport';
import { GameBottomHud } from '@/pages/game/GameBottomHud';
import { GameStartScreen } from '@/pages/game/GameStartScreen';
import { GameTopHud } from '@/pages/game/GameTopHud';
import { WarehouseDrawer } from '@/pages/game/WarehouseDrawer';
import { BLUEPRINTS_PATH, SAVES_PATH } from '@/shell/routes';
import { useGameStore } from '@/store/gameStore';
import { useOverlayStore } from '@/store/overlayStore';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

export function GamePage() {
  const navigate = useNavigate();
  const enterFromGame = useOverlayStore((s) => s.enterFromGame);

  const session = useGameStore((s) => s.session);
  const layout = useGameStore((s) => s.layout);
  const topology = useGameStore((s) => s.topology);
  const layers = useGameStore((s) => s.layers);
  const cameraCommand = useGameStore((s) => s.cameraCommand);
  const drawer = useGameStore((s) => s.drawer);
  const notice = useGameStore((s) => s.notice);
  const actionError = useGameStore((s) => s.actionError);

  const toggleDrawer = useGameStore((s) => s.toggleDrawer);
  const clearNotice = useGameStore((s) => s.clearNotice);
  const clearActionError = useGameStore((s) => s.clearActionError);

  const [zoomPercent, setZoomPercent] = useState(100);
  const [hover, setHover] = useState<HoverInfo | null>(null);

  useEffect(() => {
    if (!notice) return;
    const timer = window.setTimeout(clearNotice, 3000);
    return () => window.clearTimeout(timer);
  }, [notice, clearNotice]);

  const inGame = Boolean(session && layout && topology);

  return (
    <div className="relative flex h-full w-full flex-1 overflow-hidden bg-background">
      {inGame && layout && topology ? (
        <>
          <div className="relative h-full w-full flex-1">
            <TopDownViewport
              layout={layout}
              topology={topology}
              layers={layers}
              selection={null}
              traceEnabled={false}
              viewRotation={0}
              liveSim
              cameraCommand={cameraCommand}
              onSelect={() => {
                // Phase 2 在此接入单击已有设备直接弹出实时设备详情（普通模式无选中态）
              }}
              onHover={setHover}
              onZoomChange={setZoomPercent}
            />
            <GameTopHud />
            <GameBottomHud zoomPercent={zoomPercent} hover={hover} />
          </div>

          {/* 局内右侧居中竖排快捷入口：仓库 / 存档 / 蓝图 */}
          <div
            className={`fixed right-4 top-1/2 -translate-y-1/2 ${Z_LAYER.HUD} flex flex-col gap-2`}
          >
            <button
              type="button"
              onClick={() => toggleDrawer('warehouse')}
              title="打开当前地区仓库"
              className={cn(
                'group relative flex w-16 flex-col items-center gap-2 border bg-card/95 py-3 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors cursor-pointer',
                drawer === 'warehouse'
                  ? 'border-foreground'
                  : 'border-border hover:border-foreground/60 hover:bg-card',
              )}
            >
              <span
                className={cn(
                  'absolute inset-y-0 left-0 w-[2px] transition-colors',
                  drawer === 'warehouse'
                    ? 'bg-signal'
                    : 'bg-transparent group-hover:bg-signal',
                )}
              />
              <span className="flex h-8 w-8 items-center justify-center border border-border bg-background transition-colors group-hover:border-foreground/50">
                <Package className="h-4 w-4 text-foreground" />
              </span>
              <span className="text-2xs font-semibold leading-none tracking-wide">
                仓库
              </span>
            </button>

            <button
              type="button"
              onClick={() => {
                enterFromGame();
                navigate(SAVES_PATH);
              }}
              title="打开存档管理"
              className="group relative flex w-16 flex-col items-center gap-2 border border-border bg-card/95 py-3 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/60 hover:bg-card cursor-pointer"
            >
              <span className="absolute inset-y-0 left-0 w-[2px] bg-transparent transition-colors group-hover:bg-signal" />
              <span className="flex h-8 w-8 items-center justify-center border border-border bg-background transition-colors group-hover:border-foreground/50">
                <Archive className="h-4 w-4 text-foreground" />
              </span>
              <span className="text-2xs font-semibold leading-none tracking-wide">
                存档
              </span>
            </button>

            <button
              type="button"
              onClick={() => {
                enterFromGame();
                navigate(BLUEPRINTS_PATH);
              }}
              title="打开蓝图库"
              className="group relative flex w-16 flex-col items-center gap-2 border border-border bg-card/95 py-3 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/60 hover:bg-card cursor-pointer"
            >
              <span className="absolute inset-y-0 left-0 w-[2px] bg-transparent transition-colors group-hover:bg-signal" />
              <span className="flex h-8 w-8 items-center justify-center border border-border bg-background transition-colors group-hover:border-foreground/50">
                <Layers className="h-4 w-4 text-foreground" />
              </span>
              <span className="text-2xs font-semibold leading-none tracking-wide">
                蓝图
              </span>
            </button>
          </div>

          {drawer === 'warehouse' && <WarehouseDrawer />}
        </>
      ) : (
        <GameStartScreen />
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
