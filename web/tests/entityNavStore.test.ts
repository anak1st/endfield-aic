/**
 * 关联实体导航栈测试：覆盖压栈回退与不同树层独立保存配方覆写。
 */

import { beforeEach, describe, expect, it } from 'vitest';
import {
  openEntity,
  openItemChain,
  pushEntity,
  pushItemChain,
  useEntityNavStore,
} from '../src/store/entityNavStore';

describe('统一实体与合成树导航栈', () => {
  beforeEach(() => {
    useEntityNavStore.getState().close();
  });

  it('支持物品、合成树与关联实体无限压栈并逐层回退', () => {
    openEntity({ kind: 'item', id: 'battery_wuling_hc' });
    pushItemChain('battery_wuling_hc');
    pushEntity({ kind: 'item', id: 'cuprium_bright_cube' });
    pushItemChain('cuprium_bright_cube');
    pushEntity({ kind: 'building', id: 'reactor_gas' });

    const { stack } = useEntityNavStore.getState();
    expect(stack.map((r) => `${r.kind}:${r.id}`)).toEqual([
      'item:battery_wuling_hc',
      'chain:battery_wuling_hc',
      'item:cuprium_bright_cube',
      'chain:cuprium_bright_cube',
      'building:reactor_gas',
    ]);

    useEntityNavStore.getState().pop();
    expect(useEntityNavStore.getState().stack).toHaveLength(4);

    useEntityNavStore.getState().jumpTo(1);
    expect(useEntityNavStore.getState().stack.map((r) => r.kind)).toEqual([
      'item',
      'chain',
    ]);
  });

  it('不同层级的合成树独立保留各自配方覆写，回退不丢失', () => {
    openItemChain('battery_wuling_hc');
    useEntityNavStore
      .getState()
      .setTopChainOverride('xiranite', 'xiranite_from_stabilized_carbon');

    pushEntity({ kind: 'item', id: 'xiranite' });
    pushItemChain('xiranite');
    useEntityNavStore
      .getState()
      .setTopChainOverride('carbon_block', 'refine_carbon_from_sandleaf');

    // 回退两层回到第一棵合成树
    useEntityNavStore.getState().pop();
    useEntityNavStore.getState().pop();
    const top = useEntityNavStore.getState().stack[0];
    expect(top?.kind).toBe('chain');
    if (top?.kind === 'chain') {
      expect(top.overrides).toEqual({
        xiranite: 'xiranite_from_stabilized_carbon',
      });
    }

    useEntityNavStore.getState().resetTopChainOverrides();
    const resetTop = useEntityNavStore.getState().stack[0];
    if (resetTop?.kind === 'chain') {
      expect(resetTop.overrides).toEqual({});
    }
  });
});
