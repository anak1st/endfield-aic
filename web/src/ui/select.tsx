/**
 * 终末地工程风格轻量下拉选择控件（严格对齐 `h-7` 顶栏高度，零额外第三方依赖）。
 *
 * 支持前置语义标签、颜色识别点、异常红点、右侧等宽辅助信息（如尺寸或数量）以及键盘/外部点击收起。
 */

import { Check, ChevronDown } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { cn } from '@/ui/cn';

export interface SelectOption {
  value: string;
  label: string;
  /** 右侧辅助等宽说明（如 `70×70` 或数量）。 */
  meta?: string;
  /** 左侧分类色点 CSS 颜色值。 */
  swatchCss?: string;
  /** 是否显示异常警示红点。 */
  alertDot?: boolean;
}

interface SelectProps {
  value: string;
  options: SelectOption[];
  onValueChange: (value: string) => void;
  /** 触发按钮左侧弱化语义前缀（如 `地区` / `基地` / `分类`）。 */
  prefix?: string;
  placeholder?: string;
  className?: string;
  menuClassName?: string;
}

export function Select({
  value,
  options,
  onValueChange,
  prefix,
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
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('pointerdown', onPointerDown);
      window.removeEventListener('keydown', onKeyDown);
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
          'inline-flex h-7 items-center justify-between gap-2 rounded-[2px] border border-border bg-card px-2.5 text-xs font-medium text-foreground transition-colors hover:bg-accent cursor-pointer',
          open && 'border-foreground/50 bg-accent/60',
        )}
      >
        <span className="flex min-w-0 items-center gap-1.5">
          {prefix && (
            <span className="shrink-0 text-[11px] font-normal text-muted-foreground">
              {prefix}
            </span>
          )}
          {selected?.swatchCss && (
            <span
              className="h-2 w-2 shrink-0"
              style={{ backgroundColor: selected.swatchCss }}
            />
          )}
          <span className="truncate">{selected?.label ?? placeholder}</span>
          {selected?.meta && (
            <span className="font-mono-tech shrink-0 text-[10px] text-muted-foreground">
              {selected.meta}
            </span>
          )}
          {selected?.alertDot && (
            <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-destructive" />
          )}
        </span>
        <ChevronDown
          className={cn(
            'h-3.5 w-3.5 shrink-0 text-muted-foreground transition-transform',
            open && 'rotate-180 text-foreground',
          )}
        />
      </button>

      {open && (
        <div
          role="listbox"
          className={cn(
            'absolute left-0 top-full z-50 mt-1 max-h-72 min-w-full w-max overflow-y-auto rounded-[2px] border border-border bg-popover p-1 shadow-md',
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
                  'flex w-full items-center justify-between gap-4 rounded-[1px] px-2 py-1.5 text-left text-xs transition-colors cursor-pointer',
                  active
                    ? 'bg-accent font-medium text-foreground'
                    : 'text-foreground/85 hover:bg-muted',
                )}
              >
                <span className="flex min-w-0 items-center gap-1.5">
                  <span className="flex h-3.5 w-3.5 shrink-0 items-center justify-center">
                    {active && <Check className="h-3 w-3 text-foreground" />}
                  </span>
                  {opt.swatchCss && (
                    <span
                      className="h-2 w-2 shrink-0"
                      style={{ backgroundColor: opt.swatchCss }}
                    />
                  )}
                  <span className="truncate">{opt.label}</span>
                  {opt.alertDot && (
                    <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-destructive" />
                  )}
                </span>
                {opt.meta && (
                  <span className="font-mono-tech shrink-0 text-[10px] text-muted-foreground">
                    {opt.meta}
                  </span>
                )}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
