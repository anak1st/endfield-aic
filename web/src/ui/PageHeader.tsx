/**
 * 全屏页面共用顶栏：保持固定高度与返回按钮位置，切页时控件不跳动。
 */

import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/ui/Button';

interface PageHeaderProps {
  /** 返回按钮文案（如「返回游戏」「返回蓝图库」）。 */
  backLabel: string;
  /** 返回按钮悬停提示。 */
  backTitle?: string;
  /** 点击返回回调。 */
  onBack: () => void;
  /** 页面主标题。 */
  title: string;
  /** 可选轻量副标题（位于主标题右侧，等宽字体）。 */
  subtitle?: string;
  /** 中间内联控件区（如筛选条、搜索框）。 */
  children?: ReactNode;
  /** 右侧操作区（建议统一使用默认 `h-7` 按钮）。 */
  actions?: ReactNode;
}

export function PageHeader({
  backLabel,
  backTitle,
  onBack,
  title,
  subtitle,
  children,
  actions,
}: PageHeaderProps) {
  return (
    <header className="flex h-12 shrink-0 items-center gap-4 border-b border-border bg-card px-4">
      <div
        className={`flex min-w-0 items-center gap-4 ${children ? 'shrink' : 'flex-1'}`}
      >
        <Button
          size="default"
          variant="outline"
          className="shrink-0 gap-1.5 px-2.5"
          onClick={onBack}
          title={backTitle ?? `${backLabel} (ESC)`}
        >
          <ArrowLeft className="h-3.5 w-3.5" />
          <span>{backLabel}</span>
        </Button>

        <div className="flex min-w-0 items-center gap-2">
          <span
            aria-hidden
            className="h-3.5 w-1 shrink-0 bg-signal ring-1 ring-foreground/20"
          />
          <h1
            title={title}
            className="truncate text-sm font-semibold leading-none text-foreground"
          >
            {title}
          </h1>
          {subtitle && (
            <span className="font-mono hidden shrink-0 text-2xs leading-none text-muted-foreground sm:inline">
              {subtitle}
            </span>
          )}
        </div>
      </div>

      {children && (
        <div className="ml-1 flex min-w-0 flex-1 items-center gap-2">
          {children}
        </div>
      )}

      {actions && (
        <div className="ml-auto flex shrink-0 items-center gap-2">
          {actions}
        </div>
      )}
    </header>
  );
}
