/**
 * 物流通道物品显示：准入口空槽回退静态准入物品且数量为 0，其余功能件只显示当前物品。
 */

import { describe, expect, it } from 'vitest';
import { logisticsChannelItemDisplay } from '@/domain/view/logisticsDisplay';

describe('logisticsChannelItemDisplay', () => {
  it('准入口当前有物品时显示当前物品 ×1', () => {
    expect(
      logisticsChannelItemDisplay({ kind: 'admission', item: 'cuprium_ore' }, 'originium_ore'),
    ).toEqual({ itemId: 'cuprium_ore', count: 1, configuredFallback: false });
  });

  it('准入口当前为空时回退展示配置的准入物品，但数量必须是 ×0', () => {
    expect(
      logisticsChannelItemDisplay({ kind: 'admission', item: null }, 'originium_ore'),
    ).toEqual({ itemId: 'originium_ore', count: 0, configuredFallback: true });
    expect(
      logisticsChannelItemDisplay({ kind: 'admission', item: null }, 'water_clean'),
    ).toEqual({ itemId: 'water_clean', count: 0, configuredFallback: true });
  });

  it('准入口没有配置也没有在途物品时只显示空槽 ×0', () => {
    expect(logisticsChannelItemDisplay({ kind: 'admission', item: null }, null)).toEqual({
      itemId: null,
      count: 0,
      configuredFallback: false,
    });
  });

  it('分流器、汇流器、桥接器通道只显示当前物品，空槽不回退配置', () => {
    for (const kind of ['splitter', 'converger', 'connector_ns', 'connector_ew'] as const) {
      expect(logisticsChannelItemDisplay({ kind, item: null }, 'originium_ore')).toEqual({
        itemId: null,
        count: 0,
        configuredFallback: false,
      });
      expect(logisticsChannelItemDisplay({ kind, item: 'xiranite' }, 'originium_ore')).toEqual({
        itemId: 'xiranite',
        count: 1,
        configuredFallback: false,
      });
    }
  });
});
