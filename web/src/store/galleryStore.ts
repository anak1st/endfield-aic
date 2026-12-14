/**
 * 素材图鉴视图状态：当前子页、分类筛选、搜索词与当前选中项。
 *
 * 默认不自动选中任何条目（值为 `null`），侧边栏处于待机空态。
 */

import { create } from 'zustand';
import type { BuildingCategory, ItemCategory } from '@/domain/types';

/** 图鉴子页标识。 */
export type GalleryTab = 'buildings' | 'items';

interface GalleryState {
  tab: GalleryTab;
  buildingCat: 'all' | BuildingCategory;
  itemCat: 'all' | ItemCategory;
  query: string;
  selectedBuildingId: string | null;
  selectedItemId: string | null;

  setTab: (tab: GalleryTab) => void;
  setBuildingCat: (cat: 'all' | BuildingCategory) => void;
  setItemCat: (cat: 'all' | ItemCategory) => void;
  setQuery: (query: string) => void;
  setSelectedBuildingId: (id: string | null) => void;
  setSelectedItemId: (id: string | null) => void;
}

export const useGalleryStore = create<GalleryState>((set) => ({
  tab: 'buildings',
  buildingCat: 'all',
  itemCat: 'all',
  query: '',
  selectedBuildingId: null,
  selectedItemId: null,

  setTab: (tab) =>
    set({
      tab,
      selectedBuildingId: null,
      selectedItemId: null,
    }),
  setBuildingCat: (buildingCat) => set({ buildingCat }),
  setItemCat: (itemCat) => set({ itemCat }),
  setQuery: (query) => set({ query }),
  setSelectedBuildingId: (selectedBuildingId) => set({ selectedBuildingId }),
  setSelectedItemId: (selectedItemId) => set({ selectedItemId }),
}));
