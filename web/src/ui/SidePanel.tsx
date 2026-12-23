/**
 * 右侧检视面板容器：固定宽度、内部滚动由内容自行处理。
 *
 * 宽度取自 CSS 变量 `--layout-inspector`；传入 `contentKey` 时仅做零位移轻淡入，
 * 省略 `contentKey` 时保持外层与骨架完全静止。
 */

import type { ReactNode } from 'react';

interface SidePanelProps {
  /** 可选内容身份标识：传入且变化时重放零位移轻淡入。 */
  contentKey?: string;
  children: ReactNode;
}

export function SidePanel({ contentKey, children }: SidePanelProps) {
  return (
    <aside
      className="relative h-full shrink-0 overflow-hidden border-l border-border bg-card"
      style={{ width: 'var(--layout-inspector)' }}
    >
      {contentKey !== undefined ? (
        <div key={contentKey} className="aic-fade-swap h-full">
          {children}
        </div>
      ) : (
        <div className="h-full">{children}</div>
      )}
    </aside>
  );
}
