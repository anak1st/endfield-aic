/**
 * 通用连体控件组：相邻控件共享一条边框并只保留整组外侧圆角。
 *
 * 组内每个直接子元素都应当渲染为一个带边框的控件（Button、Select 触发器或读数段）。
 */

import type { HTMLAttributes } from 'react';
import { cn } from '@/ui/cn';

export function ControlGroup({
  className,
  ...props
}: HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn(
        'inline-flex items-center -space-x-px [&>*]:rounded-none [&>*:first-child]:rounded-l-[2px] [&>*:last-child]:rounded-r-[2px]',
        className,
      )}
      {...props}
    />
  );
}
