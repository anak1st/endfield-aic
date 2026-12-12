/**
 * 右侧检视面板容器：集中面板宽度与展开 / 收起过渡。
 *
 * 宽度取自 CSS 变量 `--layout-inspector`，容器收起时收窄到 0 并由自身裁剪；
 * 内容按同一变量定宽，过渡过程中不会被压扁。`contentKey` 变化时重放内容换页入场动画。
 */

import type { ReactNode } from 'react';

interface SidePanelProps {
  open: boolean;
  /** 内容身份标识：变化时重放换页入场动画。 */
  contentKey?: string;
  children: ReactNode;
}

export function SidePanel({ open, contentKey, children }: SidePanelProps) {
  return (
    <aside
      aria-hidden={!open}
      className={`relative h-full shrink-0 overflow-hidden border-l border-border bg-card transition-[width,opacity] duration-200 ease-out ${
        open ? 'opacity-100' : 'pointer-events-none opacity-0'
      }`}
      style={{ width: open ? 'var(--layout-inspector)' : '0px' }}
    >
      <div
        key={contentKey}
        className="aic-fade-swap h-full"
        style={{ width: 'var(--layout-inspector)' }}
      >
        {children}
      </div>
    </aside>
  );
}
