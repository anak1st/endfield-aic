/**
 * 素材大图对照覆盖层：把「图标 / 结构图」并排放到全屏查看。
 *
 * 侧栏只保留 128px 预览用于识别，细节对照统一走本覆盖层，避免面板被图片撑长。
 */

import { X } from 'lucide-react';
import { type ReactNode, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';
import { CHECKER_BG_STYLE } from './AssetImage';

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
  title: string;
  entries: ZoomEntry[];
  onClose: () => void;
}

export function AssetZoomOverlay({ title, entries, onClose }: AssetZoomOverlayProps) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  return createPortal(
    <div
      className={`fixed inset-0 ${Z_LAYER.LIGHTBOX} flex items-center justify-center bg-foreground/70 p-6`}
      onClick={onClose}
      role="presentation"
    >
      <div
        className="flex h-full max-h-[86vh] w-full max-w-6xl flex-col border border-border bg-card"
        onClick={(event) => event.stopPropagation()}
      >
        <div className="flex items-center justify-between gap-2 border-b border-border px-3 py-2">
          <h2 className="truncate text-sm font-semibold text-foreground">{title}</h2>
          <Button size="icon-sm" variant="ghost" onClick={onClose} title="关闭大图">
            <X className="h-3.5 w-3.5" />
          </Button>
        </div>
        <div className="grid min-h-0 flex-1 gap-3 p-3" style={{ gridTemplateColumns: `repeat(${entries.length}, minmax(0, 1fr))` }}>
          {entries.map((entry) => (
            <figure key={entry.key} className="flex min-h-0 min-w-0 flex-col">
              <div
                className="flex min-h-0 flex-1 items-center justify-center border border-border p-3"
                style={CHECKER_BG_STYLE}
              >
                {entry.node ?? (
                  <img
                    src={entry.src}
                    alt={entry.label}
                    className="h-full w-full object-contain"
                  />
                )}
              </div>
              <figcaption className="font-mono mt-1 text-center text-3xs text-muted-foreground">
                {entry.label}
              </figcaption>
            </figure>
          ))}
        </div>
      </div>
    </div>,
    document.body,
  );
}
