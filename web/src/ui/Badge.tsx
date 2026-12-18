/**
 * 统一语义标签原语：全站标签与小号按钮、物品条共享同一高度（`h-6`）、同一圆角
 *（`rounded-[2px]`）、同一字号（`text-3xs`）与语义色板。
 */

import { type VariantProps, cva } from 'class-variance-authority';
import type * as React from 'react';
import { cn } from '@/ui/cn';

const badgeVariants = cva(
  'inline-flex h-6 shrink-0 items-center justify-center gap-1 whitespace-nowrap rounded-[2px] border px-1.5 text-3xs font-medium leading-none tracking-tight',
  {
    variants: {
      variant: {
        default: 'border-foreground/15 bg-primary text-primary-foreground',
        secondary: 'border-border bg-secondary text-secondary-foreground',
        outline: 'border-border bg-card text-foreground',
        signal:
          'border-foreground/25 bg-signal text-signal-foreground font-semibold',
        destructive: 'border-destructive/30 bg-destructive/10 text-destructive',
        success: 'border-emerald-700/25 bg-emerald-50 text-emerald-800',
        warning: 'border-amber-700/30 bg-amber-50 text-amber-800',
        environment: 'border-violet-700/30 bg-violet-50 text-violet-800',
        formation: 'border-teal-700/30 bg-teal-50 text-teal-800',
      },
    },
    defaultVariants: {
      variant: 'outline',
    },
  },
);

export interface BadgeProps
  extends React.HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeVariants> {}

export function Badge({ className, variant, ...props }: BadgeProps) {
  return (
    <span className={cn(badgeVariants({ variant }), className)} {...props} />
  );
}
