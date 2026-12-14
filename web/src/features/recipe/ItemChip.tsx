/**
 * 可点击物品条：图标 + 名称 + 可选数量/速率，是配方与链条视图的统一交互单元。
 */

import { itemIconUrl } from '@/domain/catalog';
import type { ItemDef } from '@/domain/types';
import { formatAmount, formatPerMin } from './format';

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
  /** 视觉语义：配方输入、配方产出、激活消耗或普通物品。 */
  tone?: 'input' | 'output' | 'activation' | 'plain';
  /** 可选前置微标签（例如「激活」），与物品条共享同一边框和行高。 */
  prefix?: string;
  /** 在链条中的弱化样式（更紧凑）。 */
  dense?: boolean;
  /** 是否绘制外框；嵌在已有边框的行内时关闭。 */
  bordered?: boolean;
}

const TONE_CLASS: Record<'input' | 'output' | 'activation' | 'plain', string> = {
  input: 'border-border bg-background/70 hover:bg-accent',
  output: 'border-border bg-card hover:bg-accent',
  activation: 'border-amber-600/40 bg-amber-500/8 hover:bg-amber-500/15',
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
  dense = false,
  bordered = true,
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
        className={`${dense ? 'h-3.5 w-3.5' : 'h-4 w-4'} shrink-0 object-contain`}
      />
      <span className="max-w-[104px] truncate">{name}</span>
      {trailingText !== undefined && (
        <span
          className={`font-mono shrink-0 text-3xs ${
            trailing === 'rate' ? '' : 'text-muted-foreground'
          }`}
        >
          {trailingText}
        </span>
      )}
    </>
  );

  const className = `inline-flex max-w-full items-center gap-1 rounded-[2px] px-1.5 text-3xs leading-5 text-foreground ${
    bordered ? `border ${TONE_CLASS[tone]}` : ''
  } ${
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
