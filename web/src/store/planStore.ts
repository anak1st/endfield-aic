/**
 * 配方分析工作台（`/plan`）共享状态：
 * 保存当前地区、目标产速列表、工艺覆写与外供截断集合；
 * 切换地区时自动跟随该地区的毕业配方，也支持从图鉴或合成树带入单个目标。
 */

import { create } from 'zustand';
import type { PlanTarget } from '@/domain/model/plan';

/** 各地区默认毕业配置。 */
export const GRADUATION_PRESETS: Record<string, PlanTarget[]> = {
  wuling: [
    { item: 'cuprium_bright_cube', rate_per_min: 60 },
    { item: 'cupkg_luminarite_component', rate_per_min: 30 },
    { item: 'cupkg_heavy_ic', rate_per_min: 30 },
    { item: 'cuprium_scorched_component', rate_per_min: 6 },
    { item: 'battery_wuling_hc', rate_per_min: 6 },
    { item: 'battery_wuling_sc', rate_per_min: 6 },
  ],
  valley_iv: [
    { item: 'battery_valley_hc', rate_per_min: 18 },
    { item: 'citrome_canned_a', rate_per_min: 18 },
    { item: 'citrome_canned', rate_per_min: 24 },
  ],
};

function cloneGraduation(region: string): PlanTarget[] {
  const preset = GRADUATION_PRESETS[region] ?? GRADUATION_PRESETS.wuling!;
  return preset.map((t) => ({ ...t }));
}

interface PlanStoreState {
  region: string;
  targets: PlanTarget[];
  recipeOverrides: Record<string, string>;
  externalInputs: string[];
  setRegion: (region: string) => void;
  resetToGraduation: () => void;
  setTargetRate: (index: number, rate: number) => void;
  addTarget: (itemId: string, rate?: number) => void;
  removeTarget: (index: number) => void;
  selectRecipe: (itemId: string, recipeId: string) => void;
  removeOverride: (itemId: string) => void;
  toggleExternal: (itemId: string) => void;
  resetAdjustments: () => void;
  seedForItem: (
    itemId: string,
    overrides?: Record<string, string>,
    region?: string,
  ) => void;
}

export const usePlanStore = create<PlanStoreState>((set) => ({
  region: 'wuling',
  targets: cloneGraduation('wuling'),
  recipeOverrides: {},
  externalInputs: [],
  setRegion: (region) =>
    set({
      region,
      targets: cloneGraduation(region),
      recipeOverrides: {},
      externalInputs: [],
    }),
  resetToGraduation: () =>
    set((s) => ({
      targets: cloneGraduation(s.region),
      recipeOverrides: {},
      externalInputs: [],
    })),
  setTargetRate: (index, rate) =>
    set((s) => ({
      targets: s.targets.map((t, i) =>
        i === index ? { ...t, rate_per_min: rate } : t,
      ),
    })),
  addTarget: (itemId, rate = 30) =>
    set((s) =>
      s.targets.some((t) => t.item === itemId)
        ? s
        : { targets: [...s.targets, { item: itemId, rate_per_min: rate }] },
    ),
  removeTarget: (index) =>
    set((s) =>
      s.targets.length <= 1
        ? s
        : { targets: s.targets.filter((_, i) => i !== index) },
    ),
  selectRecipe: (itemId, recipeId) =>
    set((s) => ({
      recipeOverrides: { ...s.recipeOverrides, [itemId]: recipeId },
      // 选择具体配方时自动取消该物品的「已有库存」标记
      externalInputs: s.externalInputs.filter((id) => id !== itemId),
    })),
  removeOverride: (itemId) =>
    set((s) => {
      const next = { ...s.recipeOverrides };
      delete next[itemId];
      return { recipeOverrides: next };
    }),
  toggleExternal: (itemId) =>
    set((s) => ({
      externalInputs: s.externalInputs.includes(itemId)
        ? s.externalInputs.filter((id) => id !== itemId)
        : [...s.externalInputs, itemId],
    })),
  resetAdjustments: () => set({ recipeOverrides: {}, externalInputs: [] }),
  seedForItem: (itemId, overrides, region) =>
    set((s) => ({
      region: region ?? s.region,
      targets: [{ item: itemId, rate_per_min: 30 }],
      recipeOverrides: overrides ? { ...overrides } : {},
      externalInputs: [],
    })),
}));
