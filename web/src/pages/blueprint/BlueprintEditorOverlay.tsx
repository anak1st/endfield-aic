/**
 * 第二层全屏悬浮层：蓝图预览与编辑页面。
 *
 * 叠在蓝图库之上，复用蓝图画布与右侧检视面板，并预留预览 / 编辑模式切换位。
 */

import { ArrowLeft, Eye, Pencil, X } from 'lucide-react';
import { createPortal } from 'react-dom';
import { BlueprintPage } from '@/pages/blueprint/BlueprintPage';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useOverlayStore } from '@/store/overlayStore';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';

export function BlueprintEditorOverlay() {
  const open = useOverlayStore((s) => s.blueprintEditorOpen);
  const target = useOverlayStore((s) => s.selectedBlueprint);
  const closeEditor = useOverlayStore((s) => s.closeBlueprintEditor);
  const closeLibrary = useOverlayStore((s) => s.closeBlueprintLibrary);
  const availableRegions = useBlueprintStore((s) => s.availableRegions);

  if (!open) return null;

  const region = availableRegions.find((item) => item.region === target?.region);
  const base = region?.bases.find((item) => item.zone === target?.zone);

  return createPortal(
    <div
      role="dialog"
      aria-modal="true"
      aria-label={`${base?.base_name ?? '蓝图'} · 预览与编辑`}
      className={`fixed inset-0 ${Z_LAYER.BLUEPRINT_EDITOR} flex flex-col bg-card`}
    >
      <header className="flex h-11 shrink-0 items-center justify-between gap-3 border-b border-border px-4">
        <div className="flex min-w-0 items-center gap-2">
          <Button
            size="sm"
            variant="ghost"
            onClick={closeEditor}
            title="返回蓝图库 (ESC)"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            <span>蓝图库</span>
          </Button>
          <span className="h-4 w-px bg-border" />
          <span className="truncate text-sm font-semibold text-foreground">
            {base?.base_name ?? '蓝图预览与编辑'}
          </span>
          {target && (
            <span className="font-mono shrink-0 text-3xs text-muted-foreground">
              {region?.name ?? target.region} / {base?.zone_name ?? target.zone}
            </span>
          )}
        </div>

        <div className="flex shrink-0 items-center gap-2">
          <div className="inline-flex h-7 items-center rounded-[2px] border border-border bg-muted p-0.5">
            <span className="inline-flex h-full items-center gap-1.5 rounded-[1px] bg-card px-2 text-xs font-medium text-foreground shadow-[inset_0_-2px_0_0_var(--signal)]">
              <Eye className="h-3 w-3" />
              <span>预览</span>
            </span>
            <button
              type="button"
              disabled
              title="编辑交互设计中，暂未开放"
              className="inline-flex h-full items-center gap-1.5 rounded-[1px] px-2 text-xs font-medium text-muted-foreground opacity-50 cursor-not-allowed"
            >
              <Pencil className="h-3 w-3" />
              <span>编辑</span>
            </button>
          </div>

          <Button
            size="icon-sm"
            variant="ghost"
            title="直接回到游戏"
            onClick={closeLibrary}
          >
            <X className="h-3.5 w-3.5" />
          </Button>
        </div>
      </header>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <BlueprintPage />
      </div>
    </div>,
    document.body,
  );
}
