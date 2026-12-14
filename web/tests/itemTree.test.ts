import { describe, expect, it } from 'vitest';
import {
  buildItemTree,
  candidateRecipesForItem,
  layoutItemTree,
} from '@/domain/itemTree';

describe('itemTree 无环横向合成树与 Tidy Tree 布局', () => {
  it('高容武陵电池构建出无环左→右树并在衡息壤返料处截断循环', () => {
    const root = buildItemTree('battery_wuling_hc');
    expect(root.isRoot).toBe(true);
    expect(root.children.length).toBeGreaterThan(0);

    const layout = layoutItemTree(root);
    expect(layout.totalNodes).toBeGreaterThan(4);
    expect(layout.maxDepth).toBeGreaterThanOrEqual(2);

    // 确认存在自返料循环截断叶节点（如 1阶阵列·衡 60% 返料或种植↔采种）
    const cycleStops = layout.nodes.filter((n) => n.node.cycleStop);
    expect(cycleStops.length).toBeGreaterThan(0);
    for (const stop of cycleStops) {
      expect(stop.node.children).toHaveLength(0);
    }

    // 根节点位于最右列，且纵坐标精确等于其首尾子节点的垂直中点
    const posById = new Map(layout.nodes.map((p) => [p.node.nodeId, p]));
    const rootPos = posById.get('root')!;
    for (const other of layout.nodes) {
      expect(other.x).toBeLessThanOrEqual(rootPos.x);
    }
    const firstChildY = posById.get(root.children[0]!.nodeId)!.y;
    const lastChildY = posById.get(
      root.children[root.children.length - 1]!.nodeId,
    )!.y;
    expect(rootPos.y).toBe((firstChildY + lastChildY) / 2);
  });

  it('支持按物品覆写候选配方并即时切换上游树枝', () => {
    const alts = candidateRecipesForItem('xiranite');
    expect(alts.length).toBeGreaterThanOrEqual(2);

    const byGas = alts.find((r) => r.id === 'xiranite_from_xiragen');
    expect(byGas).toBeDefined();

    const tree = buildItemTree('xiranite', {
      xiranite: 'xiranite_from_xiragen',
    });
    expect(tree.recipe?.id).toBe('xiranite_from_xiragen');
    expect(tree.children.some((c) => c.itemId === 'xiragen')).toBe(true);
  });

  it('折叠子树时准确统计被隐藏的后代节点数并减少布局节点', () => {
    const full = layoutItemTree(buildItemTree('battery_wuling_sc'));
    const collapsed = buildItemTree(
      'battery_wuling_sc',
      {},
      new Set(['root.0']),
    );
    const firstChild = collapsed.children[0]!;
    expect(firstChild.collapsed).toBe(true);
    expect(firstChild.hiddenDescendants).toBeGreaterThan(0);
    const compact = layoutItemTree(collapsed);
    expect(compact.totalNodes).toBe(
      full.totalNodes - firstChild.hiddenDescendants,
    );
  });
});
