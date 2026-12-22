/**
 * 工程机能风格下拉选择控件：基于 Radix Select，统一处理键盘导航、焦点与 ARIA 状态。
 */

import { Select as SelectPrimitive } from 'radix-ui';
import { Check, ChevronDown } from 'lucide-react';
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
  /** 是否禁用选择（用于只读展示当前值）。 */
  disabled?: boolean;
  /** 可访问标签，用于屏幕阅读器与自动化定位。 */
  ariaLabel?: string;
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
  disabled = false,
  ariaLabel,
}: SelectProps) {
  const selected = options.find((opt) => opt.value === value) ?? null;

  return (
    <SelectPrimitive.Root
      value={value}
      onValueChange={onValueChange}
      disabled={disabled}
    >
      <SelectPrimitive.Trigger asChild>
        <button
          type="button"
          aria-label={ariaLabel}
          disabled={disabled}
          className={cn(
            'group inline-flex h-7 shrink-0 items-center justify-between gap-2 rounded-[2px] border border-border bg-card px-2.5 text-xs font-medium leading-none text-foreground transition-colors hover:bg-accent focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring data-[state=open]:border-foreground/45 cursor-pointer disabled:cursor-not-allowed disabled:opacity-70 disabled:hover:bg-card',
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
            <SelectPrimitive.Value placeholder={placeholder} className="truncate leading-none">
              {selected?.label ?? placeholder}
            </SelectPrimitive.Value>
          </span>
          <SelectPrimitive.Icon asChild>
            <ChevronDown className="h-3.5 w-3.5 shrink-0 text-muted-foreground transition-transform duration-150 group-data-[state=open]:rotate-180" />
          </SelectPrimitive.Icon>
        </button>
      </SelectPrimitive.Trigger>

      <SelectPrimitive.Portal>
        <SelectPrimitive.Content
          position="popper"
          side={side}
          align={align}
          sideOffset={6}
          className={cn(
            Z_LAYER.POPOVER,
            panelClassName,
            'aic-popover-in max-h-72 min-w-[152px] overflow-y-auto rounded-[2px] border border-border bg-popover p-1 text-xs text-foreground shadow-[0_8px_24px_rgba(15,23,42,0.12)] focus-visible:outline-none',
          )}
        >
          <SelectPrimitive.Viewport>
            {options.map((opt) => {
              const active = opt.value === value;
              return (
                <SelectPrimitive.Item
                  key={opt.value}
                  value={opt.value}
                  textValue={opt.label}
                  className={cn(
                    'relative flex w-full items-center justify-between gap-4 rounded-[2px] px-2 py-1.5 text-left text-xs transition-colors cursor-pointer select-none outline-none',
                    'data-[highlighted]:bg-muted/80 data-[state=checked]:bg-accent data-[state=checked]:font-medium',
                  )}
                >
                  <span className="flex min-w-0 items-center gap-2">
                    {opt.swatchCss && (
                      <span
                        className="h-1.5 w-1.5 shrink-0"
                        style={{ backgroundColor: opt.swatchCss }}
                      />
                    )}
                    <SelectPrimitive.ItemText>{opt.label}</SelectPrimitive.ItemText>
                  </span>
                  {active && (
                    <SelectPrimitive.ItemIndicator className="absolute right-2">
                      <Check className="h-3 w-3 shrink-0 text-foreground" />
                    </SelectPrimitive.ItemIndicator>
                  )}
                </SelectPrimitive.Item>
              );
            })}
          </SelectPrimitive.Viewport>
        </SelectPrimitive.Content>
      </SelectPrimitive.Portal>
    </SelectPrimitive.Root>
  );
}
