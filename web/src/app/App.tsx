/**
 * 顶层应用壳层：初始化数据目录、全局快捷键绑定与一级视图装配。
 */

import { useEffect } from 'react';
import { StatusBar } from '@/app/StatusBar';
import { TopBar } from '@/app/TopBar';
import { TooltipProvider } from '@/components/ui/tooltip';
import { AssetGalleryView } from '@/features/assets/AssetGalleryView';
import { BlueprintWorkspace } from '@/features/blueprint/BlueprintWorkspace';
import { useWorkspaceStore } from '@/store/workspaceStore';

export function App() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const bootstrap = useWorkspaceStore((s) => s.bootstrap);
  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const requestFit = useWorkspaceStore((s) => s.requestFit);
  const toggleLayer = useWorkspaceStore((s) => s.toggleLayer);

  useEffect(() => {
    void bootstrap();
  }, [bootstrap]);

  // 蓝图视图全局快捷键：F 归位居中、Esc 清除选中、P 切换管道专注
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLTextAreaElement
      ) {
        return;
      }
      if (activeView !== 'blueprint') return;
      if (e.key === 'f' || e.key === 'F') {
        requestFit();
      } else if (e.key === 'Escape') {
        setSelection(null);
      } else if (e.key === 'p' || e.key === 'P') {
        toggleLayer('pipeFocus');
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [activeView, requestFit, setSelection, toggleLayer]);

  return (
    <TooltipProvider delayDuration={200}>
      <div className="flex h-screen w-screen flex-col overflow-hidden bg-background text-foreground">
        <TopBar />

        <main className="relative flex min-h-0 flex-1 overflow-hidden">
          {activeView === 'assets' && (
            <div className="min-w-0 flex-1 overflow-hidden">
              <AssetGalleryView />
            </div>
          )}

          {/* 蓝图工作区切换视图时保持挂载，保留 WebGL 上下文与相机视角 */}
          <BlueprintWorkspace visible={activeView === 'blueprint'} />
        </main>

        {activeView === 'blueprint' && <StatusBar />}
      </div>
    </TooltipProvider>
  );
}

export default App;
