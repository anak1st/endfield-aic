/**
 * 应用壳层：顶栏、页面出口、状态栏与全局覆盖层。
 */

import { useEffect } from 'react';
import { Outlet, useLocation } from 'react-router';
import { EntityDialog } from '@/features/entity/EntityDialog';
import { StatusBar } from '@/shell/StatusBar';
import { TopBar } from '@/shell/TopBar';
import { isGalleryPath } from '@/shell/routes';
import { useEntityNavStore } from '@/store/entityNavStore';
import { useWorkspaceStore } from '@/store/workspaceStore';
import { TooltipProvider } from '@/ui/Tooltip';

export function Shell() {
  const location = useLocation();
  const isGallery = isGalleryPath(location.pathname);

  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const requestFit = useWorkspaceStore((s) => s.requestFit);
  const toggleLayer = useWorkspaceStore((s) => s.toggleLayer);
  const rotateView = useWorkspaceStore((s) => s.rotateView);
  const overlayDepth = useEntityNavStore((s) => s.stack.length);
  const popEntity = useEntityNavStore((s) => s.pop);
  const closeEntity = useEntityNavStore((s) => s.close);
  const blueprintOpen = useWorkspaceStore((s) => s.blueprintOpen);
  const setBlueprintOpen = useWorkspaceStore((s) => s.setBlueprintOpen);

  // 切换一级视图时关闭覆盖层，避免弹窗跨页残留
  useEffect(() => {
    closeEntity();
    setBlueprintOpen(false);
  }, [isGallery, closeEntity, setBlueprintOpen]);

  // 蓝图视图全局快捷键：F 归位居中、Esc 清除选中、P 切换管道专注、Q / E 旋转视图
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLTextAreaElement
      ) {
        return;
      }
      if (overlayDepth > 0) {
        if (e.key === 'Escape') {
          e.preventDefault();
          popEntity();
          return;
        }
        if (e.altKey && e.key === 'ArrowLeft') {
          e.preventDefault();
          popEntity();
          return;
        }
        return;
      }
      if (isGallery || !blueprintOpen) return;
      if (e.key === 'f' || e.key === 'F') {
        requestFit();
      } else if (e.key === 'Escape') {
        setSelection(null);
      } else if (e.key === 'p' || e.key === 'P') {
        toggleLayer('pipeFocus');
      } else if (e.key === 'q' || e.key === 'Q') {
        rotateView(-1);
      } else if (e.key === 'e' || e.key === 'E') {
        rotateView(1);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    isGallery,
    blueprintOpen,
    requestFit,
    setSelection,
    toggleLayer,
    rotateView,
    overlayDepth,
    popEntity,
  ]);

  return (
    <TooltipProvider delayDuration={200}>
      <div className="flex h-screen w-screen flex-col overflow-hidden bg-background text-foreground">
        <TopBar />
        <main className="relative flex min-h-0 flex-1 overflow-hidden">
          <Outlet />
        </main>
        <StatusBar />
        <EntityDialog />
      </div>
    </TooltipProvider>
  );
}
