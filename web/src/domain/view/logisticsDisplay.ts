/**
 * 物流功能件通道的物品显示规则。
 *
 * 通道当前格只能容纳 0 或 1 件物品；物品准入口为空时回退展示配置的准入物品，
 * 但数量仍为 0，不能把配置回退误显示为在途 1 件。
 */

import type { LogisticsChannelRuntimeDetail } from '@/domain/model/game';

export interface LogisticsChannelItemDisplay {
  /** 要展示的物品标识；空槽且没有回退配置时为 `null`。 */
  itemId: string | null;
  /** 当前格内数量，只可能是 0 或 1。 */
  count: 0 | 1;
  /** 是否为空槽时展示的静态准入物品回退值。 */
  configuredFallback: boolean;
}

/** 计算单条物流通道要展示的物品与当前数量。 */
export function logisticsChannelItemDisplay(
  channel: Pick<LogisticsChannelRuntimeDetail, 'kind' | 'item'>,
  configuredItem: string | null | undefined,
): LogisticsChannelItemDisplay {
  if (channel.item) {
    return { itemId: channel.item, count: 1, configuredFallback: false };
  }
  if (channel.kind === 'admission' && configuredItem) {
    return { itemId: configuredItem, count: 0, configuredFallback: true };
  }
  return { itemId: null, count: 0, configuredFallback: false };
}
