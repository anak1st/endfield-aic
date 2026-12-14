/**
 * 详情面板中的小节容器，统一标题字号与间距。
 */

import type { ReactNode } from 'react';

interface SectionProps {
  title: string;
  children: ReactNode;
}

export function Section({ title, children }: SectionProps) {
  return (
    <section>
      <div className="mb-2">
        <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
          {title}
        </span>
      </div>
      {children}
    </section>
  );
}
