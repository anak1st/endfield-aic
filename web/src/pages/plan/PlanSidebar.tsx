/**
 * 配方分析左侧配置栏：地区切换、目标产物、能耗设备摘要、资源配额与自定义调整。
 */

import { RotateCcw, X } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import { ITEM_MAP, RECIPE_INDEX, REGIONS } from '@/domain/catalog/data';
import type { PlanResult } from '@/domain/model/plan';
import { openEntity } from '@/store/entityNavStore';
import { usePlanStore } from '@/store/planStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { formatQuantity } from './analysis/format';
import { TargetPicker } from './TargetPicker';

const MIN_TARGET_RATE = 0.5;
const MAX_TARGET_RATE = 1_000_000;

/** 允许自由清空并重输的目标产速草稿输入框；失焦或回车时校验并提交，非法值回滚至原速率。 */
function TargetRateInput({
  rate,
  onCommit,
}: {
  rate: number;
  onCommit: (nextRate: number) => void;
}) {
  const [draft, setDraft] = useState(() => String(rate));

  useEffect(() => {
    setDraft(String(rate));
  }, [rate]);

  const commit = () => {
    const trimmed = draft.trim();
    const parsed = Number(trimmed);
    if (
      trimmed === '' ||
      !Number.isFinite(parsed) ||
      parsed < MIN_TARGET_RATE ||
      parsed > MAX_TARGET_RATE
    ) {
      setDraft(String(rate));
      return;
    }
    setDraft(String(parsed));
    if (parsed !== rate) {
      onCommit(parsed);
    }
  };

  return (
    <input
      type="text"
      inputMode="decimal"
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === 'Enter') {
          e.currentTarget.blur();
        } else if (e.key === 'Escape') {
          setDraft(String(rate));
          e.currentTarget.blur();
        }
      }}
      aria-label="目标每分钟速率"
      className="font-mono h-6 w-14 rounded-[2px] border border-border bg-background/60 px-1.5 text-left text-xs text-foreground outline-none focus:border-foreground/50 focus:bg-card"
    />
  );
}

interface PlanSidebarProps {
  plan: PlanResult | null;
  /** 切换地区后通知页面重置依赖树展开状态。 */
  onRegionChanged: () => void;
}

export function PlanSidebar({ plan, onRegionChanged }: PlanSidebarProps) {
  const region = usePlanStore((state) => state.region);
  const targets = usePlanStore((state) => state.targets);
  const recipeOverrides = usePlanStore((state) => state.recipeOverrides);
  const externalInputs = usePlanStore((state) => state.externalInputs);
  const setRegion = usePlanStore((state) => state.setRegion);
  const resetToGraduation = usePlanStore((state) => state.resetToGraduation);
  const setTargetRate = usePlanStore((state) => state.setTargetRate);
  const addTarget = usePlanStore((state) => state.addTarget);
  const removeTarget = usePlanStore((state) => state.removeTarget);
  const removeOverride = usePlanStore((state) => state.removeOverride);
  const toggleExternal = usePlanStore((state) => state.toggleExternal);
  const resetAdjustments = usePlanStore((state) => state.resetAdjustments);

  const existingItemIds = useMemo(
    () => new Set(targets.map((target) => target.item)),
    [targets],
  );
  const totalActualBuildings = useMemo(
    () => (plan ? plan.bom.reduce((sum, entry) => sum + entry.actual_count, 0) : 0),
    [plan],
  );
  const cappedBuildings = useMemo(
    () => (plan ? plan.bom.filter((entry) => entry.at_or_over_limit) : []),
    [plan],
  );
  const limitedResources = useMemo(
    () => (plan ? plan.resources.filter((resource) => resource.region_limit !== null) : []),
    [plan],
  );
  const overrideEntries = Object.entries(recipeOverrides);
  const hasAdjustments = overrideEntries.length > 0 || externalInputs.length > 0;

  return (
    <aside className="flex w-[300px] shrink-0 flex-col border-r border-border bg-card">
      <ScrollArea className="min-h-0 flex-1">
        <div className="divide-y divide-border">
          {/* 1. 地区切换 + 毕业配方一键还原 */}
          <section className="p-3.5">
            <div className="flex items-center gap-2">
              <div className="grid h-7 flex-1 grid-cols-2 rounded-[2px] border border-border bg-muted p-0.5">
                {REGIONS.map((regionDef) => {
                  const active = region === regionDef.id;
                  return (
                    <button
                      key={regionDef.id}
                      type="button"
                      aria-pressed={active}
                      onClick={() => {
                        onRegionChanged();
                        setRegion(regionDef.id);
                      }}
                      className={`inline-flex h-full items-center justify-center rounded-[2px] text-xs font-medium transition-colors cursor-pointer ${
                        active
                          ? 'bg-card text-foreground shadow-[inset_0_-2px_0_0_var(--signal)]'
                          : 'text-muted-foreground hover:text-foreground'
                      }`}
                    >
                      {regionDef.name}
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
            <div className="text-3xs font-semibold text-muted-foreground">
              目标产物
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
                  <TargetRateInput
                    rate={t.rate_per_min}
                    onCommit={(nextRate) => setTargetRate(idx, nextRate)}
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
                    总功率
                  </div>
                  <div className="font-mono mt-0.5 text-xs font-semibold text-foreground">
                    {plan.power.total_power_usage.toLocaleString()}
                  </div>
                  <div className="font-mono mt-0.5 text-3xs text-muted-foreground">
                    净功率 {plan.power.net_power_required.toLocaleString()}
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
                      title={`${res.item_name}：${formatQuantity(res.rate_per_min)} / ${formatQuantity(res.region_limit ?? 0)} /min`}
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
                              {formatQuantity(res.rate_per_min)} /{' '}
                              {formatQuantity(res.region_limit ?? 0)} (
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
  );
}
