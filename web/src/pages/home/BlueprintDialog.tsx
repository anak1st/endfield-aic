/**
 * 蓝图预览弹窗：全屏承载画布与右侧检视面板。
 */

import { Map as MapIcon, X } from 'lucide-react';
import { useEffect } from 'react';
import { createPortal } from 'react-dom';
import { BlueprintPage } from '@/pages/blueprint/BlueprintPage';
import { useBlueprintStore } from '@/store/blueprintStore';
import { Button } from '@/ui/Button';

interface BlueprintDialogProps {
  open: boolean;
  onClose: () => void;
  /** 目标蓝图；用于标题与副标题。 */
  target: { region: string; zone: string } | null;
}

export function BlueprintDialog({ open, onClose, target }: BlueprintDialogProps) {
  const availableRegions = useBlueprintStore((s) => s.availableRegions);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      if (event.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  const region = availableRegions.find((item) => item.region === target?.region);
  const base = region?.bases.find((item) => item.zone === target?.zone);

  return createPortal(
    <div
      role="dialog"
      aria-modal="true"
      aria-label={`${base?.base_name ?? '蓝图'} · 全屏预览`}
      className="fixed inset-0 z-50 flex flex-col bg-card"
    >
      <header className="flex h-11 shrink-0 items-center justify-between gap-2 border-b border-border px-4">
        <div className="flex min-w-0 items-center gap-2">
          <MapIcon className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
          <span className="truncate text-sm font-semibold text-foreground">
            {base?.base_name ?? '蓝图预览'}
          </span>
          {target && (
            <span className="font-mono shrink-0 text-3xs text-muted-foreground">
              {region?.name ?? target.region} / {base?.zone_name ?? target.zone}
            </span>
          )}
          <span className="font-mono shrink-0 text-3xs text-muted-foreground">
            FULLSCREEN
          </span>
        </div>
        <Button size="icon-sm" variant="ghost" title="关闭预览" onClick={onClose}>
          <X className="h-3.5 w-3.5" />
        </Button>
      </header>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <BlueprintPage />
      </div>
    </div>,
    document.body,
  );
}
