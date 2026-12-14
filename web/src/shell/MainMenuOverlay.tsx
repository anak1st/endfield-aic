/**
 * ESC 全屏主菜单：收纳图鉴、设置与后续系统入口。
 */

import { BookOpen, Compass, Play, Settings } from 'lucide-react';
import { createPortal } from 'react-dom';
import { useNavigate } from 'react-router';
import { GALLERY_PATH, SETTINGS_PATH } from '@/shell/routes';
import { useOverlayStore } from '@/store/overlayStore';
import { Z_LAYER } from '@/ui/layers';

export function MainMenuOverlay() {
  const open = useOverlayStore((s) => s.menuOpen);
  const closeMenu = useOverlayStore((s) => s.closeMenu);
  const navigate = useNavigate();

  if (!open) return null;

  const go = (path: string) => {
    closeMenu();
    navigate(path);
  };

  return createPortal(
    <div
      role="dialog"
      aria-modal="true"
      aria-label="主菜单"
      className={`fixed inset-0 ${Z_LAYER.MAIN_MENU} flex items-center justify-center bg-foreground/65 p-6 backdrop-blur-xs`}
      onClick={closeMenu}
    >
      <div
        className="w-full max-w-sm border border-border bg-card shadow-2xl"
        onClick={(event) => event.stopPropagation()}
      >
        <header className="flex items-center justify-between border-b border-border px-5 py-4">
          <div className="flex items-center gap-2.5">
            <span className="h-4 w-1.5 bg-signal ring-1 ring-foreground/25" />
            <div>
              <div className="font-mono text-xs font-semibold tracking-wider text-foreground">
                ENDFIELD // AIC
              </div>
              <div className="font-mono text-3xs text-muted-foreground">
                SYSTEM MENU · 主菜单
              </div>
            </div>
          </div>
          <span className="font-mono border border-border bg-muted px-1.5 py-0.5 text-3xs text-muted-foreground">
            ESC
          </span>
        </header>

        <nav className="space-y-2 p-4" aria-label="系统菜单">
          <button
            type="button"
            onClick={closeMenu}
            className="flex w-full items-center justify-between border border-primary bg-primary px-4 py-3 text-left text-xs font-medium text-primary-foreground transition-colors hover:bg-primary/90 cursor-pointer"
          >
            <span className="flex items-center gap-2.5">
              <Play className="h-3.5 w-3.5" />
              <span>返回游戏</span>
            </span>
            <span className="font-mono text-3xs opacity-75">RESUME</span>
          </button>

          <button
            type="button"
            onClick={() => go(GALLERY_PATH)}
            className="flex w-full items-center justify-between border border-border bg-background/60 px-4 py-3 text-left text-xs font-medium text-foreground transition-colors hover:border-foreground/40 hover:bg-accent cursor-pointer"
          >
            <span className="flex items-center gap-2.5">
              <BookOpen className="h-3.5 w-3.5 text-muted-foreground" />
              <span>图鉴</span>
            </span>
            <span className="font-mono text-3xs text-muted-foreground">
              ENCYCLOPEDIA
            </span>
          </button>

          <button
            type="button"
            onClick={() => go(SETTINGS_PATH)}
            className="flex w-full items-center justify-between border border-border bg-background/60 px-4 py-3 text-left text-xs font-medium text-foreground transition-colors hover:border-foreground/40 hover:bg-accent cursor-pointer"
          >
            <span className="flex items-center gap-2.5">
              <Settings className="h-3.5 w-3.5 text-muted-foreground" />
              <span>设置</span>
            </span>
            <span className="font-mono text-3xs text-muted-foreground">
              SETTINGS
            </span>
          </button>

          <button
            type="button"
            disabled
            className="flex w-full items-center justify-between border border-border/70 bg-muted/40 px-4 py-3 text-left text-xs font-medium text-muted-foreground opacity-60 cursor-not-allowed"
          >
            <span className="flex items-center gap-2.5">
              <Compass className="h-3.5 w-3.5" />
              <span>产线计划（后续）</span>
            </span>
            <span className="font-mono text-3xs">PLANNED</span>
          </button>
        </nav>

        <footer className="flex items-center justify-between border-t border-border bg-muted/40 px-5 py-2.5 font-mono text-3xs text-muted-foreground">
          <span>本地离线数据</span>
          <span>按 ESC 关闭菜单</span>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
