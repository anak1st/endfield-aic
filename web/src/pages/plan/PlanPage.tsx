/**
 * 配方分析全屏页（`/plan`）：
 *
 * - 极简单行 `PageHeader`（返回锚点 + 四视图 Tabs + 右侧收敛操作与提示弹层）；
 * - 下方采用「左侧配置与配额栏 + 右侧全高主分析表」两栏布局，彻底消除头重脚轻；
 * - 切换地区自动跟随该地区毕业配方，并提供搜索式目标产物选择器。
 */

import {
  AlertTriangle,
  Check,
  ChevronsDownUp,
  ChevronsUpDown,
  Info,
  RotateCcw,
  SlidersHorizontal,
  X,
} from 'lucide-react';
import { Popover } from 'radix-ui';
import { useEffect, useMemo, useState } from 'react';
import { postPlan } from '@/domain/api';
import { itemIconUrl } from '@/domain/catalog';
import { ITEM_MAP, RECIPE_INDEX } from '@/domain/catalogData';
import type { PlanResult, ProcessId, TreeNode } from '@/domain/planTypes';
import { usePageBack } from '@/shell/usePageBack';
import { openEntity } from '@/store/entityNavStore';
import { usePlanStore } from '@/store/planStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { PageHeader } from '@/ui/PageHeader';
import { ScrollArea } from '@/ui/ScrollArea';
import { Tabs, TabsList, TabsTrigger } from '@/ui/Tabs';
import { Z_LAYER } from '@/ui/layers';
import {
  type AnalysisTab,
  DEFAULT_VISIBLE_COLUMNS,
  type OptionalColumnKey,
  RecipeAnalysisView,
  TAB_OPTIONAL_COLUMNS,
  fmtNum,
} from './RecipeAnalysisView';
import { TargetPicker } from './TargetPicker';

const REGION_TABS = [
  { id: 'wuling', label: '武陵' },
  { id: 'valley_iv', label: '四号谷地' },
] as const;

