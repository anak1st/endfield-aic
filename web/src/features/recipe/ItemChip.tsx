/**
 * 可点击物品条：图标 + 名称 + 可选数量/速率，是配方与链条视图的统一交互单元。
 */

import { itemIconUrl } from '@/domain/view/catalogDisplay';
import type { ItemDef } from '@/domain/model/catalog';
import { formatAmount, formatPerMin } from './format';
import { formatChance } from '@/domain/production/recipes';

interface ItemChipProps {
  itemId: string;
  item: ItemDef | undefined;
  /** 单周期数量；省略时不展示数量。 */
  amount?: number;
  /** 每分钟速率，仅用于悬浮提示。 */
  perMin?: number;
  /** 尾部数字显示单周期数量还是每分钟速率，默认数量。 */
  trailing?: 'amount' | 'rate';
  /** 点击回调；未提供时渲染为静态标签。 */
  onPick?: (itemId: string) => void;
  /** 视觉语义：配方输入、配方产出、激活消耗、缺料高亮或普通物品。 */
  tone?: 'input' | 'output' | 'activation' | 'missing' | 'plain';
  /** 可选前置微标签（例如「激活」），与物品条共享同一边框和行高。 */
  prefix?: string;
  /** 随机产出概率（0..1），写在数量之后、同一个按钮内部。 */
  probability?: number | null;
}

const TONE_CLASS: Record<
  'input' | 'output' | 'activation' | 'missing' | 'plain',
  string
> = {
  input: 'border-border bg-background/70 hover:bg-accent',
  output: 'border-border bg-card hover:bg-accent',
  activation: 'border-amber-600/40 bg-amber-500/8 hover:bg-amber-500/15',
  missing:
    'border-destructive/55 bg-destructive/10 text-destructive hover:bg-destructive/15',
  plain: 'border-border bg-card hover:bg-accent',
};

export function ItemChip({
  itemId,
  item,
  amount,
  perMin,
  trailing = 'amount',
  onPick,
  tone = 'plain',
  prefix,
  probability = null,
}: ItemChipProps) {
  const name = item?.name ?? itemId;
  const trailingText =
    trailing === 'rate'
      ? perMin !== undefined
        ? `${formatPerMin(perMin)}/min`
        : undefined
      : amount !== undefined
        ? `×${formatAmount(amount)}`
        : undefined;
  const title = [
    name,
    amount !== undefined ? `单周期 ×${formatAmount(amount)}` : '',
    perMin !== undefined ? `满载 ${formatPerMin(perMin)}/min` : '',
    probability !== null ? `${formatChance(probability)} 概率` : '',
  ]
    .filter(Boolean)
    .join(' · ');

  const content = (
    <>
      {prefix && (
        <span className="font-mono shrink-0 text-3xs font-medium text-amber-800">
          {prefix}
        </span>
      )}
      <img
        src={itemIconUrl(itemId)}
        alt=""
        className="h-4 w-4 shrink-0 object-contain"
      />
      <span className="max-w-[104px] truncate">{name}</span>
      {trailingText !== undefined && (
        <span className="font-mono shrink-0 text-3xs tabular-nums text-muted-foreground">
          {trailingText}
        </span>
      )}
      {probability !== null && (
        <span className="font-mono shrink-0 text-3xs tabular-nums text-muted-foreground">
          {formatChance(probability)}
        </span>
      )}
    </>
  );

  const className = `inline-flex h-6 max-w-full items-center gap-1 rounded-[2px] border ${
    tone === 'missing' ? '' : 'text-foreground'
  } ${TONE_CLASS[tone]} px-1.5 text-3xs leading-none transition-colors ${
    onPick ? 'cursor-pointer' : ''
  }`;

  if (!onPick) {
    return (
      <span className={className} title={title}>
        {content}
      </span>
    );
  }

  return (
    <button
      type="button"
      className={className}
      title={`${title} · 点击查看物品`}
      onClick={() => onPick(itemId)}
    >
      {content}
    </button>
  );
}
