/**
 * 物品合成树布局与默认配方展开测试：覆盖环路截断、折叠、视口锚定与配方覆写。
 */

import { describe, expect, it } from 'vitest';
import {
  TREE_NODE_HEIGHT,
  TREE_NODE_WIDTH,
  buildItemTree,
  candidateRecipesForItem,
  computeDefaultTreeViewport,
  layoutItemTree,
} from '@/domain/production/itemTree';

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

    // 根节点固定锚定在原点 (0, 0)，纵坐标精确等于首尾子节点的垂直中点
    const posById = new Map(layout.nodes.map((p) => [p.node.nodeId, p]));
    const rootPos = posById.get('root')!;
    expect(rootPos.x).toBe(0);
    expect(rootPos.y).toBe(0);
    for (const other of layout.nodes) {
      expect(other.x).toBeLessThanOrEqual(rootPos.x);
    }
    const firstChildY = posById.get(root.children[0]!.nodeId)!.y;
    const lastChildY = posById.get(
      root.children[root.children.length - 1]!.nodeId,
    )!.y;
    expect(rootPos.y).toBe((firstChildY + lastChildY) / 2);
  });

  it('切换配方或折叠分支时最终产物坐标始终钉死在 (0, 0) 不漂移', () => {
    const before = layoutItemTree(buildItemTree('battery_wuling_hc'));
    const afterOverride = layoutItemTree(
      buildItemTree('battery_wuling_hc', {
        xiranite: 'xiranite_from_xiragen',
      }),
    );
    const afterCollapse = layoutItemTree(
      buildItemTree('battery_wuling_hc', {}, new Set(['root.0'])),
    );

    for (const layout of [before, afterOverride, afterCollapse]) {
      const rootPos = layout.nodes.find((n) => n.node.isRoot)!;
      expect(rootPos.x).toBe(0);
      expect(rootPos.y).toBe(0);
    }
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

  it('默认视口恒为 100%，长树将重点产物对齐右边缘、短树居中', () => {
    const longLayout = layoutItemTree(buildItemTree('battery_wuling_hc'));
    const rootPos = longLayout.nodes.find((n) => n.node.isRoot)!;
    const narrowViewport = computeDefaultTreeViewport(longLayout, 800, 600, 36);
    expect(narrowViewport.zoom).toBe(1);
    expect(narrowViewport.x + rootPos.x + TREE_NODE_WIDTH).toBe(800 - 36);

    const shortLayout = layoutItemTree(buildItemTree('originium_ore'));
    const wideViewport = computeDefaultTreeViewport(shortLayout, 1000, 600, 36);
    expect(wideViewport.zoom).toBe(1);
    expect(wideViewport.x).toBe((1000 - TREE_NODE_WIDTH) / 2);
    expect(wideViewport.y).toBe((600 - TREE_NODE_HEIGHT) / 2);
  });

  it('默认配方严格对齐 aic-data 优先级，避免衡阵列/气态灼铜原地死循环', () => {
    expect(buildItemTree('equiranite').recipe?.id).toBe('form_equiranite_t1');
    expect(buildItemTree('equprium').recipe?.id).toBe('form_equprium_t1');
    expect(buildItemTree('cuprium_scorched_gas').recipe?.id).toBe(
      'react_gas_scorched_cuprium',
    );
    expect(buildItemTree('xiranite').recipe?.id).toBe('xiranite_from_carbon');
    expect(buildItemTree('carbon').recipe?.id).toBe('refine_carbon_from_jincao');
    expect(buildItemTree('carbon_powder').recipe?.id).toBe('shred_carbon_powder');
    expect(buildItemTree('carbon_powder_dense').recipe?.id).toBe(
      'grind_dense_carbon_powder',
    );
    expect(buildItemTree('xiranite_heavy').recipe?.id).toBe(
      'balance_heavy_xiranite',
    );
    expect(buildItemTree('cuprium_red').recipe?.id).toBe('balance_red_cuprium');
    expect(buildItemTree('cuprium_red_gas').recipe?.id).toBe(
      'gas_red_cuprium_from_solid',
    );
    expect(buildItemTree('luminarite').recipe?.id).toBe('form_luminarite_t4');
  });

  it('纯树默认跳过自副产回收倒挂，且纯副产物污水保持叶节点不反推炼赤铜', () => {
    const effluent = buildItemTree('xircon_effluent');
    expect(effluent.recipe?.id).toBe('mix_xircon_effluent');
    const sewage = effluent.children.find((c) => c.itemId === 'sewage');
    expect(sewage).toBeDefined();
    expect(sewage?.isByproductSource).toBe(true);
    expect(sewage?.children).toHaveLength(0);

    const clearGas = buildItemTree('cuprium_bright_gas_clear');
    expect(clearGas.recipe?.id).toBe('react_bright_cuprium_gas');
  });
});
