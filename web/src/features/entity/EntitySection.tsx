/**
 * 实体详情内的小节标题与计数。
 */

import type { ReactNode } from 'react';

interface EntitySectionProps {
  title: string;
  count?: number;
  children: ReactNode;
}

export function EntitySection({ title, count, children }: EntitySectionProps) {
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
