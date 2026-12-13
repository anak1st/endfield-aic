/**
 * 顶层应用壳层：初始化数据目录、全局快捷键绑定与一级视图装配。
 *
 * 两个一级视图常驻挂载并交叉淡入淡出，避免切换时重新挂载画布或丢失相机视角。
 */

import { useEffect } from 'react';
import { EntityDialog } from '@/features/entity/EntityDialog';
import { BlueprintPage } from '@/pages/blueprint/BlueprintPage';
import { GalleryPage } from '@/pages/gallery/GalleryPage';
import { useCatalogStore } from '@/store/catalogStore';
import { useEntityNavStore } from '@/store/entityNavStore';
import { StatusBar } from '@/shell/StatusBar';
import { TopBar } from '@/shell/TopBar';
import { useWorkspaceStore } from '@/store/workspaceStore';
import { TooltipProvider } from '@/ui/Tooltip';

/** 一级视图交叉淡入淡出时长（毫秒），与 CSS `duration-200` 保持一致。 */
const VIEW_SWITCH_CLASS =
  'absolute inset-0 flex min-h-0 min-w-0 overflow-hidden transition-opacity duration-200 ease-out';

export function App() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const bootstrap = useCatalogStore((s) => s.bootstrap);
  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const requestFit = useWorkspaceStore((s) => s.requestFit);
  const toggleLayer = useWorkspaceStore((s) => s.toggleLayer);
  const rotateView = useWorkspaceStore((s) => s.rotateView);
  const overlayDepth = useEntityNavStore((s) => s.stack.length);
  const popEntity = useEntityNavStore((s) => s.pop);

  useEffect(() => {
    void bootstrap();
  }, [bootstrap]);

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
        // 弹窗打开时不把按键透给背后的画布
        return;
      }
      if (activeView !== 'blueprint') return;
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
    activeView,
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
          {/* 蓝图工作区常驻挂载，切换视图时保留 WebGL 上下文与相机视角 */}
          <div
            className={`${VIEW_SWITCH_CLASS} ${
              activeView === 'blueprint'
                ? 'opacity-100'
                : 'pointer-events-none opacity-0'
            }`}
            aria-hidden={activeView !== 'blueprint'}
          >
            <BlueprintPage />
          </div>

          <div
            className={`${VIEW_SWITCH_CLASS} ${
              activeView === 'assets'
                ? 'opacity-100'
                : 'pointer-events-none opacity-0'
            }`}
            aria-hidden={activeView !== 'assets'}
          >
            <GalleryPage />
          </div>
        </main>

        <StatusBar />
        <EntityDialog />
      </div>
    </TooltipProvider>
  );
}

export default App;
