/**
 * 配方分析工作台（`/plan`）共享状态：
 * 保存当前地区、目标产速列表、表内配方覆写与外供截断集合，
 * 支持从图鉴或合成树弹窗一键带入目标与已选工艺。
 */

import { create } from 'zustand';
import type { PlanTarget } from '@/domain/planTypes';

export interface PlanPreset {
  id: string;
  label: string;
  region: string;
  targets: PlanTarget[];
}

export const PLAN_PRESETS: PlanPreset[] = [
  {
    id: 'wuling_sc',
    label: '中容武陵电池',
    region: 'wuling',
    targets: [{ item: 'battery_wuling_sc', rate_per_min: 6 }],
  },
  {
    id: 'wuling_hc',
    label: '高容武陵电池',
    region: 'wuling',
    targets: [{ item: 'battery_wuling_hc', rate_per_min: 6 }],
  },
  {
    id: 'bright_cube',
    label: '辉铜亮块',
    region: 'wuling',
    targets: [{ item: 'cuprium_bright_cube', rate_per_min: 60 }],
  },
  {
    id: 'wuling_grad',
    label: '武陵毕业 6 目标',
    region: 'wuling',
    targets: [
      { item: 'cuprium_bright_cube', rate_per_min: 60 },
      { item: 'cupkg_luminarite_component', rate_per_min: 30 },
      { item: 'cupkg_heavy_ic', rate_per_min: 30 },
      { item: 'cuprium_scorched_component', rate_per_min: 6 },
      { item: 'battery_wuling_hc', rate_per_min: 6 },
      { item: 'battery_wuling_sc', rate_per_min: 6 },
    ],
  },
  {
    id: 'valley_lc',
    label: '低容谷地电池',
    region: 'valley_iv',
    targets: [{ item: 'battery_valley_lc', rate_per_min: 12 }],
  },
];

interface PlanStoreState {
  region: string;
  targets: PlanTarget[];
  recipeOverrides: Record<string, string>;
  externalInputs: string[];
  setRegion: (region: string) => void;
  setTargetRate: (index: number, rate: number) => void;
  addTarget: (itemId: string, rate?: number) => void;
  removeTarget: (index: number) => void;
  selectRecipe: (itemId: string, recipeId: string) => void;
  removeOverride: (itemId: string) => void;
  toggleExternal: (itemId: string) => void;
  resetAdjustments: () => void;
  applyPreset: (preset: PlanPreset) => void;
  seedForItem: (
    itemId: string,
    overrides?: Record<string, string>,
    region?: string,
  ) => void;
}

export const usePlanStore = create<PlanStoreState>((set) => ({
  region: 'wuling',
  targets: [{ item: 'battery_wuling_hc', rate_per_min: 6 }],
  recipeOverrides: {},
  externalInputs: [],
  setRegion: (region) => set({ region }),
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
  applyPreset: (preset) =>
    set({
      region: preset.region,
      targets: preset.targets.map((t) => ({ ...t })),
      recipeOverrides: {},
      externalInputs: [],
    }),
  seedForItem: (itemId, overrides, region) =>
    set((s) => ({
      region: region ?? s.region,
      targets: [{ item: itemId, rate_per_min: 30 }],
      recipeOverrides: overrides ? { ...overrides } : {},
      externalInputs: [],
    })),
}));
