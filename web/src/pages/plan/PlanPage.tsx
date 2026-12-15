/**
 * 配方分析全屏页（`/plan`）：左侧配置地区、目标产物与资源配额，右侧展示四张分析表。
 */

import { useState } from 'react';
import type { TreeNode } from '@/domain/planTypes';
import { usePageBack } from '@/shell/usePageBack';
import { usePlanStore } from '@/store/planStore';
import { PageHeader } from '@/ui/PageHeader';
import { Tabs, TabsList, TabsTrigger } from '@/ui/Tabs';
import { PlanHeaderActions } from './PlanHeaderActions';
import { PlanSidebar } from './PlanSidebar';
import { PlanAnalysisView } from './analysis/PlanAnalysisView';
import { buildSemanticTreeKeys } from './analysis/DependencyTreeTable';
import {
  type AnalysisTab,
  DEFAULT_VISIBLE_COLUMNS,
  type OptionalColumnKey,
  TAB_OPTIONAL_COLUMNS,
} from './analysis/columns';
import { usePlanSolve } from './usePlanSolve';

export function PlanPage() {
  const { backLabel, onBack } = usePageBack();
  const region = usePlanStore((state) => state.region);
  const targets = usePlanStore((state) => state.targets);
  const recipeOverrides = usePlanStore((state) => state.recipeOverrides);
  const externalInputs = usePlanStore((state) => state.externalInputs);
  const selectRecipe = usePlanStore((state) => state.selectRecipe);
  const toggleExternal = usePlanStore((state) => state.toggleExternal);

  const [tab, setTab] = useState<AnalysisTab>('summary');
  const [collapsed, setCollapsed] = useState<Set<string>>(() => new Set());
  const [visibleColumns, setVisibleColumns] = useState<
    Record<OptionalColumnKey, boolean>
  >(() => ({ ...DEFAULT_VISIBLE_COLUMNS }));

  const {
    plan,
    solvedOverrides,
    solvedExternalInputs,
    isStale,
    loading,
    error,
  } = usePlanSolve({
    region,
    targets,
    recipeOverrides,
    externalInputs,
  });

  const toggleColumn = (key: OptionalColumnKey) => {
    setVisibleColumns((prev) => ({ ...prev, [key]: !prev[key] }));
  };

  const resetTabColumns = () => {
    setVisibleColumns((prev) => {
      const next = { ...prev };
      for (const column of TAB_OPTIONAL_COLUMNS[tab]) {
        next[column.key] = DEFAULT_VISIBLE_COLUMNS[column.key];
      }
      return next;
    });
  };

  const collapseAll = () => {
    if (!plan) return;
    const keys = new Set<string>();
    const walk = (node: TreeNode, pathKey: string) => {
      if (node.children.length > 0) {
        keys.add(pathKey);
        const childKeys = buildSemanticTreeKeys(node.children, pathKey);
        node.children.forEach((child, index) => walk(child, childKeys[index]));
      }
    };
    const rootKeys = buildSemanticTreeKeys(plan.tree_roots);
    plan.tree_roots.forEach((root, index) => walk(root, rootKeys[index]));
    setCollapsed(keys);
  };

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-card">
      <PageHeader
        backLabel={backLabel}
        onBack={onBack}
        title="配方分析"
        actions={
          <PlanHeaderActions
            tab={tab}
            plan={plan}
            visibleColumns={visibleColumns}
            onToggleColumn={toggleColumn}
            onResetTabColumns={resetTabColumns}
            onExpandAll={() => setCollapsed(new Set())}
            onCollapseAll={collapseAll}
          />
        }
      >
        <Tabs
          className="shrink-0"
          value={tab}
          onValueChange={(value) => setTab(value as AnalysisTab)}
        >
          <TabsList>
            <TabsTrigger value="summary">配方汇总</TabsTrigger>
            <TabsTrigger value="tree">依赖树</TabsTrigger>
            <TabsTrigger value="bom">设备清单</TabsTrigger>
            <TabsTrigger value="resources">资源与副产</TabsTrigger>
          </TabsList>
        </Tabs>
      </PageHeader>

      {/* 主体两栏：左配置与配额栏 + 右全高数据表 */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        <PlanSidebar
          plan={plan}
          onRegionChanged={() => setCollapsed(new Set())}
        />

        {/* 右侧全高主表格区 */}
        <div className="min-w-0 flex-1 overflow-hidden bg-card">
          {loading && !plan ? (
            <div className="flex h-full items-center justify-center bg-card font-mono text-xs text-muted-foreground">
              SOLVING...
            </div>
          ) : error ? (
            <div className="flex h-full flex-col items-center justify-center gap-2 bg-card px-6 text-center">
              <p className="text-xs font-medium text-destructive">{error}</p>
            </div>
          ) : plan ? (
            <div
              className={
                isStale
                  ? 'h-full opacity-60 transition-opacity'
                  : 'h-full transition-opacity'
              }
            >
              <PlanAnalysisView
                tab={tab}
                plan={plan}
                collapsed={collapsed}
                visibleColumns={visibleColumns}
                recipeOverrides={solvedOverrides}
                externalInputs={solvedExternalInputs}
                onToggleCollapse={(key) =>
                  setCollapsed((prev) => {
                    const next = new Set(prev);
                    if (next.has(key)) next.delete(key);
                    else next.add(key);
                    return next;
                  })
                }
                onSelectRecipe={selectRecipe}
                onToggleExternal={toggleExternal}
              />
            </div>
          ) : null}
        </div>
      </div>
    </div>
  );
}
