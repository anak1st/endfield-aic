/**
 * 配方分析工作台主数据表视图（四张子表：配方汇总、依赖树、设备清单、资源与副产）。
 *
 * 表格布局规范：
 * - 表头、分组/分栏行、普通数据行严格统一 `h-9`（36px）；
 * - 全部采用 `table-fixed` + 显式列宽 + `whitespace-nowrap` 截断，并按当前可见列动态计算 `minWidth`，
 *   杜绝窄屏挤压折行导致行高不一致；
 * - 「已有库存（不展开上游）」作为供给方式合入工艺选择器，在配方汇总表中原地保留，随时可切换或撤销。
 */

import {
  Check,
  ChevronDown,
  ChevronRight,
  GitFork,
  Package,
  Undo2,
} from 'lucide-react';
import { Popover } from 'radix-ui';
import { useMemo, useState } from 'react';
import { itemIconUrl } from '@/domain/catalog';
import { BUILDING_MAP, ITEM_MAP } from '@/domain/catalogData';
import { candidateRecipesForItem } from '@/domain/itemTree';
import type {
  PlanItemMatter,
  PlanResult,
  RecipeSummary,
  TreeFoldTag,
  TreeNode,
  TreeNodeKind,
} from '@/domain/planTypes';
import { environmentKindLabel, recipeKindLabel } from '@/domain/recipes';
import { openEntity, openItemChain } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';

export type AnalysisTab = 'summary' | 'tree' | 'bom' | 'resources';

/** 可由用户主动开关的可选列键。 */
export type OptionalColumnKey =
  | 'summary_logistics'
  | 'summary_utilization'
  | 'summary_power'
  | 'tree_logistics'
  | 'bom_exact'
  | 'bom_limit';

export interface OptionalColumnDef {
  key: OptionalColumnKey;
  label: string;
}

/** 各子表支持主动显隐的可选列清单。 */
export const TAB_OPTIONAL_COLUMNS: Record<AnalysisTab, OptionalColumnDef[]> = {
  summary: [
    { key: 'summary_logistics', label: '带 / 管' },
    { key: 'summary_utilization', label: '满载率' },
    { key: 'summary_power', label: '耗电 (W)' },
  ],
  tree: [{ key: 'tree_logistics', label: '带 / 管' }],
  bom: [
    { key: 'bom_exact', label: '理论台数' },
    { key: 'bom_limit', label: '地区上限' },
  ],
  resources: [],
};

/** 默认开启的可选列（配方汇总表默认隐藏满载率与耗电，保持主表紧凑聚焦）。 */
export const DEFAULT_VISIBLE_COLUMNS: Record<OptionalColumnKey, boolean> = {
  summary_logistics: true,
  summary_utilization: false,
  summary_power: false,
  tree_logistics: true,
  bom_exact: true,
  bom_limit: true,
};

export function fmtNum(v: number): string {
  if (Math.abs(v - Math.round(v)) < 0.01) return String(Math.round(v));
  return v.toFixed(v < 10 ? 2 : 1);
}

function fmtLogistics(
  ratePerMin: number | null,
  matter: PlanItemMatter | null,
): string | null {
  if (ratePerMin === null || ratePerMin <= 0 || !matter) return null;
  const isFluid = matter !== 'solid';
  const lines = ratePerMin / (isFluid ? 120 : 30);
  return `${fmtNum(lines)} ${isFluid ? '管' : '带'}`;
}

function itemMatterOf(itemId: string): PlanItemMatter {
  const form = ITEM_MAP.get(itemId)?.form;
  if (form === 'liquid') return 'liquid';
  if (form === 'gas') return 'gas';
  return 'solid';
}

function matterLabel(matter: PlanItemMatter): string {
  if (matter === 'liquid') return '液';
  if (matter === 'gas') return '气';
  return '固';
}

/**
 * 表内统一供给方式与工艺选择器（固定 h-6、rounded-[2px]）：
 * - 上方列出全部候选合成配方，选中任意配方自动退出「已有库存」状态；
 * - 底部提供「已有库存（不展开上游）」开关，随时可切换或取消。
 */