export function PlanPage() {
  const { backLabel, onBack } = usePageBack();
  const region = usePlanStore((s) => s.region);
  const targets = usePlanStore((s) => s.targets);
  const recipeOverrides = usePlanStore((s) => s.recipeOverrides);
  const externalInputs = usePlanStore((s) => s.externalInputs);
  const setRegion = usePlanStore((s) => s.setRegion);
  const resetToGraduation = usePlanStore((s) => s.resetToGraduation);
  const setTargetRate = usePlanStore((s) => s.setTargetRate);
  const addTarget = usePlanStore((s) => s.addTarget);
  const removeTarget = usePlanStore((s) => s.removeTarget);
  const selectRecipe = usePlanStore((s) => s.selectRecipe);
  const removeOverride = usePlanStore((s) => s.removeOverride);
  const toggleExternal = usePlanStore((s) => s.toggleExternal);
  const resetAdjustments = usePlanStore((s) => s.resetAdjustments);

  const [tab, setTab] = useState<AnalysisTab>('summary');
  const [collapsed, setCollapsed] = useState<Set<string>>(() => new Set());
  const [visibleColumns, setVisibleColumns] = useState<
    Record<OptionalColumnKey, boolean>
  >(() => ({ ...DEFAULT_VISIBLE_COLUMNS }));
  const [plan, setPlan] = useState<PlanResult | null>(null);
  const [loading, setLoading] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

  const existingItemIds = useMemo(
    () => new Set(targets.map((t) => t.item)),
    [targets],
  );

  const serializedOverrides = useMemo(() => {
    const out: Record<string, ProcessId[]> = {};
    for (const [itemId, rid] of Object.entries(recipeOverrides)) {
      out[itemId] = [{ atomic: rid }];
    }
    return out;
  }, [recipeOverrides]);

  useEffect(() => {
    if (targets.length === 0) {
      setPlan(null);
      setError('请至少添加一个目标产物');
      return;
    }
    let cancelled = false;
    setLoading(true);
    setError(null);
    void postPlan({
      region,
      targets,
      recipe_overrides: serializedOverrides,
      external_inputs: externalInputs,
    })
      .then((res) => {
        if (!cancelled) {
          setPlan(res);
          setLoading(false);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setPlan(null);
          setError(err instanceof Error ? err.message : String(err));
          setLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [region, targets, serializedOverrides, externalInputs]);

  const totalActualBuildings = useMemo(
    () => (plan ? plan.bom.reduce((sum, b) => sum + b.actual_count, 0) : 0),
    [plan],
  );
  const cappedBuildings = useMemo(
    () => (plan ? plan.bom.filter((b) => b.at_or_over_limit) : []),
    [plan],
  );
  const limitedResources = useMemo(
    () => (plan ? plan.resources.filter((r) => r.region_limit !== null) : []),
    [plan],
  );

  const overrideEntries = Object.entries(recipeOverrides);
  const hasAdjustments =
    overrideEntries.length > 0 || externalInputs.length > 0;
  const warnings = plan?.warnings ?? [];
  const hasWarnLevel = warnings.some((w) => w.level === 'warn');
  const tabOptionalCols = TAB_OPTIONAL_COLUMNS[tab];
  const hasCustomCols = tabOptionalCols.some(
    (c) => visibleColumns[c.key] !== DEFAULT_VISIBLE_COLUMNS[c.key],
  );

  const toggleColumn = (key: OptionalColumnKey) => {
    setVisibleColumns((prev) => ({ ...prev, [key]: !prev[key] }));
  };

  const resetTabColumns = () => {
    setVisibleColumns((prev) => {
      const next = { ...prev };
      for (const col of tabOptionalCols) {
        next[col.key] = DEFAULT_VISIBLE_COLUMNS[col.key];
      }
      return next;
    });
  };

  const collapseAll = () => {
    if (!plan) return;
    const keys = new Set<string>();
    const walk = (n: TreeNode, path: string) => {
      if (n.children.length > 0) {
        keys.add(path);
        n.children.forEach((c, i) => walk(c, `${path}.${i}`));
      }
    };
    plan.tree_roots.forEach((r, i) => walk(r, String(i)));
    setCollapsed(keys);
  };

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-card">
      <PageHeader
        backLabel={backLabel}
        onBack={onBack}
        title="配方分析"
        actions={
          <>
            {tab === 'tree' && plan && (
              <>
                <Button
                  size="default"
                  variant="outline"
                  onClick={() => setCollapsed(new Set())}
                >
                  <ChevronsUpDown className="h-3.5 w-3.5" />
                  <span>展开全部</span>
                </Button>
                <Button size="default" variant="outline" onClick={collapseAll}>
                  <ChevronsDownUp className="h-3.5 w-3.5" />
                  <span>收起全部</span>
                </Button>
              </>
            )}

            {tabOptionalCols.length > 0 && (
              <Popover.Root>
                <Popover.Trigger asChild>
                  <Button size="default" variant="outline">
                    <SlidersHorizontal className="h-3.5 w-3.5" />
                    <span>显示列</span>
                  </Button>
                </Popover.Trigger>
                <Popover.Portal>
                  <Popover.Content
                    align="end"
                    sideOffset={6}
                    className={`${Z_LAYER.POPOVER} aic-popover-in w-48 rounded-[2px] border border-foreground/20 bg-card p-1.5 shadow-lg outline-none`}
                  >
                    <div className="mb-1 flex items-center justify-between border-b border-border px-1.5 pb-1 text-3xs text-muted-foreground">
                      <span className="font-medium text-foreground">
                        可选列显示
                      </span>
                      {hasCustomCols && (
                        <button
                          type="button"
                          onClick={resetTabColumns}
                          className="text-3xs text-muted-foreground hover:text-foreground cursor-pointer"
                        >
                          恢复默认
                        </button>
                      )}
                    </div>
                    <div className="space-y-0.5">
                      {tabOptionalCols.map((col) => {
                        const checked = visibleColumns[col.key];
                        return (
                          <button
                            key={col.key}
                            type="button"
                            onClick={() => toggleColumn(col.key)}
                            className="flex h-7 w-full items-center justify-between rounded-[2px] px-2 text-xs text-foreground transition-colors hover:bg-accent cursor-pointer"
                          >
                            <span>{col.label}</span>
                            <span
                              className={`inline-flex h-4 w-4 items-center justify-center rounded-[2px] border ${
                                checked
                                  ? 'border-foreground bg-foreground text-card'
                                  : 'border-border bg-card'
                              }`}
                            >
                              {checked && <Check className="h-3 w-3" />}
                            </span>
                          </button>
                        );
                      })}
                    </div>
                  </Popover.Content>
                </Popover.Portal>
              </Popover.Root>
            )}

            {warnings.length > 0 && (
              <Popover.Root>
                <Popover.Trigger asChild>
                  <button
                    type="button"
                    className={`inline-flex h-7 items-center gap-1.5 rounded-[2px] border px-2.5 text-xs font-medium transition-colors cursor-pointer ${
                      hasWarnLevel
                        ? 'border-amber-700/35 bg-amber-50 text-amber-900 hover:bg-amber-100/80'
                        : 'border-border bg-card text-muted-foreground hover:bg-accent hover:text-foreground'
                    }`}
                  >
                    {hasWarnLevel ? (
                      <AlertTriangle className="h-3.5 w-3.5 shrink-0 text-amber-700" />
                    ) : (
                      <Info className="h-3.5 w-3.5 shrink-0" />
                    )}
                    <span className="font-mono">{warnings.length} 条提示</span>
                  </button>
                </Popover.Trigger>
                <Popover.Portal>
                  <Popover.Content
                    align="end"
                    sideOffset={6}
                    className={`${Z_LAYER.POPOVER} aic-popover-in w-96 rounded-[2px] border border-foreground/20 bg-card p-3 shadow-lg outline-none`}
                  >
                    <div className="mb-2 border-b border-border pb-1.5 text-xs font-semibold text-foreground">
                      求解提示
                    </div>
                    <ul className="max-h-64 space-y-2 overflow-y-auto">
                      {warnings.map((w, idx) => (
                        <li
                          key={idx}
                          className="flex items-start gap-2 text-2xs leading-relaxed text-foreground"
                        >
                          {w.level === 'warn' ? (
                            <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-700" />
                          ) : (
                            <Info className="mt-0.5 h-3.5 w-3.5 shrink-0 text-muted-foreground" />
                          )}
                          <span>{w.message}</span>
                        </li>
                      ))}
                    </ul>
                  </Popover.Content>
                </Popover.Portal>
              </Popover.Root>
            )}
          </>
        }
      >
        <Tabs
          className="shrink-0"
          value={tab}
          onValueChange={(v) => setTab(v as AnalysisTab)}
        >
          <TabsList>
            <TabsTrigger value="summary" className="gap-1.5">
              <span>配方汇总</span>
              {plan && (
                <span className="font-mono text-3xs text-muted-foreground">
                  {plan.recipes.length}
                </span>
              )}
            </TabsTrigger>
            <TabsTrigger value="tree" className="gap-1.5">
              <span>依赖树</span>
              {plan && (
                <span className="font-mono text-3xs text-muted-foreground">
                  {plan.tree_roots.length}
                </span>
              )}
            </TabsTrigger>
            <TabsTrigger value="bom" className="gap-1.5">
              <span>设备清单</span>
              {plan && (
                <span className="font-mono text-3xs text-muted-foreground">
                  {plan.bom.length}
                </span>
              )}
            </TabsTrigger>
            <TabsTrigger value="resources" className="gap-1.5">
              <span>资源与副产</span>
              {plan && (
                <span className="font-mono text-3xs text-muted-foreground">
                  {plan.resources.length}
                </span>
              )}
            </TabsTrigger>
          </TabsList>
        </Tabs>
      </PageHeader>

      {/* 主体两栏：左配置与配额栏 + 右全高数据表 */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        <aside className="flex w-[300px] shrink-0 flex-col border-r border-border bg-card">
          <ScrollArea className="min-h-0 flex-1">
            <div className="divide-y divide-border">
              {/* 1. 地区切换 + 毕业配方一键还原 */}
              <section className="p-3.5">
                <div className="flex items-center gap-2">
                  <div className="grid h-7 flex-1 grid-cols-2 rounded-[2px] border border-border bg-muted p-0.5">
                    {REGION_TABS.map((rt) => {
                      const active = region === rt.id;
                      return (
                        <button
                          key={rt.id}
                          type="button"
                          onClick={() => {
                            setCollapsed(new Set());
                            setRegion(rt.id);
                          }}
                          className={`inline-flex h-full items-center justify-center rounded-[1px] text-xs font-medium transition-colors cursor-pointer ${
                            active
                              ? 'bg-card text-foreground shadow-[inset_0_-2px_0_0_var(--signal)]'
                              : 'text-muted-foreground hover:text-foreground'
                          }`}
                        >
                          {rt.label}
                        </button>
                      );
                    })}
                  </div>
                  <Button
                    size="icon"
                    variant="outline"
                    title="恢复当前地区毕业配方"
                    aria-label="恢复毕业配方"
                    onClick={resetToGraduation}
                  >
                    <RotateCcw className="h-3.5 w-3.5" />
                  </Button>
                </div>
              </section>

              {/* 2. 目标产物列表 + 搜索式添加目标 */}
              <section className="space-y-2.5 p-3.5">
                <div className="flex items-center justify-between">
                  <span className="text-3xs font-semibold text-muted-foreground">
                    目标产物
                  </span>
                  <span className="font-mono text-3xs text-muted-foreground">
                    {targets.length} 项
                  </span>
                </div>

                <div className="space-y-1.5">
                  {targets.map((t, idx) => (
                    <div
                      key={t.item}
                      className="flex h-8 items-center gap-1.5 rounded-[2px] border border-border bg-card px-2"
                    >
                      <img
                        src={itemIconUrl(t.item)}
                        alt=""
                        className="h-4.5 w-4.5 shrink-0 object-contain"
                      />
                      <button
                        type="button"
                        onClick={() => openEntity({ kind: 'item', id: t.item })}
                        className="min-w-0 flex-1 truncate text-left text-xs font-medium text-foreground hover:underline cursor-pointer"
                      >
                        {ITEM_MAP.get(t.item)?.name ?? t.item}
                      </button>
                      <input
                        type="number"
                        min={0.5}
                        step={1}
                        value={t.rate_per_min}
                        onChange={(e) => {
                          const nextRate = Number(e.target.value);
                          if (!Number.isFinite(nextRate) || nextRate <= 0)
                            return;
                          setTargetRate(idx, nextRate);
                        }}
                        aria-label="目标每分钟速率"
                        className="font-mono h-6 w-14 rounded-[2px] border border-border bg-background/60 px-1.5 text-right text-xs text-foreground outline-none focus:border-foreground/50 focus:bg-card"
                      />
                      <span className="font-mono text-3xs text-muted-foreground">
                        /m
                      </span>
                      {targets.length > 1 && (
                        <button
                          type="button"
                          onClick={() => removeTarget(idx)}
                          className="inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-[2px] text-muted-foreground hover:bg-accent hover:text-destructive cursor-pointer"
                          aria-label="移除目标"
                        >
                          <X className="h-3.5 w-3.5" />
                        </button>
                      )}
                    </div>
                  ))}
                </div>

                <TargetPicker
                  existingItemIds={existingItemIds}
                  onAdd={(id) => addTarget(id, 30)}
                />
              </section>

              {/* 3. 能耗与资源配额 */}
              {plan && (
                <section className="space-y-3 p-3.5">
                  <div className="grid grid-cols-2 gap-2">
                    <div className="rounded-[2px] border border-border bg-background/45 px-2.5 py-2">
                      <div className="text-3xs text-muted-foreground">
                        总耗电
                      </div>
                      <div className="font-mono mt-0.5 text-xs font-semibold text-foreground">
                        {plan.power.total_power_usage.toLocaleString()} W
                      </div>
                      <div className="font-mono mt-0.5 text-3xs text-muted-foreground">
                        净需 {plan.power.net_power_required.toLocaleString()} W
                      </div>
                    </div>
                    <div className="rounded-[2px] border border-border bg-background/45 px-2.5 py-2">
                      <div className="text-3xs text-muted-foreground">
                        实建设备
                      </div>
                      <div className="font-mono mt-0.5 text-xs font-semibold text-foreground">
                        {totalActualBuildings} 台
                      </div>
                      <div className="font-mono mt-0.5 text-3xs text-muted-foreground">
                        {plan.bom.length} 类设备
                      </div>
                    </div>
                  </div>

                  {cappedBuildings.length > 0 && (
                    <div className="flex flex-wrap gap-1">
                      {cappedBuildings.map((b) => (
                        <button
                          key={b.building}
                          type="button"
                          onClick={() =>
                            openEntity({ kind: 'building', id: b.building })
                          }
                          className="cursor-pointer"
                        >
                          <Badge
                            variant="destructive"
                            className="hover:border-destructive"
                          >
                            {b.building_name} {b.actual_count}/{b.region_limit}
                          </Badge>
                        </button>
                      ))}
                    </div>
                  )}

                  {limitedResources.length > 0 && (
                    <div className="space-y-2">
                      <div className="text-3xs font-semibold text-muted-foreground">
                        地区资源配额
                      </div>
                      <div className="space-y-1.5">
                        {limitedResources.map((res) => {
                          const pct = res.utilization_pct ?? 0;
                          return (
                            <div
                              key={res.item}
                              className="space-y-1"
                              title={`${res.item_name}：${fmtNum(res.rate_per_min)} / ${fmtNum(res.region_limit ?? 0)} /min`}
                            >
                              <div className="flex items-center justify-between gap-2 text-2xs">
                                <div className="flex min-w-0 items-center gap-1.5">
                                  <img
                                    src={itemIconUrl(res.item)}
                                    alt=""
                                    className="h-4 w-4 shrink-0 object-contain"
                                  />
                                  <button
                                    type="button"
                                    onClick={() =>
                                      openEntity({ kind: 'item', id: res.item })
                                    }
                                    className="truncate text-left text-foreground hover:underline cursor-pointer"
                                  >
                                    {res.item_name}
                                  </button>
                                </div>
                                <span
                                  className={`font-mono shrink-0 text-3xs ${
                                    res.exceeded
                                      ? 'font-semibold text-destructive'
                                      : 'text-muted-foreground'
                                  }`}
                                >
                                  {fmtNum(res.rate_per_min)} /{' '}
                                  {fmtNum(res.region_limit ?? 0)} (
                                  {Math.round(pct)}%)
                                </span>
                              </div>
                              <div className="h-1.5 w-full overflow-hidden rounded-[2px] bg-secondary">
                                <div
                                  className={`h-full transition-all ${
                                    res.exceeded
                                      ? 'bg-destructive'
                                      : pct >= 90
                                        ? 'bg-amber-600'
                                        : 'bg-emerald-600'
                                  }`}
                                  style={{ width: `${Math.min(100, pct)}%` }}
                                />
                              </div>
                            </div>
                          );
                        })}
                      </div>
                    </div>
                  )}
                </section>
              )}

              {/* 4. 自定义调整（工艺覆写 / 外供截断） */}
              {hasAdjustments && (
                <section className="space-y-2 p-3.5">
                  <div className="flex items-center justify-between">
                    <span className="text-3xs font-semibold text-muted-foreground">
                      自定义调整
                    </span>
                    <Button
                      size="sm"
                      variant="ghost"
                      onClick={resetAdjustments}
                    >
                      清空
                    </Button>
                  </div>
                  <div className="space-y-1">
                    {overrideEntries.map(([itemId, rid]) => {
                      const recipeName =
                        RECIPE_INDEX.byId.get(rid)?.name ?? rid;
                      return (
                        <div
                          key={`ov-${itemId}`}
                          className="flex h-6 items-center justify-between gap-1.5 rounded-[2px] border border-border bg-secondary/35 px-2 text-3xs text-foreground"
                        >
                          <div className="flex min-w-0 items-center gap-1 truncate">
                            <button
                              type="button"
                              onClick={() =>
                                openEntity({ kind: 'item', id: itemId })
                              }
                              className="shrink-0 hover:underline cursor-pointer"
                            >
                              {ITEM_MAP.get(itemId)?.name ?? itemId}
                            </button>
                            <span className="shrink-0 text-muted-foreground">
                              →
                            </span>
                            <button
                              type="button"
                              onClick={() =>
                                openEntity({ kind: 'recipe', id: rid })
                              }
                              className="min-w-0 truncate hover:underline cursor-pointer"
                            >
                              {recipeName}
                            </button>
                          </div>
                          <button
                            type="button"
                            onClick={() => removeOverride(itemId)}
                            className="shrink-0 text-muted-foreground hover:text-foreground cursor-pointer"
                            aria-label="取消工艺覆写"
                          >
                            <X className="h-3 w-3" />
                          </button>
                        </div>
                      );
                    })}
                    {externalInputs.map((itemId) => (
                      <div
                        key={`ext-${itemId}`}
                        className="flex h-6 items-center justify-between gap-1.5 rounded-[2px] border border-amber-700/30 bg-amber-50 px-2 text-3xs text-amber-800"
                      >
                        <button
                          type="button"
                          onClick={() =>
                            openEntity({ kind: 'item', id: itemId })
                          }
                          className="min-w-0 truncate text-left hover:underline cursor-pointer"
                        >
                          已有库存 · {ITEM_MAP.get(itemId)?.name ?? itemId}
                        </button>
                        <button
                          type="button"
                          onClick={() => toggleExternal(itemId)}
                          className="shrink-0 hover:text-foreground cursor-pointer"
                          aria-label="取消已有库存"
                        >
                          <X className="h-3 w-3" />
                        </button>
                      </div>
                    ))}
                  </div>
                </section>
              )}
            </div>
          </ScrollArea>
        </aside>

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
            <RecipeAnalysisView
              tab={tab}
              plan={plan}
              collapsed={collapsed}
              visibleColumns={visibleColumns}
              recipeOverrides={recipeOverrides}
              externalInputs={externalInputs}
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
          ) : null}
        </div>
      </div>
    </div>
  );
}
