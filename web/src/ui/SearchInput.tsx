/**
 * 页面筛选栏通用搜索框：放大镜、输入框与清空按钮统一为此组件。
 */

import { Search, X } from 'lucide-react';
import { cn } from '@/ui/cn';

interface SearchInputProps {
  value: string;
  onValueChange: (value: string) => void;
  placeholder: string;
  ariaLabel: string;
  /** 清空按钮的提示文字，同时用作可访问名称。 */
  clearLabel?: string;
  className?: string;
  /** 输入框自身的宽度等样式覆写；外层容器样式用 `className`。 */
  inputClassName?: string;
}

export function SearchInput({
  value,
  onValueChange,
  placeholder,
  ariaLabel,
  clearLabel = '清空搜索内容',
  className,
  inputClassName,
}: SearchInputProps) {
  return (
    <div className={cn('relative flex items-center', className)}>
      <Search className="pointer-events-none absolute left-2 h-3.5 w-3.5 text-muted-foreground" />
      <input
        type="text"
        value={value}
        onChange={(event) => onValueChange(event.target.value)}
        placeholder={placeholder}
        aria-label={ariaLabel}
        className={cn(
          'h-7 w-44 rounded-[2px] border border-border bg-background pl-7 pr-6 text-xs text-foreground outline-none focus:border-foreground/50 lg:w-52',
          inputClassName,
        )}
      />
      {value && (
        <button
          type="button"
          aria-label={clearLabel}
          title={clearLabel}
          onClick={() => onValueChange('')}
          className="absolute right-1.5 text-muted-foreground hover:text-foreground cursor-pointer"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      )}
    </div>
  );
}
