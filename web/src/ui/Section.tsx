/**
 * 详情面板中的小节容器，统一标题字号与间距。
 */

import type { ReactNode } from 'react';

interface SectionProps {
  title: string;
  /** 标题行右侧的可选补充信息（状态、数量等）。 */
  trailing?: ReactNode;
  children: ReactNode;
}

export function Section({ title, trailing, children }: SectionProps) {
  return (
    <section>
      <div className="mb-2 flex items-center justify-between gap-2">
        <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
          {title}
        </span>
        {trailing}
      </div>
      {children}
    </section>
  );
}
