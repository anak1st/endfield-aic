/**
 * 工程机能风格下拉选择控件：基于 Radix Popover，统一处理定位、外部点击、焦点与 Esc。
 */

import { Popover } from 'radix-ui';
import { Check, ChevronDown } from 'lucide-react';
import { useState } from 'react';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

export interface SelectOption {
  value: string;
  label: string;
  /** 可选分类色点。 */
  swatchCss?: string;
}

interface SelectProps {
  value: string;
  options: SelectOption[];
  onValueChange: (value: string) => void;
  placeholder?: string;
  /** 下拉面板默认弹出侧，默认在下方。 */
  side?: 'top' | 'right' | 'bottom' | 'left';
  /** 下拉面板相对触发按钮的对齐方式，默认左对齐；设为 `end` 时向左下方展开。 */
  align?: 'start' | 'center' | 'end';
  className?: string;
  /** 下拉面板的层级类；位于 Dialog 内时传入高于对话框的层阶。 */
  panelClassName?: string;
}

export function Select({
  value,
  options,
  onValueChange,
  placeholder = '请选择',
  side = 'bottom',
  align = 'start',
  className,
  panelClassName,
}: SelectProps) {
  const [open, setOpen] = useState(false);
  const selected = options.find((opt) => opt.value === value) ?? null;

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button
          type="button"
          aria-haspopup="listbox"
          className={cn(
            'inline-flex h-7 shrink-0 items-center justify-between gap-2 rounded-[2px] border border-border bg-card px-2.5 text-xs font-medium text-foreground transition-colors hover:bg-accent focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring cursor-pointer',
            open && 'border-foreground/45 bg-card',
            className,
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
          </span>
          <ChevronDown
            className={cn(
              'h-3.5 w-3.5 shrink-0 text-muted-foreground transition-transform duration-150',
              open && 'rotate-180 text-foreground',
            )}
          />
        </button>
      </Popover.Trigger>

      <Popover.Portal>
        <Popover.Content
          side={side}
          align={align}
          sideOffset={6}
          onEscapeKeyDown={(event) => {
            event.stopPropagation();
          }}
          className={cn(
            Z_LAYER.POPOVER,
            panelClassName,
            'aic-popover-in max-h-72 min-w-[152px] overflow-y-auto rounded-[2px] border border-border bg-popover p-1 shadow-[0_8px_24px_rgba(15,23,42,0.12)] focus-visible:outline-none',
          )}
        >
          <div role="listbox">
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
                    'flex w-full items-center justify-between gap-4 rounded-[2px] px-2 py-1.5 text-left text-xs transition-colors cursor-pointer',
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
                  </span>
                  {active && <Check className="h-3 w-3 shrink-0 text-foreground" />}
                </button>
              );
            })}
          </div>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
