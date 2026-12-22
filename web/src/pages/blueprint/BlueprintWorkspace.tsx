/**
 * 蓝图检视工作区装配：承载可替换视口渲染器、悬浮 HUD、右侧常驻检视面板及错误/加载态。
 */

import { useEffect, useState } from 'react';
import type { HoverInfo, SelectionRef } from '@/domain/model/viewport';
import { TopDownViewport } from '@/engine/TopDownViewport';
import { SelectionPickerDialog } from '@/features/canvas/SelectionPickerDialog';
import { ViewportHud } from '@/pages/blueprint/ViewportHud';
import { InspectorPanel } from '@/pages/blueprint/inspector/InspectorPanel';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useBlueprintViewStore } from '@/store/blueprintViewStore';
import { useDisplayPrefsStore } from '@/store/displayPrefsStore';
import { Button } from '@/ui/Button';
import { SidePanel } from '@/ui/SidePanel';

interface BlueprintWorkspaceProps {
  /** 加载失败时的原地重试回调。 */
  onRetry?: () => void;
}

export function BlueprintWorkspace({ onRetry }: BlueprintWorkspaceProps) {
  const loading = useBlueprintStore((s) => s.detailLoading);
  const error = useBlueprintStore((s) => s.detailError);
  const layout = useBlueprintStore((s) => s.layout);
  const topology = useBlueprintStore((s) => s.topology);

  const layers = useBlueprintViewStore((s) => s.layers);
  const selection = useBlueprintViewStore((s) => s.selection);
  const traceEnabled = useBlueprintViewStore((s) => s.traceEnabled);
  const viewRotation = useBlueprintViewStore((s) => s.viewRotation);
  const cameraCommand = useBlueprintViewStore((s) => s.cameraCommand);
  const setSelection = useBlueprintViewStore((s) => s.setSelection);
  const renderFps = useDisplayPrefsStore((s) => s.renderFps);

  const [hover, setHover] = useState<HoverInfo | null>(null);
  const [picker, setPicker] = useState<SelectionRef[] | null>(null);

  useEffect(() => {
    setPicker(null);
  }, [layout]);

  return (
    <div className="flex min-h-0 min-w-0 flex-1 overflow-hidden">
      <div className="relative min-w-0 flex-1">
        {error ? (
          <div className="flex h-full flex-col items-center justify-center gap-3 p-6 text-center">
            <div className="max-w-md border border-border bg-card p-4 text-left">
              <div className="font-mono text-2xs font-semibold uppercase tracking-wider text-destructive">
                BLUEPRINT ERROR // 蓝图加载失败
              </div>
              <p className="mt-2 text-xs text-muted-foreground select-text">
                {error}
              </p>
              <p className="font-mono mt-3 bg-muted px-2 py-2 text-2xs text-foreground">
                请稍后重试，或返回蓝图库重新选择蓝图。
              </p>
              <div className="mt-3">
                <Button
                  size="default"
                  variant="default"
                  onClick={() => (onRetry ? onRetry() : window.location.reload())}
                >
                  重新加载
                </Button>
              </div>
            </div>
          </div>
        ) : layout && topology ? (
          <>
            <TopDownViewport
              layout={layout}
              topology={topology}
              layers={layers}
              selection={selection}
              traceEnabled={traceEnabled}
              viewRotation={viewRotation}
              maxFps={renderFps}
              cameraCommand={cameraCommand}
              onSelect={(next) => {
                setPicker(null);
                setSelection(next);
              }}
              onSelectCandidates={setPicker}
              onHover={setHover}
            />
            <ViewportHud hover={hover} />
            <SelectionPickerDialog
              layout={layout}
              candidates={picker}
              onOpenChange={(open) => {
                if (!open) setPicker(null);
              }}
              onSelect={(next) => {
                setPicker(null);
                setSelection(next);
              }}
            />
          </>
        ) : (
          <div className="flex h-full items-center justify-center font-mono text-xs text-muted-foreground">
            {loading ? 'LOADING BLUEPRINT...' : '暂无可用地区蓝图'}
          </div>
        )}
      </div>

      <SidePanel
        contentKey={selection ? `${selection.type}:${selection.index}` : 'overview'}
      >
        <InspectorPanel />
      </SidePanel>
    </div>
  );
}
