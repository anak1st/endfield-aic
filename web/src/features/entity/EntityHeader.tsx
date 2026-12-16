/**
 * 实体弹窗共用标题栏：图标、名称、ID、标签和可选操作区。
 *
 * 图标与操作区通过插槽传入，具体外观仍由实体类型决定。
 */

import type { ReactNode } from 'react';
import { cn } from '@/ui/cn';

interface EntityHeaderProps {
  icon: ReactNode;
  /** 图标容器的外观（底色、边框与内边距）。 */
  iconClassName?: string;
  name: string;
  id: string;
  badges?: ReactNode;
  actions?: ReactNode;
}

export function EntityHeader({
  icon,
  iconClassName,
  name,
  id,
  badges,
  actions,
}: EntityHeaderProps) {
  return (
    <header className="flex items-stretch gap-3">
      <div
        className={cn(
          'flex w-14 shrink-0 items-center justify-center',
          iconClassName,
        )}
      >
        {icon}
      </div>
      <div className="min-w-0 flex-1">
        <h2 className="truncate text-base font-semibold text-foreground">
          {name}
        </h2>
        <p className="font-mono text-3xs text-muted-foreground select-text">
          {id}
        </p>
        {badges && (
          <div className="mt-1.5 flex flex-wrap items-center gap-1">
            {badges}
          </div>
        )}
      </div>
      {actions && (
        <div className="flex shrink-0 items-center gap-2">{actions}</div>
      )}
    </header>
  );
}
