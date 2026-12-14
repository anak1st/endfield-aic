/**
 * 全屏页面统一顶栏：固定高度、左侧返回按钮 + 标题 + 副标题、中间扩展槽与右侧操作槽。
 *
 * 所有全屏路由页面共用同一高度（`h-12`）与控件高度（`h-7`），保证切页不跳动、同一行基线对齐。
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
    <header className="flex h-12 shrink-0 items-center gap-3 border-b border-border bg-card px-4">
      <div className="flex min-w-0 shrink-0 items-center gap-3">
        <Button
          size="default"
          variant="outline"
          className="gap-1.5 px-2.5"
          onClick={onBack}
          title={backTitle ?? `${backLabel} (ESC)`}
        >
          <ArrowLeft className="h-3.5 w-3.5" />
          <span>{backLabel}</span>
        </Button>

        <span aria-hidden className="h-4 w-px shrink-0 bg-border" />

        <div className="flex min-w-0 items-center gap-2">
          <span
            aria-hidden
            className="h-3.5 w-1 shrink-0 bg-signal ring-1 ring-foreground/20"
          />
          <h1 className="truncate text-sm font-semibold leading-none text-foreground">
            {title}
          </h1>
          {subtitle && (
            <span className="font-mono shrink-0 text-2xs leading-none text-muted-foreground">
              {subtitle}
            </span>
          )}
        </div>
      </div>

      {children && (
        <>
          <span aria-hidden className="h-4 w-px shrink-0 bg-border" />
          <div className="flex min-w-0 flex-1 items-center gap-2">
            {children}
          </div>
        </>
      )}

      {actions && (
        <div
          className={`flex shrink-0 items-center gap-2 ${children ? '' : 'ml-auto'}`}
        >
          {actions}
        </div>
      )}
    </header>
  );
}
