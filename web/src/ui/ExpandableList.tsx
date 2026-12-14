/**
 * 限量列表：默认只渲染前若干项，列表末尾提供一次性的「展开全部」。
 *
 * 约定：
 * - 展开入口在列表下方，不放在顶部；
 * - 只展开、不收起，点击后入口消失；
 * - 展开状态属于本组件，所在小节折叠（子节点卸载）后自动清零。
 */

import { ChevronDown } from 'lucide-react';
import { Fragment, type ReactNode, useState } from 'react';

interface ExpandableListProps<T> {
  /** 完整数据列表。 */
  items: readonly T[];
  /** 默认展示条数。 */
  limit: number;
  /** 单项渲染函数。 */
  renderItem: (item: T, index: number) => ReactNode;
  /** 计数单位（如「条」「类」）。 */
  unit?: string;
  /** 列表容器样式。 */
  className?: string;
  /** 单项稳定键；省略时按序号。 */
  getKey?: (item: T, index: number) => string | number;
}

/** 一次性展开按钮：点击后由调用方切换为完全展开，按钮不再出现。 */
function ExpandMoreButton({
  label,
  onClick,
}: {
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="col-span-full flex w-fit items-center gap-0.5 text-3xs text-muted-foreground underline decoration-border underline-offset-2 hover:text-foreground cursor-pointer"
    >
      <ChevronDown className="h-3 w-3" />
      {label}
    </button>
  );
}

export function ExpandableList<T>({
  items,
  limit,
  renderItem,
  unit = '条',
  className = 'space-y-1',
  getKey,
}: ExpandableListProps<T>) {
  const [expanded, setExpanded] = useState(false);
  const visible = expanded ? items : items.slice(0, limit);

  return (
    <div className={className}>
      {visible.map((item, index) => (
        <Fragment key={getKey ? getKey(item, index) : index}>
          {renderItem(item, index)}
        </Fragment>
      ))}
      {!expanded && items.length > limit && (
        <ExpandMoreButton
          label={`展开全部（${items.length} ${unit}）`}
          onClick={() => setExpanded(true)}
        />
      )}
    </div>
  );
}
