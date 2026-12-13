/**
 * 蓝图检视工作区装配：承载可替换视口渲染器、悬浮 HUD、右侧检视面板及连接错误/加载态。
 */

import { Button } from '@/ui/Button';
import { SidePanel } from '@/ui/SidePanel';
import { ViewportHud } from '@/pages/blueprint/ViewportHud';
import { InspectorPanel } from '@/pages/blueprint/inspector/InspectorPanel';
import { TopDownViewport } from '@/engine/TopDownViewport';
import { useCatalogStore } from '@/store/catalogStore';
import { useWorkspaceStore } from '@/store/workspaceStore';

export function BlueprintPage() {
  const loading = useCatalogStore((s) => s.loading);
  const error = useCatalogStore((s) => s.error);
  const layout = useCatalogStore((s) => s.activeLayout);
  const topology = useCatalogStore((s) => s.activeTopology);
  const itemMap = useCatalogStore((s) => s.itemMap);
  const layers = useWorkspaceStore((s) => s.layers);
  const selection = useWorkspaceStore((s) => s.selection);
  const traceEnabled = useWorkspaceStore((s) => s.traceEnabled);
  const viewRotation = useWorkspaceStore((s) => s.viewRotation);
  const inspectorOpen = useWorkspaceStore((s) => s.inspectorOpen);
  const cameraCommand = useWorkspaceStore((s) => s.cameraCommand);

  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const setHover = useWorkspaceStore((s) => s.setHover);
  const setZoomPercent = useWorkspaceStore((s) => s.setZoomPercent);

  return (
    <div className="flex min-h-0 min-w-0 flex-1 overflow-hidden">
      <div className="relative min-w-0 flex-1">
        {error ? (
          <div className="flex h-full flex-col items-center justify-center gap-3 p-6 text-center">
            <div className="max-w-md border border-border bg-card p-4 text-left">
              <div className="font-mono text-2xs font-semibold uppercase tracking-wider text-destructive">
                CONNECTION ERROR // 接口连接失败
              </div>
              <p className="mt-2 text-xs text-muted-foreground">{error}</p>
              <p className="font-mono mt-3 bg-muted px-2 py-2 text-2xs text-foreground">
                just server
              </p>
              <div className="mt-3">
                <Button
                  size="default"
                  variant="default"
                  onClick={() => window.location.reload()}
                >
                  重试连接
                </Button>
              </div>
            </div>
          </div>
        ) : layout && topology ? (
          <>
            <TopDownViewport
              layout={layout}
              topology={topology}
              itemMap={itemMap}
              layers={layers}
              selection={selection}
              traceEnabled={traceEnabled}
              viewRotation={viewRotation}
              cameraCommand={cameraCommand}
              onSelect={setSelection}
              onHover={setHover}
              onZoomChange={setZoomPercent}
            />
            <ViewportHud />
          </>
        ) : (
          <div className="flex h-full items-center justify-center font-mono text-xs text-muted-foreground">
            {loading ? 'LOADING BLUEPRINTS...' : '暂无可用地区蓝图'}
          </div>
        )}
      </div>

      <SidePanel
        open={inspectorOpen}
        contentKey={selection ? `${selection.type}:${selection.index}` : 'overview'}
      >
        <InspectorPanel />
      </SidePanel>
    </div>
  );
}
