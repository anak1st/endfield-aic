/**
 * 配方分析工作台核心视图（直连后端 `aic-planner` 求解器）。
 *
 * 视觉与对齐规范：
 * - 主底色一律纯白（`bg-card`），仅用细灰线（`border-border`）与极浅灰（`bg-secondary/35`）区分结构层级；
 * - 顶栏与工具行控件严格统一 `h-7`，表格行内交互控件严格统一 `h-6`，所有标签强制复用 `<Badge>`（`h-5`、`rounded-[2px]`）；
 * - 所有数值列统一 `font-mono text-right` 右对齐。
 */

import {
  AlertTriangle,
  Check,
  ChevronDown,
  ChevronRight,
  ChevronsDownUp,
  ChevronsUpDown,
  GitFork,
  PackageCheck,
  RotateCcw,
  X,
  Zap,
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
import { openItemChain } from '@/store/chainStore';
import { openEntity } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { Tabs, TabsList, TabsTrigger } from '@/ui/Tabs';
import { Z_LAYER } from '@/ui/layers';

type AnalysisTab = 'summary' | 'tree' | 'bom' | 'resources';

function fmtNum(v: number): string {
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

/** 表内紧凑配方切换弹层（固定 h-6、rounded-[2px]，与表内其余按钮严格等高）。 */
function InlineRecipeSwitcher({
  itemId,
  currentRecipeId,
  currentRecipeName,
  onSelect,
}: {
  itemId: string;
  currentRecipeId: string | null;
  currentRecipeName: string;
  onSelect: (itemId: string, recipeId: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const candidates = useMemo(() => candidateRecipesForItem(itemId), [itemId]);

  if (candidates.length <= 1) {
    return currentRecipeId ? (
      <button
        type="button"
        onClick={() => openEntity({ kind: 'recipe', id: currentRecipeId })}
        className="max-w-full truncate text-left text-xs text-muted-foreground hover:text-foreground hover:underline cursor-pointer"
      >
        {currentRecipeName}
      </button>
    ) : (
      <span className="truncate text-xs text-muted-foreground">
        {currentRecipeName}
      </span>
    );
  }

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button
          type="button"
          title="点击切换该物品的优先工艺路线"
          className="inline-flex h-6 max-w-full items-center gap-1 rounded-[2px] border border-border bg-card px-2 text-2xs text-foreground transition-colors hover:border-foreground/50 hover:bg-accent cursor-pointer"
        >
          <span className="truncate">{currentRecipeName}</span>
          <ChevronDown className="h-3 w-3 shrink-0 text-muted-foreground" />
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          side="bottom"
          align="start"
          sideOffset={4}
          className={`${Z_LAYER.POPOVER} w-80 rounded-[2px] border border-foreground/25 bg-card p-1.5 shadow-lg outline-none`}
        >
          <div className="mb-1 flex items-center justify-between border-b border-border px-1.5 pb-1 text-3xs text-muted-foreground">
            <span className="font-medium text-foreground">
              切换「{ITEM_MAP.get(itemId)?.name ?? itemId}」工艺
            </span>
            <span className="font-mono">{candidates.length} 条可选</span>
          </div>
          <div className="max-h-60 space-y-1 overflow-y-auto">
            {candidates.map((alt) => {
              const active = alt.id === currentRecipeId;
              const bldId = alt.buildings[0];
              const bld = bldId ? BUILDING_MAP.get(bldId) : undefined;
              return (
                <button
                  key={alt.id}
                  type="button"
                  onClick={() => {
                    onSelect(itemId, alt.id);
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
      <div className="h-1.5 w-12 overflow-hidden rounded-[2px] bg-secondary">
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
      <span className="font-mono w-8 text-right text-3xs text-muted-foreground">
        {Math.round(pct)}%
      </span>
    </div>
  );
}

interface RecipeAnalysisViewProps {
  plan: PlanResult;
  recipeOverrides: Record<string, string>;
  externalInputs: string[];
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onRemoveOverride: (itemId: string) => void;
  onToggleExternal: (itemId: string) => void;
  onResetAllAdjustments: () => void;
}

export function RecipeAnalysisView({
  plan,
  recipeOverrides,
  externalInputs,
  onSelectRecipe,
  onRemoveOverride,
  onToggleExternal,
  onResetAllAdjustments,
}: RecipeAnalysisViewProps) {
  const [tab, setTab] = useState<AnalysisTab>('summary');
  const [collapsed, setCollapsed] = useState<Set<string>>(() => new Set());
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

  const totalActualBuildings = useMemo(
    () => plan.bom.reduce((sum, b) => sum + b.actual_count, 0),
    [plan.bom],
  );
  const cappedBuildings = useMemo(
    () => plan.bom.filter((b) => b.at_or_over_limit),
    [plan.bom],
  );
  const limitedResources = useMemo(
    () => plan.resources.filter((r) => r.region_limit !== null),
    [plan.resources],
  );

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

  const overrideEntries = Object.entries(recipeOverrides);
  const hasAdjustments =
    overrideEntries.length > 0 || externalInputs.length > 0;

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
    <div className="flex h-full min-h-0 flex-col bg-card">
      {/* 1. 顶层 KPI 与地区资源配额仪表条（纯白底） */}
      <div className="flex flex-wrap items-center gap-x-5 gap-y-2 border-b border-border bg-card px-4 py-2.5">
        <div className="flex items-center gap-2">
          <Zap className="h-3.5 w-3.5 text-amber-700" />
          <span className="text-3xs text-muted-foreground">总耗电</span>
          <span className="font-mono text-xs font-semibold text-foreground">
            {plan.power.total_power_usage.toLocaleString()} W
          </span>
          <span className="font-mono text-3xs text-muted-foreground">
            (净需 {plan.power.net_power_required.toLocaleString()} W)
          </span>
        </div>

        <div className="h-4 w-px bg-border" />

        <div className="flex items-center gap-2">
          <span className="text-3xs text-muted-foreground">实建设备</span>
          <span className="font-mono text-xs font-semibold text-foreground">
            {totalActualBuildings} 台
          </span>
          {cappedBuildings.map((b) => (
            <Badge key={b.building} variant="destructive">
              {b.building_name} {b.actual_count}/{b.region_limit}
            </Badge>
          ))}
        </div>

        {limitedResources.length > 0 && (
          <>
            <div className="h-4 w-px bg-border" />
            <div className="flex flex-wrap items-center gap-3">
              {limitedResources.map((res) => {
                const pct = Math.min(100, res.utilization_pct ?? 0);
                return (
                  <div
                    key={res.item}
                    className="flex items-center gap-1.5"
                    title={`${res.item_name}：${fmtNum(res.rate_per_min)} / ${fmtNum(res.region_limit ?? 0)} /min`}
                  >
                    <img
                      src={itemIconUrl(res.item)}
                      alt={res.item_name}
                      className="h-4 w-4 shrink-0 object-contain"
                    />
                    <span className="text-3xs text-foreground">
                      {res.item_name}
                    </span>
                    <div className="h-1.5 w-14 overflow-hidden rounded-[2px] bg-secondary">
                      <div
                        className={`h-full ${
                          res.exceeded
                            ? 'bg-destructive'
                            : pct >= 90
                              ? 'bg-amber-600'
                              : 'bg-emerald-600'
                        }`}
                        style={{ width: `${pct}%` }}
                      />
                    </div>
                    <span
                      className={`font-mono text-3xs ${
                        res.exceeded
                          ? 'font-semibold text-destructive'
                          : 'text-muted-foreground'
                      }`}
                    >
                      {Math.round(res.utilization_pct ?? 0)}%
                    </span>
                  </div>
                );
              })}
            </div>
          </>
        )}
      </div>

      {/* 2. 当前覆写/外供标签与告警条 */}
      {(hasAdjustments || plan.warnings.length > 0) && (
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border bg-secondary/25 px-4 py-1.5">
          <div className="flex flex-wrap items-center gap-1.5">
            {overrideEntries.map(([itemId, rid]) => (
              <span
                key={`ov-${itemId}`}
                className="inline-flex h-5 items-center gap-1 rounded-[2px] border border-foreground/25 bg-card px-1.5 text-3xs text-foreground"
              >
                <span>
                  工艺覆写：{ITEM_MAP.get(itemId)?.name ?? itemId} → {rid}
                </span>
                <button
                  type="button"
                  onClick={() => onRemoveOverride(itemId)}
                  className="text-muted-foreground hover:text-foreground cursor-pointer"
                  aria-label="取消工艺覆写"
                >
                  <X className="h-3 w-3" />
                </button>
              </span>
            ))}
            {externalInputs.map((itemId) => (
              <span
                key={`ext-${itemId}`}
                className="inline-flex h-5 items-center gap-1 rounded-[2px] border border-amber-700/30 bg-amber-50 px-1.5 text-3xs text-amber-800"
              >
                <span>外供截断：{ITEM_MAP.get(itemId)?.name ?? itemId}</span>
                <button
                  type="button"
                  onClick={() => onToggleExternal(itemId)}
                  className="hover:text-foreground cursor-pointer"
                  aria-label="取消外供截断"
                >
                  <X className="h-3 w-3" />
                </button>
              </span>
            ))}
            {hasAdjustments && (
              <Button size="sm" variant="ghost" onClick={onResetAllAdjustments}>
                <RotateCcw className="h-3 w-3" />
                <span>清空调整</span>
              </Button>
            )}
          </div>

          {plan.warnings.length > 0 && (
            <div className="flex flex-wrap items-center gap-1.5">
              {plan.warnings.map((w, idx) => (
                <Badge
                  key={idx}
                  variant={w.level === 'warn' ? 'destructive' : 'secondary'}
                >
                  {w.level === 'warn' && <AlertTriangle className="h-3 w-3" />}
                  <span>{w.message}</span>
                </Badge>
              ))}
            </div>
          )}
        </div>
      )}

      {/* 3. 四子表切换栏（左右控件严格对齐 h-7） */}
      <div className="flex h-11 shrink-0 items-center justify-between border-b border-border bg-card px-4">
        <Tabs value={tab} onValueChange={(v) => setTab(v as AnalysisTab)}>
          <TabsList>
            <TabsTrigger value="summary" className="gap-1.5">
              <span>配方汇总表</span>
              <span className="font-mono text-3xs text-muted-foreground">
                {sortedRecipes.length}
              </span>
            </TabsTrigger>
            <TabsTrigger value="tree" className="gap-1.5">
              <span>层级分解树</span>
              <span className="font-mono text-3xs text-muted-foreground">
                {plan.tree_roots.length}
              </span>
            </TabsTrigger>
            <TabsTrigger value="bom" className="gap-1.5">
              <span>设备与阵列</span>
              <span className="font-mono text-3xs text-muted-foreground">
                {plan.bom.length}
              </span>
            </TabsTrigger>
            <TabsTrigger value="resources" className="gap-1.5">
              <span>资源与副产</span>
              <span className="font-mono text-3xs text-muted-foreground">
                {plan.resources.length}
              </span>
            </TabsTrigger>
          </TabsList>
        </Tabs>

        {tab === 'tree' && (
          <div className="flex items-center gap-2">
            <Button
              size="default"
              variant="outline"
              onClick={() => setCollapsed(new Set())}
            >
              <ChevronsUpDown className="h-3.5 w-3.5" />
              <span>全部展开</span>
            </Button>
            <Button
              size="default"
              variant="outline"
              onClick={() => {
                const keys = new Set<string>();
                const walk = (n: TreeNode, path: string) => {
                  if (n.children.length > 0) {
                    keys.add(path);
                    n.children.forEach((c, i) => walk(c, `${path}.${i}`));
                  }
                };
                plan.tree_roots.forEach((r, i) => walk(r, String(i)));
                setCollapsed(keys);
              }}
            >
              <ChevronsDownUp className="h-3.5 w-3.5" />
              <span>全部收起</span>
            </Button>
          </div>
        )}
      </div>

      {/* 4. 主表格区（纯白底色） */}
      <ScrollArea className="min-h-0 flex-1 bg-card">
        {tab === 'summary' && (
          <SummaryRecipeTable
            recipes={sortedRecipes}
            targetItems={targetItemSet}
            externalSet={externalSet}
            recipeOverrides={recipeOverrides}
            onSelectRecipe={onSelectRecipe}
            onToggleExternal={onToggleExternal}
          />
        )}

        {tab === 'tree' && (
          <GroupedTreeTable
            sections={treeSections}
            collapsed={collapsed}
            flashSharedItem={flashSharedItem}
            externalSet={externalSet}
            recipeOverrides={recipeOverrides}
            onToggleCollapse={(key) =>
              setCollapsed((prev) => {
                const next = new Set(prev);
                if (next.has(key)) next.delete(key);
                else next.add(key);
                return next;
              })
            }
            onJumpShared={jumpToSharedTree}
            onSelectRecipe={onSelectRecipe}
            onToggleExternal={onToggleExternal}
          />
        )}

        {tab === 'bom' && <BomAndFormationTable plan={plan} />}

        {tab === 'resources' && <ResourcesAndByproductsTable plan={plan} />}
      </ScrollArea>
    </div>
  );
}

/* ==================== Sub-Table 1: 配方汇总表 ==================== */

function SummaryRecipeTable({
  recipes,
  targetItems,
  externalSet,
  recipeOverrides,
  onSelectRecipe,
  onToggleExternal,
}: {
  recipes: RecipeSummary[];
  targetItems: Set<string>;
  externalSet: Set<string>;
  recipeOverrides: Record<string, string>;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  return (
    <table className="w-full border-collapse bg-card text-left text-xs">
      <thead className="sticky top-0 z-10 border-b border-border bg-card text-3xs font-medium text-muted-foreground">
        <tr>
          <th className="py-2.5 pl-4 pr-3">主产出物</th>
          <th className="w-24 px-3 py-2.5 text-right">总产速 (/m)</th>
          <th className="w-24 px-3 py-2.5 text-right">带 / 管</th>
          <th className="w-56 px-3 py-2.5">选用工艺（可切换）</th>
          <th className="w-56 px-3 py-2.5">设备与台数</th>
          <th className="w-28 px-3 py-2.5">满载率</th>
          <th className="w-24 px-3 py-2.5 text-right">耗电 (W)</th>
          <th className="w-24 px-3 py-2.5 text-right">操作</th>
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

          return (
            <tr
              key={rs.recipe}
              className="bg-card transition-colors hover:bg-secondary/35"
            >
              <td className="py-2 pl-4 pr-3">
                {primaryItemId ? (
                  <div className="flex items-center gap-2">
                    <img
                      src={itemIconUrl(primaryItemId)}
                      alt=""
                      className="h-5 w-5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      onClick={() =>
                        openEntity({ kind: 'item', id: primaryItemId })
                      }
                      className="truncate font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {ITEM_MAP.get(primaryItemId)?.name ?? primaryItemId}
                    </button>
                    {isTarget && <Badge variant="signal">目标</Badge>}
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
                  <div className="flex items-center gap-2">
                    <Badge variant="environment">环境维持</Badge>
                    <span className="text-foreground">{rs.recipe_name}</span>
                  </div>
                )}
              </td>

              <td className="font-mono px-3 py-2 text-right font-medium text-foreground">
                {primaryRate !== null ? fmtNum(primaryRate) : '—'}
              </td>

              <td className="font-mono px-3 py-2 text-right text-muted-foreground">
                {logistics ?? '—'}
              </td>

              <td className="px-3 py-2">
                {primaryItemId && !isEnv ? (
                  <InlineRecipeSwitcher
                    itemId={primaryItemId}
                    currentRecipeId={rs.recipe}
                    currentRecipeName={rs.recipe_name}
                    onSelect={onSelectRecipe}
                  />
                ) : (
                  <span className="text-muted-foreground">{rs.recipe_name}</span>
                )}
              </td>

              <td className="px-3 py-2">
                <div className="flex items-center gap-1.5">
                  <BuildingIcon
                    buildingId={rs.building}
                    alt={rs.building_name}
                    className="h-4 w-4 shrink-0 object-contain"
                  />
                  <button
                    type="button"
                    onClick={() =>
                      openEntity({ kind: 'building', id: rs.building })
                    }
                    className="truncate text-foreground hover:underline cursor-pointer"
                  >
                    {rs.building_name}
                  </button>
                  <span className="font-mono ml-auto shrink-0 text-foreground">
                    {fmtNum(rs.machines)}
                    <span className="ml-1 text-3xs text-muted-foreground">
                      (建{rs.actual_machines})
                    </span>
                  </span>
                </div>
              </td>

              <td className="px-3 py-2">
                <UtilizationBar
                  exact={rs.machines}
                  actual={rs.actual_machines}
                />
              </td>

              <td className="font-mono px-3 py-2 text-right text-muted-foreground">
                {totalPower > 0 ? totalPower.toLocaleString() : '0'}
              </td>

              <td className="px-3 py-2 text-right">
                {primaryItemId && (
                  <div className="inline-flex items-center justify-end gap-1">
                    <Button
                      size="icon-sm"
                      variant="ghost"
                      title="查看该物品的横向合成树"
                      aria-label="查看横向合成树"
                      onClick={() =>
                        openItemChain(primaryItemId, recipeOverrides)
                      }
                    >
                      <GitFork className="h-3.5 w-3.5" />
                    </Button>
                    {!isTarget && rs.kind !== 'extraction' && (
                      <Button
                        size="icon-sm"
                        variant={
                          externalSet.has(primaryItemId) ? 'signal' : 'ghost'
                        }
                        title="设为已有库存外供，截断上游展开"
                        aria-label="切换外供截断"
                        onClick={() => onToggleExternal(primaryItemId)}
                      >
                        <PackageCheck className="h-3.5 w-3.5" />
                      </Button>
                    )}
                  </div>
                )}
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}

/* ==================== Sub-Table 2: 分组层级分解树 ==================== */

function treeKindBadge(
  kind: TreeNodeKind,
): {
  text: string;
  variant: 'warning' | 'environment' | 'success' | 'destructive';
} | null {
  switch (kind) {
    case 'activation_input':
      return { text: '激活口', variant: 'warning' };
    case 'environment_emitter':
      return { text: '环境维持', variant: 'environment' };
    case 'byproduct_credit':
      return { text: '副产抵扣', variant: 'success' };
    case 'external_or_unmet':
      return { text: '外供/缺口', variant: 'warning' };
    default:
      return null;
  }
}

function treeFoldBadge(
  tag: TreeFoldTag,
): { text: string; variant: 'secondary' | 'warning' | 'destructive' } | null {
  switch (tag) {
    case 'shared_ref':
      return { text: '共享 (*)', variant: 'secondary' };
    case 'cycle_ref':
      return { text: '闭环 (↻)', variant: 'warning' };
    case 'capped':
      return { text: '触顶回退', variant: 'destructive' };
    case 'unmet':
      return { text: '供给不足', variant: 'destructive' };
    default:
      return null;
  }
}

function GroupedTreeTable({
  sections,
  collapsed,
  flashSharedItem,
  externalSet,
  recipeOverrides,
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
  externalSet: Set<string>;
  recipeOverrides: Record<string, string>;
  onToggleCollapse: (key: string) => void;
  onJumpShared: (itemId: string) => void;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  const groups = [
    { key: 'targets', title: 'TARGET // 目标产线树', items: sections.targets },
    {
      key: 'shared',
      title: 'SHARED // 共享中间产物独立树',
      items: sections.shared,
    },
    { key: 'env', title: 'ENVIRONMENT // 环境维持设施', items: sections.env },
  ].filter((g) => g.items.length > 0);

  return (
    <table className="w-full border-collapse bg-card text-left text-xs">
      <thead className="sticky top-0 z-10 border-b border-border bg-card text-3xs font-medium text-muted-foreground">
        <tr>
          <th className="py-2.5 pl-4 pr-3">产物与依赖层级</th>
          <th className="w-24 px-3 py-2.5 text-right">速率 (/m)</th>
          <th className="w-24 px-3 py-2.5 text-right">带 / 管</th>
          <th className="w-56 px-3 py-2.5">选用工艺</th>
          <th className="w-52 px-3 py-2.5">设备与台数</th>
          <th className="w-24 px-3 py-2.5 text-right">操作</th>
        </tr>
      </thead>
      <tbody>
        {groups.map((group) => {
          const rows: {
            pathKey: string;
            depth: number;
            node: TreeNode;
            hasChildren: boolean;
            anchorId?: string;
            isFlashed?: boolean;
          }[] = [];

          for (const { root, rootIdx } of group.items) {
            const walk = (n: TreeNode, pathKey: string, depth: number) => {
              const hasChildren = n.children.length > 0;
              rows.push({
                pathKey,
                depth,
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
                n.children.forEach((c, idx) =>
                  walk(c, `${pathKey}.${idx}`, depth + 1),
                );
              }
            };
            walk(root, String(rootIdx), 0);
          }

          return (
            <SectionRows
              key={group.key}
              title={group.title}
              count={group.items.length}
              rows={rows}
              collapsed={collapsed}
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
  rows,
  collapsed,
  externalSet,
  recipeOverrides,
  onToggleCollapse,
  onJumpShared,
  onSelectRecipe,
  onToggleExternal,
}: {
  title: string;
  count: number;
  rows: {
    pathKey: string;
    depth: number;
    node: TreeNode;
    hasChildren: boolean;
    anchorId?: string;
    isFlashed?: boolean;
  }[];
  collapsed: Set<string>;
  externalSet: Set<string>;
  recipeOverrides: Record<string, string>;
  onToggleCollapse: (key: string) => void;
  onJumpShared: (itemId: string) => void;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  return (
    <>
      <tr className="border-y border-border bg-secondary/35">
        <td
          colSpan={6}
          className="font-mono px-4 py-1.5 text-3xs font-semibold tracking-wide text-muted-foreground"
        >
          {title} · {count}
        </td>
      </tr>
      {rows.map(({ pathKey, depth, node, hasChildren, anchorId, isFlashed }) => {
        const isClosed = collapsed.has(pathKey);
        const kb = treeKindBadge(node.kind);
        const fb = treeFoldBadge(node.tag);
        const logistics = fmtLogistics(node.rate_per_min, node.matter);

        return (
          <tr
            key={pathKey}
            id={anchorId}
            className={`border-b border-border/60 transition-colors hover:bg-secondary/35 ${
              isFlashed
                ? 'bg-signal/25'
                : depth === 0
                  ? 'bg-card font-medium'
                  : 'bg-card'
            }`}
          >
            <td className="py-1.5 pl-4 pr-3">
              <div className="flex items-center gap-1.5">
                {depth > 0 && (
                  <div className="flex shrink-0 items-center self-stretch">
                    {Array.from({ length: depth }).map((_, i) => (
                      <span
                        key={i}
                        className={`inline-block h-7 w-4 border-l ${
                          i === depth - 1
                            ? 'border-foreground/30'
                            : 'border-border/70'
                        }`}
                      />
                    ))}
                  </div>
                )}

                {hasChildren ? (
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    onClick={() => onToggleCollapse(pathKey)}
                    aria-label={isClosed ? '展开子依赖' : '收起子依赖'}
                  >
                    {isClosed ? (
                      <ChevronRight className="h-3.5 w-3.5" />
                    ) : (
                      <ChevronDown className="h-3.5 w-3.5" />
                    )}
                  </Button>
                ) : (
                  <span className="inline-block h-6 w-6 shrink-0" />
                )}

                {node.item && (
                  <img
                    src={itemIconUrl(node.item)}
                    alt=""
                    className="h-5 w-5 shrink-0 object-contain"
                  />
                )}

                <button
                  type="button"
                  disabled={!node.item}
                  onClick={() =>
                    node.item && openEntity({ kind: 'item', id: node.item })
                  }
                  className={`truncate text-left ${
                    node.item
                      ? 'text-foreground hover:underline cursor-pointer'
                      : 'text-foreground'
                  }`}
                >
                  {node.label}
                </button>

                {kb && <Badge variant={kb.variant}>{kb.text}</Badge>}
                {fb &&
                  (node.tag === 'shared_ref' && node.item ? (
                    <button
                      type="button"
                      onClick={() => onJumpShared(node.item!)}
                      title="点击定位到下方共享中间产物独立树"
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
            </td>

            <td className="font-mono px-3 py-1.5 text-right text-foreground">
              {node.rate_per_min !== null ? fmtNum(node.rate_per_min) : '—'}
            </td>

            <td className="font-mono px-3 py-1.5 text-right text-muted-foreground">
              {logistics ?? '—'}
            </td>

            <td className="px-3 py-1.5">
              {node.item && node.recipe_name ? (
                <InlineRecipeSwitcher
                  itemId={node.item}
                  currentRecipeId={node.recipe}
                  currentRecipeName={node.recipe_name}
                  onSelect={onSelectRecipe}
                />
              ) : (
                <span className="text-muted-foreground">
                  {node.recipe_name ?? '—'}
                </span>
              )}
            </td>

            <td className="px-3 py-1.5">
              {node.building && node.building_name ? (
                <div className="flex items-center gap-1.5">
                  <BuildingIcon
                    buildingId={node.building}
                    alt={node.building_name}
                    className="h-4 w-4 shrink-0 object-contain"
                  />
                  <span className="truncate text-foreground">
                    {node.building_name}
                  </span>
                  {node.machines !== null && (
                    <span className="font-mono ml-auto shrink-0 text-foreground">
                      {fmtNum(node.machines)}
                      <span className="ml-1 text-3xs text-muted-foreground">
                        (建{Math.ceil(node.machines - 1e-9)})
                      </span>
                    </span>
                  )}
                </div>
              ) : (
                <span className="text-muted-foreground">—</span>
              )}
            </td>

            <td className="px-3 py-1.5 text-right">
              {node.item && (
                <div className="inline-flex items-center justify-end gap-1">
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    title="查看该物品的横向合成树"
                    aria-label="查看横向合成树"
                    onClick={() => openItemChain(node.item!, recipeOverrides)}
                  >
                    <GitFork className="h-3.5 w-3.5" />
                  </Button>
                  {depth > 0 && node.kind === 'item' && (
                    <Button
                      size="icon-sm"
                      variant={externalSet.has(node.item) ? 'signal' : 'ghost'}
                      title="设为已有库存外供，截断上游展开"
                      aria-label="切换外供截断"
                      onClick={() => onToggleExternal(node.item!)}
                    >
                      <PackageCheck className="h-3.5 w-3.5" />
                    </Button>
                  )}
                </div>
              )}
            </td>
          </tr>
        );
      })}
    </>
  );
}

/* ==================== Sub-Table 3: 设备清单与明晦阵列 ==================== */

function BomAndFormationTable({ plan }: { plan: PlanResult }) {
  return (
    <div className="space-y-6 bg-card p-4">
      <div className="overflow-hidden rounded-[2px] border border-border">
        <div className="border-b border-border bg-secondary/35 px-3 py-2 font-mono text-3xs font-semibold text-muted-foreground">
          BOM // 实体设备建造清单（{plan.bom.length} 类）
        </div>
        <table className="w-full border-collapse bg-card text-left text-xs">
          <thead className="border-b border-border bg-card text-3xs font-medium text-muted-foreground">
            <tr>
              <th className="py-2 pl-3 pr-3">设备</th>
              <th className="w-24 px-3 py-2 text-right">理论台数</th>
              <th className="w-24 px-3 py-2 text-right">实建台数</th>
              <th className="w-28 px-3 py-2">平均满载率</th>
              <th className="w-28 px-3 py-2 text-right">地区上限</th>
              <th className="w-28 px-3 py-2 text-right">总耗电 (W)</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-border/60">
            {plan.bom.map((entry) => (
              <tr
                key={entry.building}
                className="bg-card transition-colors hover:bg-secondary/35"
              >
                <td className="py-2 pl-3 pr-3">
                  <div className="flex items-center gap-2">
                    <BuildingIcon
                      buildingId={entry.building}
                      alt={entry.building_name}
                      className="h-5 w-5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      onClick={() =>
                        openEntity({ kind: 'building', id: entry.building })
                      }
                      className="font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {entry.building_name}
                    </button>
                    {entry.at_or_over_limit && (
                      <Badge variant="destructive">触顶</Badge>
                    )}
                  </div>
                </td>
                <td className="font-mono px-3 py-2 text-right text-muted-foreground">
                  {fmtNum(entry.exact_count)}
                </td>
                <td className="font-mono px-3 py-2 text-right font-semibold text-foreground">
                  {entry.actual_count}
                </td>
                <td className="px-3 py-2">
                  <UtilizationBar
                    exact={entry.exact_count}
                    actual={entry.actual_count}
                    capped={entry.at_or_over_limit}
                  />
                </td>
                <td className="font-mono px-3 py-2 text-right text-muted-foreground">
                  {entry.region_limit !== null ? `≤ ${entry.region_limit}` : '—'}
                </td>
                <td className="font-mono px-3 py-2 text-right text-foreground">
                  {entry.total_power_usage.toLocaleString()}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {plan.formation_lanes.length > 0 && (
        <div className="overflow-hidden rounded-[2px] border border-border">
          <div className="border-b border-border bg-secondary/35 px-3 py-2 font-mono text-3xs font-semibold text-muted-foreground">
            FORMATIONS // 明晦阵列直穿过带与投影理论下限
          </div>
          <table className="w-full border-collapse bg-card text-left text-xs">
            <thead className="border-b border-border bg-card text-3xs font-medium text-muted-foreground">
              <tr>
                <th className="py-2 pl-3 pr-3">阵列类型</th>
                <th className="px-3 py-2">过阵转化</th>
                <th className="w-24 px-3 py-2 text-right">净产速 (/m)</th>
                <th className="w-28 px-3 py-2 text-right">含返料带速</th>
                <th className="w-28 px-3 py-2 text-right">理论 / 整带</th>
                <th className="w-28 px-3 py-2 text-right">最少片 / 投影</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border/60">
              {plan.formation_lanes.map((lane) => (
                <tr key={lane.building} className="bg-card hover:bg-secondary/35">
                  <td className="py-2 pl-3 pr-3">
                    <Badge variant="environment">{lane.building_name}</Badge>
                  </td>
                  <td className="px-3 py-2 text-muted-foreground">
                    {lane.items
                      .map((it) => `${it.input_name} → ${it.output_name}`)
                      .join('；')}
                  </td>
                  <td className="font-mono px-3 py-2 text-right text-foreground">
                    {fmtNum(lane.net_output_per_min)}
                  </td>
                  <td className="font-mono px-3 py-2 text-right text-muted-foreground">
                    {fmtNum(lane.gross_belt_rate_per_min)}
                  </td>
                  <td className="font-mono px-3 py-2 text-right text-foreground">
                    {fmtNum(lane.continuous_belts)} / {lane.discrete_belts} 带
                  </td>
                  <td className="font-mono px-3 py-2 text-right text-foreground">
                    {lane.min_zones} 片 · {lane.projections} 投影
                  </td>
                </tr>
              ))}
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
    <div className="space-y-6 bg-card p-4">
      <div className="overflow-hidden rounded-[2px] border border-border">
        <div className="border-b border-border bg-secondary/35 px-3 py-2 font-mono text-3xs font-semibold text-muted-foreground">
          RESOURCES // 源头资源消耗与地区配额占比（{plan.resources.length} 项）
        </div>
        <table className="w-full border-collapse bg-card text-left text-xs">
          <thead className="border-b border-border bg-card text-3xs font-medium text-muted-foreground">
            <tr>
              <th className="py-2 pl-3 pr-3">自然资源</th>
              <th className="w-24 px-3 py-2 text-right">消耗 (/m)</th>
              <th className="w-24 px-3 py-2 text-right">地区上限</th>
              <th className="w-56 px-3 py-2">配额占比</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-border/60">
            {plan.resources.map((res) => {
              const pct = res.utilization_pct ?? 0;
              return (
                <tr key={res.item} className="bg-card hover:bg-secondary/35">
                  <td className="py-2 pl-3 pr-3">
                    <div className="flex items-center gap-2">
                      <img
                        src={itemIconUrl(res.item)}
                        alt=""
                        className="h-5 w-5 shrink-0 object-contain"
                      />
                      <span className="font-medium text-foreground">
                        {res.item_name}
                      </span>
                      <Badge variant="secondary">
                        {matterLabel(res.matter)}
                      </Badge>
                      {res.exceeded && (
                        <Badge variant="destructive">超上限</Badge>
                      )}
                    </div>
                  </td>
                  <td className="font-mono px-3 py-2 text-right font-medium text-foreground">
                    {fmtNum(res.rate_per_min)}
                  </td>
                  <td className="font-mono px-3 py-2 text-right text-muted-foreground">
                    {res.region_limit !== null ? fmtNum(res.region_limit) : '不限'}
                  </td>
                  <td className="px-3 py-2">
                    {res.region_limit !== null ? (
                      <div className="flex items-center gap-2">
                        <div className="h-2 flex-1 overflow-hidden rounded-[2px] bg-secondary">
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
                          className={`font-mono w-12 text-right text-3xs ${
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

      <div className="overflow-hidden rounded-[2px] border border-border">
        <div className="border-b border-border bg-secondary/35 px-3 py-2 font-mono text-3xs font-semibold text-muted-foreground">
          BYPRODUCTS // 未消纳净副产物盈余（{plan.byproducts.length} 项）
        </div>
        {plan.byproducts.length === 0 ? (
          <div className="bg-card px-4 py-4 text-xs text-muted-foreground">
            全部副产物均已在产线内部完全回收消纳，无净盈余。
          </div>
        ) : (
          <table className="w-full border-collapse bg-card text-left text-xs">
            <thead className="border-b border-border bg-card text-3xs font-medium text-muted-foreground">
              <tr>
                <th className="py-2 pl-3 pr-3">副产物</th>
                <th className="w-32 px-3 py-2 text-right">净盈余 (/m)</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border/60">
              {plan.byproducts.map((bp) => (
                <tr key={bp.item} className="bg-card hover:bg-secondary/35">
                  <td className="py-2 pl-3 pr-3">
                    <div className="flex items-center gap-2">
                      <img
                        src={itemIconUrl(bp.item)}
                        alt=""
                        className="h-5 w-5 shrink-0 object-contain"
                      />
                      <span className="font-medium text-foreground">
                        {bp.item_name}
                      </span>
                      <Badge variant="secondary">
                        {matterLabel(bp.matter)}
                      </Badge>
                    </div>
                  </td>
                  <td className="font-mono px-3 py-2 text-right font-medium text-foreground">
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
