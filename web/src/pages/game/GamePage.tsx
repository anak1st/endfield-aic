/**
 * 游戏主舞台：保持全屏干净无顶栏，提供左上角 ESC 主菜单按钮与右侧蓝图入口。
 */

import { Layers, Menu } from 'lucide-react';
import { BlueprintEditorOverlay } from '@/pages/blueprint/BlueprintEditorOverlay';
import { BlueprintLibraryOverlay } from '@/pages/blueprint/BlueprintLibraryOverlay';
import { useOverlayStore } from '@/store/overlayStore';
import { Z_LAYER } from '@/ui/layers';

/** 主舞台极简工程网格底纹。 */
const STAGE_GRID_STYLE = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.045) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.045) 1px, transparent 1px)',
  backgroundSize: '32px 32px',
};

export function GamePage() {
  const openMenu = useOverlayStore((s) => s.openMenu);
  const openBlueprintLibrary = useOverlayStore((s) => s.openBlueprintLibrary);

  return (
    <div
      className="relative flex h-full w-full flex-1 items-center justify-center overflow-hidden bg-background"
      style={STAGE_GRID_STYLE}
    >
      {/* 左上角 ESC 主菜单按钮 */}
      <div className={`fixed left-4 top-4 ${Z_LAYER.HUD}`}>
        <button
          type="button"
          onClick={openMenu}
          title="打开主菜单 (ESC)"
          className="flex h-9 items-center gap-2 border border-border bg-card/95 px-3 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/45 hover:bg-card cursor-pointer"
        >
          <Menu className="h-3.5 w-3.5 text-muted-foreground" />
          <span className="font-mono text-2xs font-semibold tracking-wider">
            ESC
          </span>
        </button>
      </div>

      {/* 右侧蓝图悬浮按钮 */}
      <div
        className={`fixed right-4 top-1/2 -translate-y-1/2 ${Z_LAYER.HUD}`}
      >
        <button
          type="button"
          onClick={openBlueprintLibrary}
          title="打开蓝图库"
          className="flex flex-col items-center gap-1.5 border border-border bg-card/95 px-3 py-3 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/50 hover:bg-card cursor-pointer"
        >
          <span className="flex h-8 w-8 items-center justify-center border border-border bg-background">
            <Layers className="h-4 w-4 text-foreground" />
          </span>
          <span className="text-2xs font-semibold tracking-wide">蓝图</span>
        </button>
      </div>

      {/* 干净的游戏主舞台占位（后续直接挂载实时基地画布） */}
      <div className="pointer-events-none flex flex-col items-center gap-2 text-center select-none">
        <div className="flex items-center gap-2">
          <span className="h-3.5 w-1.5 bg-signal ring-1 ring-foreground/25" />
          <span className="font-mono text-xs font-semibold tracking-[0.2em] text-foreground/80">
            ENDFIELD // AIC
          </span>
        </div>
        <p className="font-mono text-3xs tracking-wider text-muted-foreground">
          按 ESC 打开主菜单 · 点击右侧「蓝图」管理与预览蓝图
        </p>
      </div>

      <BlueprintLibraryOverlay />
      <BlueprintEditorOverlay />
    </div>
  );
}
