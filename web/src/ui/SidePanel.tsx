/**
 * 右侧检视面板容器：固定宽度、内部滚动由内容自行处理。
 *
 * 宽度取自 CSS 变量 `--layout-inspector`；`contentKey` 变化时重放内容换页入场动画。
 */

import type { ReactNode } from 'react';

interface SidePanelProps {
  /** 内容身份标识：变化时重放换页入场动画。 */
  contentKey?: string;
  children: ReactNode;
}

export function SidePanel({ contentKey, children }: SidePanelProps) {
  return (
    <aside
      className="relative h-full shrink-0 overflow-hidden border-l border-border bg-card"
      style={{ width: 'var(--layout-inspector)' }}
    >
      <div key={contentKey} className="aic-fade-swap h-full">
        {children}
      </div>
    </aside>
  );
}
