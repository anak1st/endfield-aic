import { useEffect } from 'react';
import { AssetGalleryView } from '@/components/AssetGalleryView';
import { InspectorPanel } from '@/components/InspectorPanel';
import { StatusBar } from '@/components/StatusBar';
import { TopBar } from '@/components/TopBar';
import { Button } from '@/components/ui/button';
import { TooltipProvider } from '@/components/ui/tooltip';
import { TopDownViewport } from '@/renderer/topdown/TopDownViewport';
import { useWorkspaceStore } from '@/store/workspaceStore';

export function App() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const bootstrap = useWorkspaceStore((s) => s.bootstrap);
  const loading = useWorkspaceStore((s) => s.loading);
  const error = useWorkspaceStore((s) => s.error);
  const layout = useWorkspaceStore((s) => s.activeLayout);
  const topology = useWorkspaceStore((s) => s.activeTopology);
  const itemMap = useWorkspaceStore((s) => s.itemMap);
  const layers = useWorkspaceStore((s) => s.layers);
  const selection = useWorkspaceStore((s) => s.selection);
  const traceEnabled = useWorkspaceStore((s) => s.traceEnabled);
  const inspectorOpen = useWorkspaceStore((s) => s.inspectorOpen);
  const cameraCommand = useWorkspaceStore((s) => s.cameraCommand);

  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const setHover = useWorkspaceStore((s) => s.setHover);
  const setZoomPercent = useWorkspaceStore((s) => s.setZoomPercent);
  const requestFit = useWorkspaceStore((s) => s.requestFit);
  const toggleLayer = useWorkspaceStore((s) => s.toggleLayer);

  useEffect(() => {
    void bootstrap();
  }, [bootstrap]);

  // 键盘快捷键：F 归位居中、Esc 清除选中、P 切换管道专注
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLTextAreaElement
      ) {
        return;
      }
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
  }, [requestFit, setSelection, toggleLayer]);

  return (
    <TooltipProvider delayDuration={200}>
      <div className="flex h-screen w-screen flex-col overflow-hidden bg-background text-foreground">
        <TopBar />

        <main className="relative flex min-h-0 flex-1 overflow-hidden">
          {activeView === 'assets' ? (
            <div className="min-w-0 flex-1 overflow-hidden">
              <AssetGalleryView />
            </div>
          ) : (
            <>
              <div className="relative min-w-0 flex-1">
                {error ? (
                  <div className="flex h-full flex-col items-center justify-center gap-3 p-6 text-center">
                    <div className="max-w-md border border-border bg-card p-5 text-left">
                      <div className="font-mono-tech text-[11px] font-semibold uppercase tracking-wider text-destructive">
                        CONNECTION ERROR // 接口连接失败
                      </div>
                      <p className="mt-2 text-xs text-muted-foreground">{error}</p>
                      <p className="font-mono-tech mt-3 bg-muted px-2.5 py-1.5 text-[11px] text-foreground">
                        cargo run -p aic-server
                      </p>
                      <div className="mt-3">
                        <Button
                          size="sm"
                          variant="default"
                          onClick={() => window.location.reload()}
                        >
                          重试连接
                        </Button>
                      </div>
                    </div>
                  </div>
                ) : layout && topology ? (
                  <TopDownViewport
                    layout={layout}
                    topology={topology}
                    itemMap={itemMap}
                    layers={layers}
                    selection={selection}
                    traceEnabled={traceEnabled}
                    cameraCommand={cameraCommand}
                    onSelect={setSelection}
                    onHover={setHover}
                    onZoomChange={setZoomPercent}
                  />
                ) : (
                  <div className="flex h-full items-center justify-center font-mono-tech text-xs text-muted-foreground">
                    {loading ? 'LOADING BLUEPRINTS...' : '暂无可用地区蓝图'}
                  </div>
                )}
              </div>

              {inspectorOpen && <InspectorPanel />}
            </>
          )}
        </main>

        {activeView === 'blueprint' && <StatusBar />}
      </div>
    </TooltipProvider>
  );
}

export default App;
