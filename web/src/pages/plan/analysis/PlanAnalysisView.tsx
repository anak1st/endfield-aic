/**
 * 配方分析四张表的切换容器：整理外部供给与树分组数据，并按页签分发到对应表格。
 */

import { useMemo, useState } from 'react';
import type { PlanResult, TreeNode } from '@/domain/model/plan';
import type { AnalysisTab, OptionalColumnKey } from './columns';
import { itemMatterOf, workloadExact } from './format';
import { BomAndFormationTable } from './BomAndFormationTable';
import { DependencyTreeTable } from './DependencyTreeTable';
import {
  type ExternalSupplyRow,
  RecipeSummaryTable,
} from './RecipeSummaryTable';
import { ResourcesAndByproductsTable } from './ResourcesAndByproductsTable';

interface PlanAnalysisViewProps {
  tab: AnalysisTab;
  plan: PlanResult;
  collapsed: Set<string>;
  visibleColumns: Record<OptionalColumnKey, boolean>;
  recipeOverrides: Record<string, string>;
  externalInputs: string[];
  onToggleCollapse: (key: string) => void;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}

export function PlanAnalysisView({
  tab,
  plan,
  collapsed,
  visibleColumns,
  recipeOverrides,
  externalInputs,
  onToggleCollapse,
  onSelectRecipe,
  onToggleExternal,
}: PlanAnalysisViewProps) {
  const [flashSharedItem, setFlashSharedItem] = useState<string | null>(null);

  const externalSet = useMemo(() => new Set(externalInputs), [externalInputs]);
  const targetItemSet = useMemo(
    () => new Set(plan.targets.map((t) => t.item)),
    [plan.targets],
  );

  const sortedRecipes = useMemo(() => {
    const layerByRecipe = new Map<string, number>();
    for (const gn of plan.graph.nodes) {
      if (gn.recipe) layerByRecipe.set(gn.recipe, gn.topo_layer);
    }
    return [...plan.recipes].sort((a, b) => {
      const la = layerByRecipe.get(a.recipe) ?? -1;
      const lb = layerByRecipe.get(b.recipe) ?? -1;
      if (la !== lb) return lb - la;
      return workloadExact(b.workload) - workloadExact(a.workload);
    });
  }, [plan.recipes, plan.graph.nodes]);

  /** 从依赖图聚合各「已有库存」物品的实际供给速率，保证其在配方汇总表中原地可见且可取消。 */
  const externalRows = useMemo<ExternalSupplyRow[]>(() => {
    if (externalInputs.length === 0) return [];
    const rateByItem = new Map<string, number>();
    const extNodeIds = new Map<number, string>();
    for (const n of plan.graph.nodes) {
      if (n.kind === 'external_supply' && n.key.startsWith('ext_')) {
        extNodeIds.set(n.id, n.key.slice(4));
      }
    }
    for (const e of plan.graph.edges) {
      const itemId = extNodeIds.get(e.from);
      if (itemId) {
        rateByItem.set(itemId, (rateByItem.get(itemId) ?? 0) + e.rate_per_min);
      }
    }
    return externalInputs.map((itemId) => ({
      itemId,
      ratePerMin: rateByItem.get(itemId) ?? 0,
      matter: itemMatterOf(itemId),
    }));
  }, [externalInputs, plan.graph.nodes, plan.graph.edges]);

  const treeSections = useMemo(() => {
    const targets: { root: TreeNode; rootIdx: number }[] = [];
    const shared: { root: TreeNode; rootIdx: number }[] = [];
    const env: { root: TreeNode; rootIdx: number }[] = [];

    plan.tree_roots.forEach((root, rootIdx) => {
      if (
        root.kind === 'environment_emitter' ||
        root.kind === 'formation_emitter' ||
        root.item === null
      ) {
        env.push({ root, rootIdx });
      } else if (targetItemSet.has(root.item)) {
        targets.push({ root, rootIdx });
      } else {
        shared.push({ root, rootIdx });
      }
    });
    return { targets, shared, env };
  }, [plan.tree_roots, targetItemSet]);

  const jumpToSharedTree = (itemId: string) => {
    const el = document.getElementById(`analysis-shared-${itemId}`);
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'center' });
      setFlashSharedItem(itemId);
      setTimeout(() => {
        setFlashSharedItem((cur) => (cur === itemId ? null : cur));
      }, 1400);
    }
  };

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-card">
      {tab === 'summary' && (
        <RecipeSummaryTable
          recipes={sortedRecipes}
          externalRows={externalRows}
          targetItems={targetItemSet}
          recipeOverrides={recipeOverrides}
          showLogistics={visibleColumns.summary_logistics}
          showUtilization={visibleColumns.summary_utilization}
          showPower={visibleColumns.summary_power}
          onSelectRecipe={onSelectRecipe}
          onToggleExternal={onToggleExternal}
        />
      )}

      {tab === 'tree' && (
        <DependencyTreeTable
          sections={treeSections}
          collapsed={collapsed}
          flashSharedItem={flashSharedItem}
          targetItems={targetItemSet}
          externalSet={externalSet}
          recipeOverrides={recipeOverrides}
          showLogistics={visibleColumns.tree_logistics}
          onToggleCollapse={onToggleCollapse}
          onJumpShared={jumpToSharedTree}
          onSelectRecipe={onSelectRecipe}
          onToggleExternal={onToggleExternal}
        />
      )}

      {tab === 'bom' && (
        <BomAndFormationTable
          plan={plan}
          showExact={visibleColumns.bom_exact}
          showLimit={visibleColumns.bom_limit}
        />
      )}

      {tab === 'resources' && <ResourcesAndByproductsTable plan={plan} />}
    </div>
  );
}
