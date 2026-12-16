/**
 * 统一按钮原语：提供默认、信号黄、描边、幽灵与危险五种风格，以及多档固定高度。
 */

import { type VariantProps, cva } from 'class-variance-authority';
import * as React from 'react';
import { cn } from '@/ui/cn';

const buttonVariants = cva(
  'inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-[2px] border border-transparent text-xs font-medium transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-45 cursor-pointer',
  {
    variants: {
      variant: {
        default:
          'border-primary bg-primary text-primary-foreground hover:bg-primary/90',
        signal:
          'border-foreground/25 bg-signal text-signal-foreground hover:bg-signal/90',
        outline:
          'border-border bg-card text-foreground hover:bg-accent hover:text-accent-foreground',
        ghost:
          'border-transparent text-muted-foreground hover:bg-accent hover:text-foreground',
        destructive:
          'border-destructive bg-destructive text-destructive-foreground hover:bg-destructive/90',
      },
      size: {
        default: 'h-7 px-2 text-xs',
        sm: 'h-6 px-2 text-2xs',
        icon: 'h-7 w-7',
        'icon-sm': 'h-6 w-6',
        'icon-xs': 'h-5 w-5',
      },
    },
    defaultVariants: {
      variant: 'outline',
      size: 'default',
    },
  },
);

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {}

export const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, type = 'button', ...props }, ref) => (
    <button
      ref={ref}
      type={type}
      className={cn(buttonVariants({ variant, size, className }))}
      {...props}
    />
  ),
);
Button.displayName = 'Button';
