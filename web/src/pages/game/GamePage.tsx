/**
 * 游戏主舞台：保持全屏干净无顶栏，提供左上角 ESC 主菜单入口与右侧蓝图库入口。
 */

import { Layers, Menu } from 'lucide-react';
import { useNavigate } from 'react-router';
import { BLUEPRINTS_PATH } from '@/shell/routes';
import { useOverlayStore } from '@/store/overlayStore';
import { Z_LAYER } from '@/ui/layers';

/** 主舞台极简工程网格底纹。 */
const STAGE_GRID_STYLE = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.045) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.045) 1px, transparent 1px)',
  backgroundSize: '32px 32px',
};

export function GamePage() {
  const navigate = useNavigate();
  const openMenu = useOverlayStore((s) => s.openMenu);

  return (
    <div
      className="relative flex h-full w-full flex-1 items-center justify-center overflow-hidden bg-background"
      style={STAGE_GRID_STYLE}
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

      {/* 右侧蓝图入口按钮 */}
      <div
        className={`fixed right-4 top-1/2 -translate-y-1/2 ${Z_LAYER.HUD}`}
      >
        <button
          type="button"
          onClick={() => navigate(BLUEPRINTS_PATH)}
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

      {/* 干净的游戏主舞台占位（后续直接挂载实时基地画布） */}
      <div className="pointer-events-none flex flex-col items-center gap-2 text-center select-none">
        <div className="flex items-center gap-2">
          <span className="h-3.5 w-1 bg-signal ring-1 ring-foreground/20" />
          <span className="font-mono text-xs font-semibold tracking-[0.2em] text-foreground/80">
            ENDFIELD // AIC
          </span>
        </div>
        <p className="text-2xs text-muted-foreground">
          按 ESC 打开主菜单 · 点击右侧「蓝图」管理与预览蓝图
        </p>
      </div>
    </div>
  );
}