function InlineRecipeSwitcher({
  itemId,
  currentRecipeId,
  currentRecipeName,
  isExternal,
  canToggleExternal,
  onSelectRecipe,
  onToggleExternal,
}: {
  itemId: string;
  currentRecipeId: string | null;
  currentRecipeName: string | null;
  isExternal: boolean;
  canToggleExternal: boolean;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const candidates = useMemo(() => candidateRecipesForItem(itemId), [itemId]);
  const interactive = candidates.length > 1 || canToggleExternal || isExternal;

  if (!interactive) {
    return currentRecipeId && currentRecipeName ? (
      <button
        type="button"
        title={currentRecipeName}
        onClick={() => openEntity({ kind: 'recipe', id: currentRecipeId })}
        className="block max-w-full truncate text-left text-xs text-muted-foreground hover:text-foreground hover:underline cursor-pointer"
      >
        {currentRecipeName}
      </button>
    ) : (
      <span className="block truncate text-xs text-muted-foreground">
        {currentRecipeName ?? '—'}
      </span>
    );
  }

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button
          type="button"
          title={isExternal ? '已有库存（点击切换供给方式）' : (currentRecipeName ?? '选择工艺')}
          className={`inline-flex h-6 max-w-full items-center gap-1 rounded-[2px] border px-2 text-2xs transition-colors cursor-pointer ${
            isExternal
              ? 'border-amber-700/35 bg-amber-50 font-medium text-amber-900 hover:bg-amber-100/80'
              : 'border-border bg-card text-foreground hover:border-foreground/45 hover:bg-accent'
          }`}
        >
          {isExternal && <Package className="h-3 w-3 shrink-0 text-amber-700" />}
          <span className="min-w-0 truncate">
            {isExternal ? '已有库存' : (currentRecipeName ?? '选择工艺')}
          </span>
          <ChevronDown className="h-3 w-3 shrink-0 opacity-65" />
        </button>
      </Popover.Trigger>

      <Popover.Portal>
        <Popover.Content
          side="bottom"
          align="start"
          sideOffset={4}
          className={`${Z_LAYER.POPOVER} aic-popover-in w-80 rounded-[2px] border border-foreground/25 bg-card p-1.5 shadow-lg outline-none`}
        >
          <div className="mb-1 border-b border-border px-1.5 pb-1 text-3xs font-medium text-foreground">
            {ITEM_MAP.get(itemId)?.name ?? itemId} · 供给方式
          </div>

          {candidates.length > 0 && (
            <div className="max-h-56 space-y-1 overflow-y-auto">
              {candidates.map((alt) => {
                const active = !isExternal && alt.id === currentRecipeId;
                const bldId = alt.buildings[0];
                const bld = bldId ? BUILDING_MAP.get(bldId) : undefined;
                return (
                  <button
                    key={alt.id}
                    type="button"
                    onClick={() => {
                      onSelectRecipe(itemId, alt.id);
                      setOpen(false);
                    }}
                    className={`flex w-full items-center gap-2 rounded-[2px] border px-2 py-1.5 text-left transition-colors cursor-pointer ${
                      active
                        ? 'border-foreground/45 bg-accent'
                        : 'border-transparent hover:border-border hover:bg-secondary/45'
                    }`}
                  >
                    {bld && (
                      <BuildingIcon
                        buildingId={bld.id}
                        alt={bld.name}
                        className="h-4 w-4 shrink-0 object-contain"
                      />
                    )}
                    <div className="min-w-0 flex-1">
                      <div className="truncate text-2xs font-medium text-foreground">
                        {alt.name}
                      </div>
                      <div className="mt-1 flex flex-wrap items-center gap-1">
                        <Badge variant="secondary">
                          {recipeKindLabel(alt.kind)}
                        </Badge>
                        {alt.environment && (
                          <Badge variant="environment">
                            {environmentKindLabel(alt.environment.kind)}
                          </Badge>
                        )}
                        {alt.activation_inputs.length > 0 && (
                          <Badge variant="warning">需激活</Badge>
                        )}
                      </div>
                    </div>
                    {active && (
                      <Check className="h-3.5 w-3.5 shrink-0 text-foreground" />
                    )}
                  </button>
                );
              })}
            </div>
          )}

          {(canToggleExternal || isExternal) && (
            <div className="mt-1 border-t border-border pt-1">
              <button
                type="button"
                onClick={() => {
                  onToggleExternal(itemId);
                  setOpen(false);
                }}
                className={`flex w-full items-center gap-2 rounded-[2px] border px-2 py-1.5 text-left transition-colors cursor-pointer ${
                  isExternal
                    ? 'border-amber-700/35 bg-amber-50 text-amber-900'
                    : 'border-transparent text-foreground hover:border-border hover:bg-secondary/45'
                }`}
              >
                <Package className="h-4 w-4 shrink-0 text-amber-700" />
                <div className="min-w-0 flex-1">
                  <div className="text-2xs font-medium">
                    {isExternal ? '取消已有库存（恢复合成）' : '已有库存'}
                  </div>
                  <div className="text-3xs text-muted-foreground">
                    {isExternal
                      ? '重新按默认工艺展开上游产线'
                      : '视为现成供应，不再展开上游制造'}
                  </div>
                </div>
                {isExternal && (
                  <Check className="h-3.5 w-3.5 shrink-0 text-amber-800" />
                )}
              </button>
            </div>
          )}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}

/** 固定宽度满载率微条。 */
function UtilizationBar({
  exact,
  actual,
  capped,
}: {
  exact: number;
  actual: number;
  capped?: boolean;
}) {
  const pct = actual > 0 ? Math.min(100, (exact / actual) * 100) : 0;
  return (
    <div className="flex items-center gap-1.5">
      <div className="h-1.5 w-11 shrink-0 overflow-hidden rounded-[2px] bg-secondary">
        <div
          className={`h-full transition-all ${
            capped
              ? 'bg-destructive'
              : pct >= 95
                ? 'bg-emerald-600'
                : 'bg-foreground/70'
          }`}
          style={{ width: `${pct}%` }}
        />
      </div>
      <span className="font-mono w-8 shrink-0 text-right text-3xs text-muted-foreground">
        {Math.round(pct)}%
      </span>
    </div>
  );
}

interface ExternalSupplyRow {
  itemId: string;
  ratePerMin: number;
  matter: PlanItemMatter;
}

interface RecipeAnalysisViewProps {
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

export function RecipeAnalysisView({
  tab,
  plan,
  collapsed,
  visibleColumns,
  recipeOverrides,
  externalInputs,
  onToggleCollapse,
  onSelectRecipe,
  onToggleExternal,
}: RecipeAnalysisViewProps) {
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
      return b.machines - a.machines;
    });
  }, [plan.recipes, plan.graph.nodes]);

  /** 从依赖图聚合各「已有库存」物品的实际供给速率，保证其在配方汇总表中原地可见且可取消。 */
  const externalRows = useMemo<ExternalSupplyRow[]>(() => {
    if (externalInputs.length === 0) return [];
    const rateByItem = new Map<string, number>();
    const extNodeIds = new Map<number, string>();
    for (const n of plan.graph.nodes) {
      if (n.kind === 'external_or_unmet' && n.key.startsWith('ext_')) {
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
      if (root.kind === 'environment_emitter' || root.item === null) {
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
    <div className="h-full min-h-0 flex-1 overflow-auto bg-card">
      {tab === 'summary' && (
        <SummaryRecipeTable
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
        <GroupedTreeTable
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

/* ==================== Sub-Table 1: 配方汇总表 ==================== */

function SummaryRecipeTable({
  recipes,
  externalRows,
  targetItems,
  recipeOverrides,
  showLogistics,
  showUtilization,
  showPower,
  onSelectRecipe,
  onToggleExternal,
}: {
  recipes: RecipeSummary[];
  externalRows: ExternalSupplyRow[];
  targetItems: Set<string>;
  recipeOverrides: Record<string, string>;
  showLogistics: boolean;
  showUtilization: boolean;
  showPower: boolean;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  // 按可见列动态计算最小总宽度，保证任何单元格永不被挤压折行
  const minWidth =
    200 +
    84 +
    (showLogistics ? 76 : 0) +
    176 +
    196 +
    (showUtilization ? 96 : 0) +
    (showPower ? 80 : 0) +
    64;

  return (
    <table
      style={{ minWidth }}
      className="w-full table-fixed border-collapse bg-card text-left text-xs"
    >
      <colgroup>
        <col />
        <col className="w-[84px]" />
        {showLogistics && <col className="w-[76px]" />}
        <col className="w-[176px]" />
        <col className="w-[196px]" />
        {showUtilization && <col className="w-[96px]" />}
        {showPower && <col className="w-[80px]" />}
        <col className="w-[64px]" />
      </colgroup>
      <thead className="sticky top-0 z-10 border-b border-border bg-[#f8f9fb] text-3xs font-medium text-muted-foreground">
        <tr className="h-9">
          <th className="h-9 whitespace-nowrap py-0 pl-4 pr-3">产出</th>
          <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
            产速 (/m)
          </th>
          {showLogistics && (
            <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
              带 / 管
            </th>
          )}
          <th className="h-9 whitespace-nowrap px-3 py-0">工艺 / 供给</th>
          <th className="h-9 whitespace-nowrap px-3 py-0">设备与台数</th>
          {showUtilization && (
            <th className="h-9 whitespace-nowrap px-3 py-0">满载率</th>
          )}
          {showPower && (
            <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
              耗电 (W)
            </th>
          )}
          <th
            className="h-9 whitespace-nowrap px-3 py-0 text-right"
            aria-label="操作"
          />
        </tr>
      </thead>
      <tbody className="divide-y divide-border/60">
        {recipes.map((rs) => {
          const primary = rs.outputs[0];
          const primaryItemId = primary?.[0] ?? null;
          const primaryRate = primary?.[1] ?? null;
          const matter = primaryItemId ? itemMatterOf(primaryItemId) : null;
          const logistics = fmtLogistics(primaryRate, matter);
          const bld = BUILDING_MAP.get(rs.building);
          const unitPower =
            bld && typeof bld.power === 'object' && 'consumer' in bld.power
              ? bld.power.consumer.demand_w
              : 0;
          const totalPower = unitPower * rs.actual_machines;
          const isTarget = primaryItemId
            ? targetItems.has(primaryItemId)
            : false;
          const isEnv =
            typeof rs.kind === 'object' && 'environment_maintenance' in rs.kind;
          const canToggleExternal =
            Boolean(primaryItemId) &&
            !isTarget &&
            !isEnv &&
            rs.kind !== 'extraction';
          const primaryName = primaryItemId
            ? (ITEM_MAP.get(primaryItemId)?.name ?? primaryItemId)
            : rs.recipe_name;

          return (
            <tr
              key={rs.recipe}
              className="h-9 bg-card transition-colors hover:bg-[#f8f9fb]"
            >
              <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                {primaryItemId ? (
                  <div className="flex min-w-0 items-center gap-2">
                    <img
                      src={itemIconUrl(primaryItemId)}
                      alt=""
                      className="h-4.5 w-4.5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={primaryName}
                      onClick={() =>
                        openEntity({ kind: 'item', id: primaryItemId })
                      }
                      className="min-w-0 truncate font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {primaryName}
                    </button>
                    {isTarget && <Badge variant="default">目标</Badge>}
                    {rs.kind === 'extraction' && (
                      <Badge variant="success">采集</Badge>
                    )}
                    {rs.outputs.length > 1 && (
                      <Badge variant="secondary">
                        +{rs.outputs.length - 1} 副产
                      </Badge>
                    )}
                  </div>
                ) : (
                  <div className="flex min-w-0 items-center gap-2">
                    <BuildingIcon
                      buildingId={rs.building}
                      alt={rs.building_name}
                      className="h-4.5 w-4.5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={rs.recipe_name}
                      onClick={() =>
                        openEntity({ kind: 'recipe', id: rs.recipe })
                      }
                      className="min-w-0 truncate text-left font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {rs.recipe_name}
                    </button>
                    <Badge variant="environment">环境</Badge>
                  </div>
                )}
              </td>

              <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-medium text-foreground">
                {primaryRate !== null ? fmtNum(primaryRate) : '—'}
              </td>

              {showLogistics && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {logistics ?? '—'}
                </td>
              )}

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                {primaryItemId && !isEnv ? (
                  <InlineRecipeSwitcher
                    itemId={primaryItemId}
                    currentRecipeId={rs.recipe}
                    currentRecipeName={rs.recipe_name}
                    isExternal={false}
                    canToggleExternal={canToggleExternal}
                    onSelectRecipe={onSelectRecipe}
                    onToggleExternal={onToggleExternal}
                  />
                ) : (
                  <button
                    type="button"
                    title={rs.recipe_name}
                    onClick={() =>
                      openEntity({ kind: 'recipe', id: rs.recipe })
                    }
                    className="block max-w-full truncate text-left text-muted-foreground hover:text-foreground hover:underline cursor-pointer"
                  >
                    {rs.recipe_name}
                  </button>
                )}
              </td>

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                <div className="flex min-w-0 items-center gap-1.5">
                  <BuildingIcon
                    buildingId={rs.building}
                    alt={rs.building_name}
                    className="h-4 w-4 shrink-0 object-contain"
                  />
                  <button
                    type="button"
                    title={rs.building_name}
                    onClick={() =>
                      openEntity({ kind: 'building', id: rs.building })
                    }
                    className="min-w-0 flex-1 truncate text-left text-foreground hover:underline cursor-pointer"
                  >
                    {rs.building_name}
                  </button>
                  <span className="font-mono flex shrink-0 items-baseline gap-1 text-foreground">
                    <span>{fmtNum(rs.machines)}</span>
                    <span className="text-3xs text-muted-foreground">
                      /{rs.actual_machines}台
                    </span>
                  </span>
                </div>
              </td>

              {showUtilization && (
                <td className="h-9 whitespace-nowrap px-3 py-0">
                  <UtilizationBar
                    exact={rs.machines}
                    actual={rs.actual_machines}
                  />
                </td>
              )}

              {showPower && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {totalPower > 0 ? totalPower.toLocaleString() : '0'}
                </td>
              )}

              <td className="h-9 whitespace-nowrap px-3 py-0 text-right">
                {primaryItemId && (
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    title="查看合成树"
                    aria-label="查看合成树"
                    onClick={() =>
                      openItemChain(primaryItemId, recipeOverrides)
                    }
                  >
                    <GitFork className="h-3.5 w-3.5" />
                  </Button>
                )}
              </td>
            </tr>
          );
        })}

        {/* 已有库存供给行：原地保留并展示所需速率，支持在工艺列改选配方或右侧一键撤销 */}
        {externalRows.map((row) => {
          const logistics = fmtLogistics(row.ratePerMin, row.matter);
          const itemName = ITEM_MAP.get(row.itemId)?.name ?? row.itemId;
          return (
            <tr
              key={`ext-${row.itemId}`}
              className="h-9 bg-amber-50/35 transition-colors hover:bg-amber-50/65"
            >
              <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                <div className="flex min-w-0 items-center gap-2">
                  <img
                    src={itemIconUrl(row.itemId)}
                    alt=""
                    className="h-4.5 w-4.5 shrink-0 object-contain"
                  />
                  <button
                    type="button"
                    title={itemName}
                    onClick={() =>
                      openEntity({ kind: 'item', id: row.itemId })
                    }
                    className="min-w-0 truncate font-medium text-foreground hover:underline cursor-pointer"
                  >
                    {itemName}
                  </button>
                  <Badge variant="warning">已有库存</Badge>
                </div>
              </td>

              <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-medium text-foreground">
                {row.ratePerMin > 0 ? fmtNum(row.ratePerMin) : '0'}
              </td>

              {showLogistics && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {logistics ?? '—'}
                </td>
              )}

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                <InlineRecipeSwitcher
                  itemId={row.itemId}
                  currentRecipeId={null}
                  currentRecipeName={null}
                  isExternal={true}
                  canToggleExternal={true}
                  onSelectRecipe={onSelectRecipe}
                  onToggleExternal={onToggleExternal}
                />
              </td>

              <td className="h-9 whitespace-nowrap px-3 py-0 text-muted-foreground">
                —
              </td>

              {showUtilization && (
                <td className="h-9 whitespace-nowrap px-3 py-0 text-muted-foreground">
                  —
                </td>
              )}

              {showPower && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  0
                </td>
              )}

              <td className="h-9 whitespace-nowrap px-3 py-0 text-right">
                <div className="inline-flex items-center justify-end gap-0.5">
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    title="查看合成树"
                    aria-label="查看合成树"
                    onClick={() => openItemChain(row.itemId, recipeOverrides)}
                  >
                    <GitFork className="h-3.5 w-3.5" />
                  </Button>
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    title="取消已有库存，恢复展开上游"
                    aria-label="取消已有库存"
                    onClick={() => onToggleExternal(row.itemId)}
                  >
                    <Undo2 className="h-3.5 w-3.5" />
                  </Button>
                </div>
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}

/* ==================== Sub-Table 2: 分组依赖树（无缝贯通树线） ==================== */

function treeKindBadge(
  kind: TreeNodeKind,
  isExternal: boolean,
): {
  text: string;
  variant: 'warning' | 'environment' | 'success' | 'destructive';
} | null {
  if (isExternal) {
    return { text: '已有库存', variant: 'warning' };
  }
  switch (kind) {
    case 'activation_input':
      return { text: '激活', variant: 'warning' };
    case 'environment_emitter':
      return { text: '环境', variant: 'environment' };
    case 'byproduct_credit':
      return { text: '副产抵扣', variant: 'success' };
    case 'external_or_unmet':
      return { text: '缺口', variant: 'destructive' };
    default:
      return null;
  }
}

function treeFoldBadge(
  tag: TreeFoldTag,
): { text: string; variant: 'secondary' | 'warning' | 'destructive' } | null {
  switch (tag) {
    case 'shared_ref':
      return { text: '共享', variant: 'secondary' };
    case 'cycle_ref':
      return { text: '闭环', variant: 'warning' };
    case 'capped':
      return { text: '触顶', variant: 'destructive' };
    case 'unmet':
      return { text: '不足', variant: 'destructive' };
    default:
      return null;
  }
}

interface FlatTreeRow {
  pathKey: string;
  depth: number;
  ancestorHasNext: boolean[];
  isLast: boolean;
  node: TreeNode;
  hasChildren: boolean;
  anchorId?: string;
  isFlashed?: boolean;
}

function GroupedTreeTable({
  sections,
  collapsed,
  flashSharedItem,
  targetItems,
  externalSet,
  recipeOverrides,
  showLogistics,
  onToggleCollapse,
  onJumpShared,
  onSelectRecipe,
  onToggleExternal,
}: {
  sections: {
    targets: { root: TreeNode; rootIdx: number }[];
    shared: { root: TreeNode; rootIdx: number }[];
    env: { root: TreeNode; rootIdx: number }[];
  };
  collapsed: Set<string>;
  flashSharedItem: string | null;
  targetItems: Set<string>;
  externalSet: Set<string>;
  recipeOverrides: Record<string, string>;
  showLogistics: boolean;
  onToggleCollapse: (key: string) => void;
  onJumpShared: (itemId: string) => void;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  const groups = [
    { key: 'targets', title: '目标产线', items: sections.targets },
    { key: 'shared', title: '共享中间产物', items: sections.shared },
    { key: 'env', title: '环境维持', items: sections.env },
  ].filter((g) => g.items.length > 0);

  const visibleColCount = 5 + (showLogistics ? 1 : 0);
  const minWidth = 280 + 84 + (showLogistics ? 76 : 0) + 172 + 196 + 64;

  return (
    <table
      style={{ minWidth }}
      className="w-full table-fixed border-collapse bg-card text-left text-xs"
    >
      <colgroup>
        <col />
        <col className="w-[84px]" />
        {showLogistics && <col className="w-[76px]" />}
        <col className="w-[172px]" />
        <col className="w-[196px]" />
        <col className="w-[64px]" />
      </colgroup>
      <thead className="sticky top-0 z-10 border-b border-border bg-[#f8f9fb] text-3xs font-medium text-muted-foreground">
        <tr className="h-9">
          <th className="h-9 whitespace-nowrap py-0 pl-4 pr-3">产物层级</th>
          <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
            速率 (/m)
          </th>
          {showLogistics && (
            <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
              带 / 管
            </th>
          )}
          <th className="h-9 whitespace-nowrap px-3 py-0">工艺 / 供给</th>
          <th className="h-9 whitespace-nowrap px-3 py-0">设备与台数</th>
          <th
            className="h-9 whitespace-nowrap px-3 py-0 text-right"
            aria-label="操作"
          />
        </tr>
      </thead>
      <tbody>
        {groups.map((group) => {
          const rows: FlatTreeRow[] = [];

          for (const { root, rootIdx } of group.items) {
            const walk = (
              n: TreeNode,
              pathKey: string,
              depth: number,
              ancestorHasNext: boolean[],
              isLast: boolean,
            ) => {
              const hasChildren = n.children.length > 0;
              rows.push({
                pathKey,
                depth,
                ancestorHasNext,
                isLast,
                node: n,
                hasChildren,
                anchorId:
                  group.key === 'shared' && depth === 0 && n.item
                    ? `analysis-shared-${n.item}`
                    : undefined,
                isFlashed:
                  group.key === 'shared' &&
                  depth === 0 &&
                  n.item !== null &&
                  n.item === flashSharedItem,
              });
              if (hasChildren && !collapsed.has(pathKey)) {
                const nextAncestors =
                  depth === 0 ? [] : [...ancestorHasNext, !isLast];
                n.children.forEach((child, idx) =>
                  walk(
                    child,
                    `${pathKey}.${idx}`,
                    depth + 1,
                    nextAncestors,
                    idx === n.children.length - 1,
                  ),
                );
              }
            };
            walk(root, String(rootIdx), 0, [], true);
          }

          return (
            <SectionRows
              key={group.key}
              title={group.title}
              count={group.items.length}
              colSpan={visibleColCount}
              showLogistics={showLogistics}
              rows={rows}
              collapsed={collapsed}
              targetItems={targetItems}
              externalSet={externalSet}
              recipeOverrides={recipeOverrides}
              onToggleCollapse={onToggleCollapse}
              onJumpShared={onJumpShared}
              onSelectRecipe={onSelectRecipe}
              onToggleExternal={onToggleExternal}
            />
          );
        })}
      </tbody>
    </table>
  );
}

function SectionRows({
  title,
  count,
  colSpan,
  showLogistics,
  rows,
  collapsed,
  targetItems,
  externalSet,
  recipeOverrides,
  onToggleCollapse,
  onJumpShared,
  onSelectRecipe,
  onToggleExternal,
}: {
  title: string;
  count: number;
  colSpan: number;
  showLogistics: boolean;
  rows: FlatTreeRow[];
  collapsed: Set<string>;
  targetItems: Set<string>;
  externalSet: Set<string>;
  recipeOverrides: Record<string, string>;
  onToggleCollapse: (key: string) => void;
  onJumpShared: (itemId: string) => void;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  return (
    <>
      <tr className="h-9 border-y border-border bg-secondary/40">
        <td
          colSpan={colSpan}
          className="h-9 whitespace-nowrap px-4 py-0 text-3xs font-semibold text-muted-foreground"
        >
          <span>{title}</span>
          <span className="font-mono ml-1.5 opacity-75">{count}</span>
        </td>
      </tr>
      {rows.map(
        ({
          pathKey,
          depth,
          ancestorHasNext,
          isLast,
          node,
          hasChildren,
          anchorId,
          isFlashed,
        }) => {
          const isClosed = collapsed.has(pathKey);
          const isExternal = node.item ? externalSet.has(node.item) : false;
          const isTarget = node.item ? targetItems.has(node.item) : false;
          const kb = treeKindBadge(node.kind, isExternal);
          const fb = treeFoldBadge(node.tag);
          const logistics = fmtLogistics(node.rate_per_min, node.matter);
          const displayName = node.item
            ? (ITEM_MAP.get(node.item)?.name ?? node.label)
            : node.label;
          const canToggleExternal =
            Boolean(node.item) &&
            !isTarget &&
            node.kind !== 'environment_emitter' &&
            node.kind !== 'byproduct_credit' &&
            (isExternal || node.children.length > 0 || node.tag === 'shared_ref');

          return (
            <tr
              key={pathKey}
              id={anchorId}
              className={`h-9 border-b border-border/50 transition-colors hover:bg-[#f8f9fb] ${
                isFlashed
                  ? 'bg-signal/20'
                  : isExternal
                    ? 'bg-amber-50/35'
                    : depth === 0
                      ? 'bg-card font-medium'
                      : 'bg-card'
              }`}
            >
              <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                <div className="flex h-9 min-w-0 items-center">
                  {/* 祖先贯通竖线 */}
                  {ancestorHasNext.map((hasNext, level) => (
                    <span
                      key={level}
                      aria-hidden
                      className="relative h-9 w-5 shrink-0"
                    >
                      {hasNext && (
                        <span className="absolute -top-px -bottom-px left-2 w-px bg-border" />
                      )}
                    </span>
                  ))}

                  {/* 当前层级折线：├ 或 └ */}
                  {depth > 0 && (
                    <span
                      aria-hidden
                      className="relative h-9 w-5 shrink-0"
                    >
                      <span
                        className={`absolute left-2 -top-px w-px bg-border ${
                          isLast ? 'h-[19px]' : '-bottom-px'
                        }`}
                      />
                      <span className="absolute left-2 top-1/2 h-px w-3 -translate-y-1/2 bg-border" />
                    </span>
                  )}

                  {/* 仅对可折叠节点渲染紧凑展开框；展开态自底部向下引出树干连接子级 */}
                  {hasChildren && (
                    <span className="relative mr-1.5 inline-flex h-9 w-4 shrink-0 items-center justify-center">
                      {!isClosed && (
                        <span
                          aria-hidden
                          className="absolute -bottom-px left-2 top-1/2 w-px bg-border"
                        />
                      )}
                      <button
                        type="button"
                        onClick={() => onToggleCollapse(pathKey)}
                        aria-label={isClosed ? '展开子依赖' : '收起子依赖'}
                        className="relative z-10 inline-flex h-4 w-4 items-center justify-center rounded-[2px] border border-border bg-card text-muted-foreground transition-colors hover:border-foreground/50 hover:text-foreground cursor-pointer"
                      >
                        {isClosed ? (
                          <ChevronRight className="h-3 w-3" />
                        ) : (
                          <ChevronDown className="h-3 w-3" />
                        )}
                      </button>
                    </span>
                  )}

                  {node.item ? (
                    <img
                      src={itemIconUrl(node.item)}
                      alt=""
                      className="mr-1.5 h-4.5 w-4.5 shrink-0 object-contain"
                    />
                  ) : node.building ? (
                    <BuildingIcon
                      buildingId={node.building}
                      alt={node.building_name ?? ''}
                      className="mr-1.5 h-4.5 w-4.5 shrink-0 object-contain"
                    />
                  ) : null}

                  <button
                    type="button"
                    title={displayName}
                    disabled={!node.item && !node.recipe}
                    onClick={() => {
                      if (node.item) {
                        openEntity({ kind: 'item', id: node.item });
                      } else if (node.recipe) {
                        openEntity({ kind: 'recipe', id: node.recipe });
                      }
                    }}
                    className={`min-w-0 truncate text-left ${
                      node.item || node.recipe
                        ? 'text-foreground hover:underline cursor-pointer'
                        : 'text-foreground'
                    }`}
                  >
                    {displayName}
                  </button>

                  {(kb || fb) && (
                    <div className="ml-1.5 flex shrink-0 items-center gap-1">
                      {kb && <Badge variant={kb.variant}>{kb.text}</Badge>}
                      {fb &&
                        (node.tag === 'shared_ref' && node.item ? (
                          <button
                            type="button"
                            onClick={() => onJumpShared(node.item!)}
                            title="定位到下方共享产线"
                            className="cursor-pointer"
                          >
                            <Badge
                              variant="secondary"
                              className="hover:border-foreground/50"
                            >
                              {fb.text} ↘
                            </Badge>
                          </button>
                        ) : (
                          <Badge variant={fb.variant}>{fb.text}</Badge>
                        ))}
                    </div>
                  )}
                </div>
              </td>

              <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-foreground">
                {node.rate_per_min !== null ? fmtNum(node.rate_per_min) : '—'}
              </td>

              {showLogistics && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {logistics ?? '—'}
                </td>
              )}

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                {node.item && (node.recipe_name || isExternal) ? (
                  <InlineRecipeSwitcher
                    itemId={node.item}
                    currentRecipeId={node.recipe}
                    currentRecipeName={node.recipe_name}
                    isExternal={isExternal}
                    canToggleExternal={canToggleExternal}
                    onSelectRecipe={onSelectRecipe}
                    onToggleExternal={onToggleExternal}
                  />
                ) : node.recipe && node.recipe_name ? (
                  <button
                    type="button"
                    title={node.recipe_name}
                    onClick={() =>
                      openEntity({ kind: 'recipe', id: node.recipe! })
                    }
                    className="block max-w-full truncate text-left text-muted-foreground hover:text-foreground hover:underline cursor-pointer"
                  >
                    {node.recipe_name}
                  </button>
                ) : (
                  <span
                    title={node.recipe_name ?? undefined}
                    className="block truncate text-muted-foreground"
                  >
                    {node.recipe_name ?? '—'}
                  </span>
                )}
              </td>

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                {node.building && node.building_name ? (
                  <div className="flex min-w-0 items-center gap-1.5">
                    <BuildingIcon
                      buildingId={node.building}
                      alt={node.building_name}
                      className="h-4 w-4 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={node.building_name}
                      onClick={() =>
                        openEntity({ kind: 'building', id: node.building! })
                      }
                      className="min-w-0 flex-1 truncate text-left text-foreground hover:underline cursor-pointer"
                    >
                      {node.building_name}
                    </button>
                    {node.machines !== null && (
                      <span className="font-mono flex shrink-0 items-baseline gap-1 text-foreground">
                        <span>{fmtNum(node.machines)}</span>
                        <span className="text-3xs text-muted-foreground">
                          /{Math.ceil(node.machines - 1e-9)}台
                        </span>
                      </span>
                    )}
                  </div>
                ) : (
                  <span className="text-muted-foreground">—</span>
                )}
              </td>

              <td className="h-9 whitespace-nowrap px-3 py-0 text-right">
                {node.item && (
                  <div className="inline-flex items-center justify-end gap-0.5">
                    <Button
                      size="icon-sm"
                      variant="ghost"
                      title="查看合成树"
                      aria-label="查看合成树"
                      onClick={() => openItemChain(node.item!, recipeOverrides)}
                    >
                      <GitFork className="h-3.5 w-3.5" />
                    </Button>
                    {isExternal && (
                      <Button
                        size="icon-sm"
                        variant="ghost"
                        title="取消已有库存，恢复展开上游"
                        aria-label="取消已有库存"
                        onClick={() => onToggleExternal(node.item!)}
                      >
                        <Undo2 className="h-3.5 w-3.5" />
                      </Button>
                    )}
                  </div>
                )}
              </td>
            </tr>
          );
        },
      )}
    </>
  );
}

/* ==================== Sub-Table 3: 设备清单与明晦阵列 ==================== */

function BomAndFormationTable({
  plan,
  showExact,
  showLimit,
}: {
  plan: PlanResult;
  showExact: boolean;
  showLimit: boolean;
}) {
  const bomMinWidth =
    200 + (showExact ? 88 : 0) + 84 + 104 + (showLimit ? 88 : 0) + 92;

  return (
    <div className="space-y-5 bg-card p-4">
      <div className="overflow-x-auto rounded-[2px] border border-border">
        <div className="flex h-9 items-center justify-between border-b border-border bg-secondary/40 px-3 text-3xs font-semibold text-muted-foreground">
          <span>实体设备清单</span>
          <span className="font-mono">{plan.bom.length} 类</span>
        </div>
        <table
          style={{ minWidth: bomMinWidth }}
          className="w-full table-fixed border-collapse bg-card text-left text-xs"
        >
          <colgroup>
            <col />
            {showExact && <col className="w-[88px]" />}
            <col className="w-[84px]" />
            <col className="w-[104px]" />
            {showLimit && <col className="w-[88px]" />}
            <col className="w-[92px]" />
          </colgroup>
          <thead className="border-b border-border bg-[#f8f9fb] text-3xs font-medium text-muted-foreground">
            <tr className="h-9">
              <th className="h-9 whitespace-nowrap py-0 pl-3 pr-3">设备</th>
              {showExact && (
                <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                  理论台数
                </th>
              )}
              <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                实建台数
              </th>
              <th className="h-9 whitespace-nowrap px-3 py-0">满载率</th>
              {showLimit && (
                <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                  地区上限
                </th>
              )}
              <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                耗电 (W)
              </th>
            </tr>
          </thead>
          <tbody className="divide-y divide-border/60">
            {plan.bom.map((entry) => (
              <tr
                key={entry.building}
                className="h-9 bg-card transition-colors hover:bg-[#f8f9fb]"
              >
                <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-3 pr-3">
                  <div className="flex min-w-0 items-center gap-2">
                    <BuildingIcon
                      buildingId={entry.building}
                      alt={entry.building_name}
                      className="h-4.5 w-4.5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={entry.building_name}
                      onClick={() =>
                        openEntity({ kind: 'building', id: entry.building })
                      }
                      className="min-w-0 truncate font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {entry.building_name}
                    </button>
                    {entry.at_or_over_limit && (
                      <Badge variant="destructive">触顶</Badge>
                    )}
                  </div>
                </td>
                {showExact && (
                  <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                    {fmtNum(entry.exact_count)}
                  </td>
                )}
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-semibold text-foreground">
                  {entry.actual_count}
                </td>
                <td className="h-9 whitespace-nowrap px-3 py-0">
                  <UtilizationBar
                    exact={entry.exact_count}
                    actual={entry.actual_count}
                    capped={entry.at_or_over_limit}
                  />
                </td>
                {showLimit && (
                  <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                    {entry.region_limit !== null
                      ? `≤ ${entry.region_limit}`
                      : '—'}
                  </td>
                )}
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-foreground">
                  {entry.total_power_usage.toLocaleString()}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {plan.formation_lanes.length > 0 && (
        <div className="overflow-x-auto rounded-[2px] border border-border">
          <div className="flex h-9 items-center justify-between border-b border-border bg-secondary/40 px-3 text-3xs font-semibold text-muted-foreground">
            <span>明晦阵列</span>
            <span className="font-mono">{plan.formation_lanes.length} 类</span>
          </div>
          <table
            style={{ minWidth: 680 }}
            className="w-full table-fixed border-collapse bg-card text-left text-xs"
          >
            <colgroup>
              <col className="w-[120px]" />
              <col />
              <col className="w-[92px]" />
              <col className="w-[96px]" />
              <col className="w-[104px]" />
              <col className="w-[120px]" />
            </colgroup>
            <thead className="border-b border-border bg-[#f8f9fb] text-3xs font-medium text-muted-foreground">
              <tr className="h-9">
                <th className="h-9 whitespace-nowrap py-0 pl-3 pr-3">阵列</th>
                <th className="h-9 whitespace-nowrap px-3 py-0">转化</th>
                <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                  净产速 (/m)
                </th>
                <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                  含返料带速
                </th>
                <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                  理论 / 整带
                </th>
                <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                  最少片 / 投影
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border/60">
              {plan.formation_lanes.map((lane) => {
                const formulaText = lane.items
                  .map((it) => `${it.input_name} → ${it.output_name}`)
                  .join('；');
                return (
                  <tr
                    key={lane.building}
                    className="h-9 bg-card hover:bg-[#f8f9fb]"
                  >
                    <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-3 pr-3">
                      <button
                        type="button"
                        onClick={() =>
                          openEntity({ kind: 'building', id: lane.building })
                        }
                        className="cursor-pointer"
                      >
                        <Badge
                          variant="environment"
                          className="hover:border-foreground/50"
                        >
                          {lane.building_name}
                        </Badge>
                      </button>
                    </td>
                    <td
                      title={formulaText}
                      className="h-9 overflow-hidden whitespace-nowrap px-3 py-0 text-muted-foreground"
                    >
                      <div className="truncate">
                        {lane.items.map((it, idx) => (
                          <span key={`${it.input_item}->${it.output_item}`}>
                            {idx > 0 && <span className="mx-1.5">·</span>}
                            <button
                              type="button"
                              onClick={() =>
                                openEntity({ kind: 'item', id: it.input_item })
                              }
                              className="text-foreground hover:underline cursor-pointer"
                            >
                              {it.input_name}
                            </button>
                            <span className="mx-1 text-muted-foreground">→</span>
                            <button
                              type="button"
                              onClick={() =>
                                openEntity({ kind: 'item', id: it.output_item })
                              }
                              className="text-foreground hover:underline cursor-pointer"
                            >
                              {it.output_name}
                            </button>
                          </span>
                        ))}
                      </div>
                    </td>
                    <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-foreground">
                      {fmtNum(lane.net_output_per_min)}
                    </td>
                    <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                      {fmtNum(lane.gross_belt_rate_per_min)}
                    </td>
                    <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-foreground">
                      {fmtNum(lane.continuous_belts)} / {lane.discrete_belts} 带
                    </td>
                    <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-foreground">
                      {lane.min_zones} 片 · {lane.projections} 投影
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}

/* ==================== Sub-Table 4: 源头资源与净副产物 ==================== */

function ResourcesAndByproductsTable({ plan }: { plan: PlanResult }) {
  return (
    <div className="space-y-5 bg-card p-4">
      <div className="overflow-x-auto rounded-[2px] border border-border">
        <div className="flex h-9 items-center justify-between border-b border-border bg-secondary/40 px-3 text-3xs font-semibold text-muted-foreground">
          <span>自然资源消耗</span>
          <span className="font-mono">{plan.resources.length} 项</span>
        </div>
        <table
          style={{ minWidth: 580 }}
          className="w-full table-fixed border-collapse bg-card text-left text-xs"
        >
          <colgroup>
            <col />
            <col className="w-[96px]" />
            <col className="w-[96px]" />
            <col className="w-[220px]" />
          </colgroup>
          <thead className="border-b border-border bg-[#f8f9fb] text-3xs font-medium text-muted-foreground">
            <tr className="h-9">
              <th className="h-9 whitespace-nowrap py-0 pl-3 pr-3">资源</th>
              <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                消耗 (/m)
              </th>
              <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                地区上限
              </th>
              <th className="h-9 whitespace-nowrap px-3 py-0">配额占比</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-border/60">
            {plan.resources.map((res) => {
              const pct = res.utilization_pct ?? 0;
              return (
                <tr key={res.item} className="h-9 bg-card hover:bg-[#f8f9fb]">
                  <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-3 pr-3">
                    <div className="flex min-w-0 items-center gap-2">
                      <img
                        src={itemIconUrl(res.item)}
                        alt=""
                        className="h-4.5 w-4.5 shrink-0 object-contain"
                      />
                      <button
                        type="button"
                        title={res.item_name}
                        onClick={() =>
                          openEntity({ kind: 'item', id: res.item })
                        }
                        className="min-w-0 truncate text-left font-medium text-foreground hover:underline cursor-pointer"
                      >
                        {res.item_name}
                      </button>
                      <Badge variant="secondary">
                        {matterLabel(res.matter)}
                      </Badge>
                      {res.exceeded && (
                        <Badge variant="destructive">超上限</Badge>
                      )}
                    </div>
                  </td>
                  <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-medium text-foreground">
                    {fmtNum(res.rate_per_min)}
                  </td>
                  <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                    {res.region_limit !== null ? fmtNum(res.region_limit) : '不限'}
                  </td>
                  <td className="h-9 whitespace-nowrap px-3 py-0">
                    {res.region_limit !== null ? (
                      <div className="flex items-center gap-2">
                        <div className="h-1.5 flex-1 overflow-hidden rounded-[2px] bg-secondary">
                          <div
                            className={`h-full ${
                              res.exceeded
                                ? 'bg-destructive'
                                : pct >= 90
                                  ? 'bg-amber-600'
                                  : 'bg-emerald-600'
                            }`}
                            style={{ width: `${Math.min(100, pct)}%` }}
                          />
                        </div>
                        <span
                          className={`font-mono w-12 shrink-0 text-right text-3xs ${
                            res.exceeded
                              ? 'font-semibold text-destructive'
                              : 'text-foreground'
                          }`}
                        >
                          {fmtNum(pct)}%
                        </span>
                      </div>
                    ) : (
                      <Badge variant="success">无限供应</Badge>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>

      <div className="overflow-x-auto rounded-[2px] border border-border">
        <div className="flex h-9 items-center justify-between border-b border-border bg-secondary/40 px-3 text-3xs font-semibold text-muted-foreground">
          <span>未消纳副产物</span>
          <span className="font-mono">{plan.byproducts.length} 项</span>
        </div>
        {plan.byproducts.length === 0 ? (
          <div className="flex h-9 items-center bg-card px-3 text-xs text-muted-foreground">
            无净副产物盈余
          </div>
        ) : (
          <table
            style={{ minWidth: 360 }}
            className="w-full table-fixed border-collapse bg-card text-left text-xs"
          >
            <colgroup>
              <col />
              <col className="w-[120px]" />
            </colgroup>
            <thead className="border-b border-border bg-[#f8f9fb] text-3xs font-medium text-muted-foreground">
              <tr className="h-9">
                <th className="h-9 whitespace-nowrap py-0 pl-3 pr-3">副产物</th>
                <th className="h-9 whitespace-nowrap px-3 py-0 text-right">
                  净盈余 (/m)
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border/60">
              {plan.byproducts.map((bp) => (
                <tr key={bp.item} className="h-9 bg-card hover:bg-[#f8f9fb]">
                  <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-3 pr-3">
                    <div className="flex min-w-0 items-center gap-2">
                      <img
                        src={itemIconUrl(bp.item)}
                        alt=""
                        className="h-4.5 w-4.5 shrink-0 object-contain"
                      />
                      <button
                        type="button"
                        title={bp.item_name}
                        onClick={() =>
                          openEntity({ kind: 'item', id: bp.item })
                        }
                        className="min-w-0 truncate text-left font-medium text-foreground hover:underline cursor-pointer"
                      >
                        {bp.item_name}
                      </button>
                      <Badge variant="secondary">
                        {matterLabel(bp.matter)}
                      </Badge>
                    </div>
                  </td>
                  <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-medium text-foreground">
                    +{fmtNum(bp.rate_per_min)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
