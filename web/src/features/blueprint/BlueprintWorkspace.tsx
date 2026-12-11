/**
 * 蓝图检视工作区装配：承载可替换视口渲染器、悬浮 HUD、右侧检视面板及连接错误/加载态。
 */

import { Button } from '@/components/ui/button';
import { ViewportHud } from '@/features/blueprint/ViewportHud';
import { InspectorPanel } from '@/features/blueprint/inspector/InspectorPanel';
import { TopDownViewport } from '@/features/blueprint/renderer/topdown/TopDownViewport';
import { useWorkspaceStore } from '@/store/workspaceStore';

interface BlueprintWorkspaceProps {
  visible: boolean;
}

export function BlueprintWorkspace({ visible }: BlueprintWorkspaceProps) {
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

  return (
    <div
      className={
        visible ? 'flex min-h-0 min-w-0 flex-1 overflow-hidden' : 'hidden'
      }
    >
      <div className="relative min-w-0 flex-1">
        {error ? (
          <div className="flex h-full flex-col items-center justify-center gap-3 p-6 text-center">
            <div className="max-w-md border border-border bg-card p-5 text-left">
              <div className="font-mono-tech text-[11px] font-semibold uppercase tracking-wider text-destructive">
                CONNECTION ERROR // 接口连接失败
              </div>
              <p className="mt-2 text-xs text-muted-foreground">{error}</p>
              <p className="font-mono-tech mt-3 bg-muted px-2.5 py-1.5 text-[11px] text-foreground">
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
              cameraCommand={cameraCommand}
              onSelect={setSelection}
              onHover={setHover}
              onZoomChange={setZoomPercent}
            />
            <ViewportHud />
          </>
        ) : (
          <div className="flex h-full items-center justify-center font-mono-tech text-xs text-muted-foreground">
            {loading ? 'LOADING BLUEPRINTS...' : '暂无可用地区蓝图'}
          </div>
        )}
      </div>

      {inspectorOpen && <InspectorPanel />}
    </div>
  );
}
