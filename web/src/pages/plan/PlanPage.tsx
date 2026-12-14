/**
 * 配方分析全屏页（`/plan`）：
 *
 * - 统一 `PageHeader`（左上角固定返回游戏锚点），全页纯白底（`bg-card`）；
 * - 顶部一行预设与地区切换，所有按钮/下拉/输入框严格统一 `h-7` 对齐；
 * - 第二行多目标速率配置，下方承接 `RecipeAnalysisView` 四张交互分析表。
 */

import { Plus, X } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { useNavigate } from 'react-router';
import { postPlan } from '@/domain/api';
import { itemIconUrl } from '@/domain/catalog';
import { ITEM_MAP, ITEMS, RECIPE_INDEX } from '@/domain/catalogData';
import type { PlanResult, ProcessId } from '@/domain/planTypes';
import { GAME_PATH } from '@/shell/routes';
import { PLAN_PRESETS, usePlanStore } from '@/store/planStore';
import { Button } from '@/ui/Button';
import { PageHeader } from '@/ui/PageHeader';
import { Select, type SelectOption } from '@/ui/Select';
import { RecipeAnalysisView } from './RecipeAnalysisView';

export function PlanPage() {
  const navigate = useNavigate();
  const region = usePlanStore((s) => s.region);
  const targets = usePlanStore((s) => s.targets);
  const recipeOverrides = usePlanStore((s) => s.recipeOverrides);
  const externalInputs = usePlanStore((s) => s.externalInputs);
  const setRegion = usePlanStore((s) => s.setRegion);
  const setTargetRate = usePlanStore((s) => s.setTargetRate);
  const addTarget = usePlanStore((s) => s.addTarget);
  const removeTarget = usePlanStore((s) => s.removeTarget);
  const selectRecipe = usePlanStore((s) => s.selectRecipe);
  const removeOverride = usePlanStore((s) => s.removeOverride);
  const toggleExternal = usePlanStore((s) => s.toggleExternal);
  const resetAdjustments = usePlanStore((s) => s.resetAdjustments);
  const applyPreset = usePlanStore((s) => s.applyPreset);

  const [addItemId, setAddItemId] = useState<string>('cuprium_bright_cube');
  const [plan, setPlan] = useState<PlanResult | null>(null);
  const [loading, setLoading] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

  const craftableOptions = useMemo<SelectOption[]>(
    () =>
      ITEMS.filter(
        (it) => (RECIPE_INDEX.producing.get(it.id)?.length ?? 0) > 0,
      ).map((it) => ({
        value: it.id,
        label: it.name,
      })),
    [],
  );

  const regionOptions: SelectOption[] = [
    { value: 'wuling', label: '武陵' },
    { value: 'valley_iv', label: '四号谷地' },
  ];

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

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-card">
      <PageHeader
        backLabel="返回游戏"
        onBack={() => navigate(GAME_PATH)}
        title="配方分析"
        subtitle={`${targets.length} 目标`}
      >
        <Select
          value={region}
          options={regionOptions}
          onValueChange={setRegion}
        />

        <div className="ml-auto flex flex-wrap items-center gap-1.5">
          {PLAN_PRESETS.map((preset) => (
            <Button
              key={preset.id}
              size="default"
              variant="outline"
              onClick={() => applyPreset(preset)}
            >
              {preset.label}
            </Button>
          ))}
        </div>
      </PageHeader>

      {/* 目标产速配置栏：所有目标条、下拉框与添加按钮统一严格 h-7 对齐 */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border bg-card px-4 py-2">
        <div className="flex flex-wrap items-center gap-2">
          {targets.map((t, idx) => (
            <div
              key={t.item}
              className="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-border bg-card px-2 text-xs"
            >
              <img
                src={itemIconUrl(t.item)}
                alt=""
                className="h-4 w-4 shrink-0 object-contain"
              />
              <span className="max-w-32 truncate font-medium text-foreground">
                {ITEM_MAP.get(t.item)?.name ?? t.item}
              </span>
              <input
                type="number"
                min={0.5}
                step={1}
                value={t.rate_per_min}
                onChange={(e) => {
                  const nextRate = Number(e.target.value);
                  if (!Number.isFinite(nextRate) || nextRate <= 0) return;
                  setTargetRate(idx, nextRate);
                }}
                aria-label="目标每分钟速率"
                className="font-mono h-full w-14 border-x border-border bg-background/50 px-1.5 text-right text-xs text-foreground outline-none focus:bg-card"
              />
              <span className="font-mono text-3xs text-muted-foreground">
                /m
              </span>
              {targets.length > 1 && (
                <button
                  type="button"
                  onClick={() => removeTarget(idx)}
                  className="inline-flex h-5 w-5 items-center justify-center rounded-[2px] text-muted-foreground hover:bg-accent hover:text-destructive cursor-pointer"
                  aria-label="移除目标"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              )}
            </div>
          ))}
        </div>

        <div className="flex shrink-0 items-center gap-2">
          <Select
            value={addItemId}
            options={craftableOptions}
            onValueChange={setAddItemId}
            className="w-40"
          />
          <Button
            size="default"
            variant="outline"
            onClick={() => addTarget(addItemId, 30)}
          >
            <Plus className="h-3.5 w-3.5" />
            <span>添加目标</span>
          </Button>
        </div>
      </div>

      {/* 主分析表格区 */}
      <div className="min-h-0 flex-1 overflow-hidden bg-card">
        {loading && !plan ? (
          <div className="flex h-full items-center justify-center bg-card font-mono text-xs text-muted-foreground">
            SOLVING PLAN...
          </div>
        ) : error ? (
          <div className="flex h-full flex-col items-center justify-center gap-2 bg-card px-6 text-center">
            <p className="text-xs font-medium text-destructive">
              规划计算失败：{error}
            </p>
            <p className="text-3xs text-muted-foreground">
              提示：武陵专属产物需将顶部地区切为「武陵」。
            </p>
          </div>
        ) : plan ? (
          <RecipeAnalysisView
            plan={plan}
            recipeOverrides={recipeOverrides}
            externalInputs={externalInputs}
            onSelectRecipe={selectRecipe}
            onRemoveOverride={removeOverride}
            onToggleExternal={toggleExternal}
            onResetAllAdjustments={resetAdjustments}
          />
        ) : null}
      </div>
    </div>
  );
}
