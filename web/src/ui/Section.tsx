/**
 * 详情面板中的小节标题与计数（无业务语义，供各视图复用）。
 */

import type { ReactNode } from 'react';

interface SectionProps {
  title: string;
  count?: number;
  children: ReactNode;
}

export function Section({ title, count, children }: SectionProps) {
  return (
    <section>
      <div className="mb-2 flex items-center justify-between gap-2">
        <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
          {title}
        </span>
        {count !== undefined && (
          <span className="font-mono text-3xs text-muted-foreground">{count}</span>
        )}
      </div>
      {children}
    </section>
  );
}
