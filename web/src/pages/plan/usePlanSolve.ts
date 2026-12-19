/**
 * 配方分析求解请求：对频繁输入去抖、用 `AbortController` 取消在途旧请求，
 * 并将结果与生成该结果时的配置快照绑定，防止旧结果与新配置混搭渲染。
 */

import { useEffect, useMemo, useRef, useState } from 'react';
import { postPlan } from '@/services/http/plan';
import type { PlanResult, PlanTarget, ProcessId } from '@/domain/model/plan';

/** 连续编辑目标速率或配置时的去抖延迟（毫秒）。 */
const SOLVE_DEBOUNCE_MS = 180;

interface PlanSolveParams {
  region: string;
  targets: PlanTarget[];
  recipeOverrides: Record<string, string>;
  externalInputs: string[];
}

interface SolvedSnapshot {
  key: string;
  plan: PlanResult;
  recipeOverrides: Record<string, string>;
  externalInputs: string[];
}

interface PlanSolveState {
  plan: PlanResult | null;
  /** 生成当前 `plan` 时对应的配方覆写快照（始终与 `plan` 一致）。 */
  solvedOverrides: Record<string, string>;
  /** 生成当前 `plan` 时对应的外供列表快照（始终与 `plan` 一致）。 */
  solvedExternalInputs: string[];
  /** 当前展示结果是否落后于最新编辑配置（正在去抖或求解中）。 */
  isStale: boolean;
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
  const [solved, setSolved] = useState<SolvedSnapshot | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const hasSolvedOnceRef = useRef(false);

  const serializedOverrides = useMemo(
    () => serializeRecipeOverrides(recipeOverrides),
    [recipeOverrides],
  );

  const requestKey = useMemo(
    () =>
      JSON.stringify({
        region,
        targets,
        recipe_overrides: serializedOverrides,
        external_inputs: externalInputs,
      }),
    [region, targets, serializedOverrides, externalInputs],
  );

  useEffect(() => {
    if (targets.length === 0) {
      setSolved(null);
      setLoading(false);
      setError('请至少添加一个目标产物');
      return;
    }

    const controller = new AbortController();
    const overridesSnapshot = { ...recipeOverrides };
    const externalSnapshot = [...externalInputs];
    setLoading(true);
    setError(null);

    const delayMs = hasSolvedOnceRef.current ? SOLVE_DEBOUNCE_MS : 0;
    const timer = setTimeout(() => {
      void postPlan(
        {
          region,
          targets,
          recipe_overrides: serializedOverrides,
          external_inputs: externalSnapshot,
        },
        controller.signal,
      )
        .then((result) => {
          if (controller.signal.aborted) return;
          hasSolvedOnceRef.current = true;
          setSolved({
            key: requestKey,
            plan: result,
            recipeOverrides: overridesSnapshot,
            externalInputs: externalSnapshot,
          });
          setLoading(false);
        })
        .catch((requestError: unknown) => {
          if (controller.signal.aborted) return;
          setSolved(null);
          setError(
            requestError instanceof Error
              ? requestError.message
              : String(requestError),
          );
          setLoading(false);
        });
    }, delayMs);

    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [
    requestKey,
    region,
    targets,
    serializedOverrides,
    recipeOverrides,
    externalInputs,
  ]);

  const isStale = solved !== null && solved.key !== requestKey;
  return {
    plan: solved?.plan ?? null,
    solvedOverrides: solved?.recipeOverrides ?? recipeOverrides,
    solvedExternalInputs: solved?.externalInputs ?? externalInputs,
    isStale,
    loading,
    error,
  };
}
