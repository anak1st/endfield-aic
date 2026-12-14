/**
 * 终末地极简工程风格下拉选择控件（严格对齐 `h-7` 顶栏高度，零额外第三方依赖）。
 *
 * 触发按钮只呈现当前选中项名称，避免冗余前缀与辅助数字堆积；
 * 展开菜单左对齐文字、右侧轻量展示辅助信息或勾选态。
 */

import { Check, ChevronDown } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { cn } from '@/ui/cn';

export interface SelectOption {
  value: string;
  label: string;
  /** 仅在展开列表中展示的右侧轻量辅助说明（如 `70×70`）。 */
  meta?: string;
  /** 仅在展开列表中展示的左侧极细分类色点。 */
  swatchCss?: string;
  /** 是否显示异常警示红点。 */
  alertDot?: boolean;
}

interface SelectProps {
  value: string;
  options: SelectOption[];
  onValueChange: (value: string) => void;
  placeholder?: string;
  className?: string;
  menuClassName?: string;
}

export function Select({
  value,
  options,
  onValueChange,
  placeholder = '请选择',
  className,
  menuClassName,
}: SelectProps) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement | null>(null);
  const selected = options.find((opt) => opt.value === value) ?? null;

  useEffect(() => {
    if (!open) return;
    const onPointerDown = (e: PointerEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        setOpen(false);
      } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault();
        if (options.length === 0) return;
        const idx = options.findIndex((o) => o.value === value);
        const step = e.key === 'ArrowDown' ? 1 : -1;
        const nextIdx = (idx + step + options.length) % options.length;
        onValueChange(options[nextIdx].value);
      }
    };
    window.addEventListener('pointerdown', onPointerDown);
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('pointerdown', onPointerDown);
      window.removeEventListener('keydown', onKeyDown, true);
    };
  }, [open, options, value, onValueChange]);

  return (
    <div ref={rootRef} className={cn('relative shrink-0', className)}>
      <button
        type="button"
        aria-haspopup="listbox"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
        className={cn(
          'inline-flex h-7 items-center justify-between gap-2 rounded-[2px] border border-border bg-background/70 px-2 text-xs font-medium text-foreground transition-colors hover:bg-accent/80 cursor-pointer',
          open && 'border-foreground/45 bg-card',
        )}
      >
        <span className="flex min-w-0 items-center gap-2">
          {selected?.swatchCss && (
            <span
              className="h-1.5 w-1.5 shrink-0"
              style={{ backgroundColor: selected.swatchCss }}
            />
          )}
          <span className="truncate">{selected?.label ?? placeholder}</span>
          {selected?.alertDot && (
            <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-destructive" />
          )}
        </span>
        <ChevronDown
          className={cn(
            'h-3.5 w-3.5 shrink-0 text-muted-foreground transition-transform duration-150',
            open && 'rotate-180 text-foreground',
          )}
        />
      </button>

      {open && (
        <div
          role="listbox"
          className={cn(
            'absolute left-0 top-full z-50 mt-1 max-h-72 min-w-[140px] w-max overflow-y-auto rounded-[2px] border border-border bg-popover p-1 shadow-[0_6px_20px_rgba(15,23,42,0.1)]',
            menuClassName,
          )}
        >
          {options.map((opt) => {
            const active = opt.value === value;
            return (
              <button
                key={opt.value}
                type="button"
                role="option"
                aria-selected={active}
                onClick={() => {
                  onValueChange(opt.value);
                  setOpen(false);
                }}
                className={cn(
                  'flex w-full items-center justify-between gap-4 rounded-[1px] px-2 py-2 text-left text-xs transition-colors cursor-pointer',
                  active
                    ? 'bg-accent font-medium text-foreground'
                    : 'text-foreground/80 hover:bg-muted/80 hover:text-foreground',
                )}
              >
                <span className="flex min-w-0 items-center gap-2">
                  {opt.swatchCss && (
                    <span
                      className="h-1.5 w-1.5 shrink-0"
                      style={{ backgroundColor: opt.swatchCss }}
                    />
                  )}
                  <span className="truncate">{opt.label}</span>
                  {opt.alertDot && (
                    <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-destructive" />
                  )}
                </span>
                <span className="flex shrink-0 items-center gap-2">
                  {opt.meta && (
                    <span className="font-mono text-3xs text-muted-foreground">
                      {opt.meta}
                    </span>
                  )}
                  {active && <Check className="h-3 w-3 text-foreground" />}
                </span>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
