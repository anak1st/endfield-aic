/**
 * 配方分析求解请求：把当前配置转换为规划请求并维护加载与错误状态。
 */

import { useEffect, useMemo, useState } from 'react';
import { postPlan } from '@/domain/api';
import type { PlanResult, PlanTarget, ProcessId } from '@/domain/planTypes';

interface PlanSolveParams {
  region: string;
  targets: PlanTarget[];
  recipeOverrides: Record<string, string>;
  externalInputs: string[];
}

interface PlanSolveState {
  plan: PlanResult | null;
  loading: boolean;
  error: string | null;
}

/** 把界面层的物品工艺覆写转换为后端使用的过程覆写列表。 */
export function serializeRecipeOverrides(
  recipeOverrides: Record<string, string>,
): Record<string, ProcessId[]> {
  const result: Record<string, ProcessId[]> = {};
  for (const [itemId, recipeId] of Object.entries(recipeOverrides)) {
    result[itemId] = [{ atomic: recipeId }];
  }
  return result;
}

export function usePlanSolve({
  region,
  targets,
  recipeOverrides,
  externalInputs,
}: PlanSolveParams): PlanSolveState {
  const [plan, setPlan] = useState<PlanResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const serializedOverrides = useMemo(
    () => serializeRecipeOverrides(recipeOverrides),
    [recipeOverrides],
  );

  useEffect(() => {
    if (targets.length === 0) {
      setPlan(null);
      setLoading(false);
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
      .then((result) => {
        if (!cancelled) {
          setPlan(result);
          setLoading(false);
        }
      })
      .catch((requestError: unknown) => {
        if (!cancelled) {
          setPlan(null);
          setError(
            requestError instanceof Error
              ? requestError.message
              : String(requestError),
          );
          setLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [region, targets, serializedOverrides, externalInputs]);

  return { plan, loading, error };
}
