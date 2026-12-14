/**
 * 素材大图对照覆盖层：基于 Radix Dialog，把「图标 / 结构图」并排放大对照。
 */

import * as Dialog from '@radix-ui/react-dialog';
import { X } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';
import { AssetImage, CHECKER_BG_STYLE } from './AssetImage';

export interface ZoomEntry {
  /** 唯一键（用于列表渲染）。 */
  key: string;
  /** 图注。 */
  label: string;
  /** 位图地址（与 `node` 二选一）。 */
  src?: string;
  /** 自定义渲染节点（如矢量预览组件）。 */
  node?: ReactNode;
}

interface AssetZoomOverlayProps {
  open: boolean;
  title: string;
  entries: ZoomEntry[];
  onClose: () => void;
}

export function AssetZoomOverlay({
  open,
  title,
  entries,
  onClose,
}: AssetZoomOverlayProps) {
  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.LIGHTBOX} aic-backdrop-in bg-foreground/70 backdrop-blur-[1px]`}
        />
        <Dialog.Content
          aria-describedby={undefined}
          className={`fixed left-1/2 top-1/2 ${Z_LAYER.LIGHTBOX} aic-dialog-in flex h-[86vh] w-[calc(100vw-3rem)] max-w-6xl -translate-x-1/2 -translate-y-1/2 flex-col border border-border bg-card shadow-2xl focus-visible:outline-none`}
        >
          <div className="flex h-10 shrink-0 items-center justify-between gap-2 border-b border-border px-3">
            <Dialog.Title className="truncate text-sm font-semibold text-foreground">
              {title}
            </Dialog.Title>
            <Button
              size="icon-sm"
              variant="ghost"
              onClick={onClose}
              title="关闭大图 (ESC)"
              aria-label="关闭大图"
            >
              <X className="h-3.5 w-3.5" />
            </Button>
          </div>

          <div
            className="grid min-h-0 flex-1 gap-3 p-3"
            style={{
              gridTemplateColumns: `repeat(${Math.max(1, entries.length)}, minmax(0, 1fr))`,
            }}
          >
            {entries.map((entry) => (
              <figure key={entry.key} className="flex min-h-0 min-w-0 flex-col">
                <div
                  className="flex min-h-0 flex-1 items-center justify-center border border-border p-3"
                  style={CHECKER_BG_STYLE}
                >
                  {entry.node ??
                    (entry.src ? (
                      <AssetImage
                        src={entry.src}
                        alt={entry.label}
                        className="h-full w-full object-contain"
                        fallbackText="暂无图标资源"
                      />
                    ) : null)}
                </div>
                <figcaption className="font-mono mt-1.5 text-center text-3xs text-muted-foreground">
                  {entry.label}
                </figcaption>
              </figure>
            ))}
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
