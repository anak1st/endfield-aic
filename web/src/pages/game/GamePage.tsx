/**
 * 游戏主舞台（`/`）：
 *
 * - 挂载实时 2Hz 基地俯视画布（近景图标 / 远景色块 LOD 在途物品渲染）；
 * - 顶部悬浮控制条（存档、地区/基地切换、时钟、暂停与 1x/2x/4x 倍速、实时电网）；
 * - 右侧竖排快捷入口（仓库、存档、蓝图）与按需滑出抽屉；
 * - 未加载存档时呈现干净的启航面板，一键继续上次存档或开新局。
 */

import { Archive, Layers, Menu, Package, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router';
import type { HoverInfo } from '@/domain/types';
import { TopDownViewport } from '@/engine/TopDownViewport';
import { GameBottomHud } from '@/pages/game/GameBottomHud';
import { GameStageEmpty } from '@/pages/game/GameStageEmpty';
import { GameTopHud } from '@/pages/game/GameTopHud';
import { SavesDrawer } from '@/pages/game/SavesDrawer';
import { WarehouseDrawer } from '@/pages/game/WarehouseDrawer';
import { BLUEPRINTS_PATH } from '@/shell/routes';
import { useGameStore } from '@/store/gameStore';
import { useOverlayStore } from '@/store/overlayStore';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

/** 主舞台极简工程网格底纹（未加载游戏时展示）。 */
const STAGE_GRID_STYLE = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.045) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.045) 1px, transparent 1px)',
  backgroundSize: '32px 32px',
};

export function GamePage() {
  const navigate = useNavigate();
  const openMenu = useOverlayStore((s) => s.openMenu);
  const enterFromGame = useOverlayStore((s) => s.enterFromGame);

  const session = useGameStore((s) => s.session);
  const layout = useGameStore((s) => s.layout);
  const topology = useGameStore((s) => s.topology);
  const layers = useGameStore((s) => s.layers);
  const cameraCommand = useGameStore((s) => s.cameraCommand);
  const drawer = useGameStore((s) => s.drawer);
  const notice = useGameStore((s) => s.notice);
  const actionError = useGameStore((s) => s.actionError);

  const connect = useGameStore((s) => s.connect);
  const disconnect = useGameStore((s) => s.disconnect);
  const refreshSaves = useGameStore((s) => s.refreshSaves);
  const toggleDrawer = useGameStore((s) => s.toggleDrawer);
  const clearNotice = useGameStore((s) => s.clearNotice);
  const clearActionError = useGameStore((s) => s.clearActionError);

  const [zoomPercent, setZoomPercent] = useState(100);
  const [hover, setHover] = useState<HoverInfo | null>(null);

  useEffect(() => {
    connect();
    void refreshSaves();
    return () => {
      disconnect();
    };
  }, [connect, disconnect, refreshSaves]);

  useEffect(() => {
    if (!notice) return;
    const timer = window.setTimeout(clearNotice, 3000);
    return () => window.clearTimeout(timer);
  }, [notice, clearNotice]);

  return (
    <div
      className="relative flex h-full w-full flex-1 items-center justify-center overflow-hidden bg-background"
      style={!session ? STAGE_GRID_STYLE : undefined}
    >
      {/* 左上角 ESC 主菜单按钮：与所有全屏页左上角返回按钮保持同一位置与高度 */}
      <div className={`fixed left-4 top-2.5 ${Z_LAYER.HUD}`}>
        <button
          type="button"
          onClick={openMenu}
          title="打开主菜单 (ESC)"
          className="group relative flex h-7 items-center gap-2 rounded-[2px] border border-border bg-card/95 px-2.5 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/60 hover:bg-card cursor-pointer"
        >
          <span className="absolute inset-y-0 left-0 w-[2px] bg-transparent transition-colors group-hover:bg-signal" />
          <Menu className="h-3.5 w-3.5 text-muted-foreground transition-colors group-hover:text-foreground" />
          <span className="font-mono text-2xs font-semibold leading-none tracking-wider">
            ESC
          </span>
          <span aria-hidden className="h-3 w-px bg-border" />
          <span className="text-xs leading-none text-muted-foreground transition-colors group-hover:text-foreground">
            菜单
          </span>
        </button>
      </div>

      {/* 主舞台核心：已加载游戏挂载实时基地俯视画布，否则呈现启航面板 */}
      {session && layout && topology ? (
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
      ) : (
        <GameStageEmpty />
      )}

      {/* 右侧居中竖排快捷入口：仓库 / 存档 / 蓝图 */}
      <div
        className={`fixed right-4 top-1/2 -translate-y-1/2 ${Z_LAYER.HUD} flex flex-col gap-2`}
      >
        {session && (
          <button
            type="button"
            onClick={() => toggleDrawer('warehouse')}
            title="打开当前地区共享仓库"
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
        )}

        <button
          type="button"
          onClick={() => toggleDrawer('saves')}
          title="打开多存档与时间线回档"
          className={cn(
            'group relative flex w-16 flex-col items-center gap-2 border bg-card/95 py-3 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors cursor-pointer',
            drawer === 'saves'
              ? 'border-foreground'
              : 'border-border hover:border-foreground/60 hover:bg-card',
          )}
        >
          <span
            className={cn(
              'absolute inset-y-0 left-0 w-[2px] transition-colors',
              drawer === 'saves'
                ? 'bg-signal'
                : 'bg-transparent group-hover:bg-signal',
            )}
          />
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

      {/* 按需滑出的右侧抽屉 */}
      {drawer === 'warehouse' && session && <WarehouseDrawer />}
      {drawer === 'saves' && <SavesDrawer />}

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
