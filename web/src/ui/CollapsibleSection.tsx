/**
 * 可折叠小节：标题行常驻，内容按需展开。
 *
 * 用于侧栏收纳「端口、链路、BOM、图例」等长列表，默认收起以控制面板高度；
 * 标题右侧可放计数或状态文案，展开状态仅在本组件实例内维护。
 */

import { ChevronRight } from 'lucide-react';
import { type ReactNode, useState } from 'react';
import { cn } from '@/ui/cn';

interface CollapsibleSectionProps {
  /** 小节标题（英文语义 + 中文说明）。 */
  title: string;
  /** 标题右侧计数或摘要（如「8 口」「已接 6/8」）。 */
  hint?: string;
  /** 是否默认展开。 */
  defaultOpen?: boolean;
  /** 展开后在内容区顶部额外展示的操作区。 */
  toolbar?: ReactNode;
  children: ReactNode;
}

export function CollapsibleSection({
  title,
  hint,
  defaultOpen = false,
  toolbar,
  children,
}: CollapsibleSectionProps) {
  const [open, setOpen] = useState(defaultOpen);

  return (
    <section>
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen((value) => !value)}
        className="flex w-full items-center justify-between gap-2 py-1 text-left cursor-pointer"
      >
        <span className="flex min-w-0 items-center gap-1">
          <ChevronRight
            className={cn(
              'h-3 w-3 shrink-0 text-muted-foreground transition-transform',
              open && 'rotate-90',
            )}
          />
          <span className="font-mono truncate text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
            {title}
          </span>
        </span>
        {hint && (
          <span className="font-mono shrink-0 text-3xs text-muted-foreground">
            {hint}
          </span>
        )}
      </button>
      {open && (
        <div className="mt-1 space-y-1">
          {toolbar}
          {children}
        </div>
      )}
    </section>
  );
}
