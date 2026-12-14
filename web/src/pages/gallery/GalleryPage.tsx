/**
 * 素材图鉴全屏页（`/gallery`）：统一页头筛选条 + 左侧素材网格 + 右侧常驻检视面板。
 */

import { Search, X } from 'lucide-react';
import { useMemo } from 'react';
import { useNavigate } from 'react-router';
import {
  BUILDING_CATEGORY_ORDER,
  ITEM_CATEGORY_LABELS,
  ITEM_CATEGORY_ORDER,
} from '@/domain/catalog';
import {
  BUILDINGS,
  BUILDING_MAP,
  ITEM_MAP,
  ITEMS,
  RECIPE_INDEX,
} from '@/domain/catalogData';
import { filterBuildings, filterItems, pickActive } from '@/domain/gallery';
import { CATEGORY_STYLES } from '@/domain/palette';
import type { BuildingCategory, ItemCategory } from '@/domain/types';
import { GAME_PATH } from '@/shell/routes';
import { openEntity } from '@/store/entityNavStore';
import { type GalleryTab, useGalleryStore } from '@/store/galleryStore';
import { PageHeader } from '@/ui/PageHeader';
import { ScrollArea } from '@/ui/ScrollArea';
import { Select, type SelectOption } from '@/ui/Select';
import { SidePanel } from '@/ui/SidePanel';
import { Tabs, TabsList, TabsTrigger } from '@/ui/Tabs';
import { AssetDetailDrawer } from './AssetDetailDrawer';
import { BuildingCardGrid } from './BuildingCardGrid';
import { ItemCardGrid } from './ItemCardGrid';

export function GalleryPage() {
  const navigate = useNavigate();
  const tab = useGalleryStore((s) => s.tab);
  const bldCat = useGalleryStore((s) => s.buildingCat);
  const itemCat = useGalleryStore((s) => s.itemCat);
  const query = useGalleryStore((s) => s.query);
  const selectedBuildingId = useGalleryStore((s) => s.selectedBuildingId);
  const selectedItemId = useGalleryStore((s) => s.selectedItemId);
  const setTab = useGalleryStore((s) => s.setTab);
  const setBuildingCat = useGalleryStore((s) => s.setBuildingCat);
  const setItemCat = useGalleryStore((s) => s.setItemCat);
  const setQuery = useGalleryStore((s) => s.setQuery);
  const setSelectedBuildingId = useGalleryStore((s) => s.setSelectedBuildingId);
  const setSelectedItemId = useGalleryStore((s) => s.setSelectedItemId);

  const buildingCategoryOptions = useMemo<SelectOption[]>(
    () => [
      { value: 'all', label: '全部分类' },
      ...BUILDING_CATEGORY_ORDER.map((cat) => ({
        value: cat,
        label: CATEGORY_STYLES[cat].label,
        swatchCss: CATEGORY_STYLES[cat].accentCss,
      })),
    ],
    [],
  );

  const itemCategoryOptions = useMemo<SelectOption[]>(
    () => [
      { value: 'all', label: '全部分类' },
      ...ITEM_CATEGORY_ORDER.map((cat) => ({
        value: cat,
        label: ITEM_CATEGORY_LABELS[cat],
      })),
    ],
    [],
  );

  const filteredBuildings = useMemo(
    () => filterBuildings(BUILDINGS, bldCat, query),
    [bldCat, query],
  );
  const filteredItems = useMemo(
    () => filterItems(ITEMS, itemCat, query),
    [itemCat, query],
  );

  const activeBuilding =
    tab === 'buildings'
      ? pickActive(filteredBuildings, selectedBuildingId)
      : null;
  const activeItem =
    tab === 'items' ? pickActive(filteredItems, selectedItemId) : null;

  const filteredCount =
    tab === 'buildings' ? filteredBuildings.length : filteredItems.length;
  const totalCount = tab === 'buildings' ? BUILDINGS.length : ITEMS.length;

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background">
      <PageHeader
        backLabel="返回游戏"
        onBack={() => navigate(GAME_PATH)}
        title="图鉴"
      >
        <Tabs
          className="shrink-0"
          value={tab}
          onValueChange={(value) => setTab(value as GalleryTab)}
        >
          <TabsList>
            <TabsTrigger value="buildings" className="gap-2">
              <span>建筑</span>
              <span className="font-mono text-xs text-muted-foreground">
                {BUILDINGS.length}
              </span>
            </TabsTrigger>
            <TabsTrigger value="items" className="gap-2">
              <span>物品</span>
              <span className="font-mono text-xs text-muted-foreground">
                {ITEMS.length}
              </span>
            </TabsTrigger>
          </TabsList>
        </Tabs>

        {tab === 'buildings' ? (
          <Select
            value={bldCat}
            options={buildingCategoryOptions}
            onValueChange={(value) =>
              setBuildingCat(value as 'all' | BuildingCategory)
            }
          />
        ) : (
          <Select
            value={itemCat}
            options={itemCategoryOptions}
            onValueChange={(value) =>
              setItemCat(value as 'all' | ItemCategory)
            }
          />
        )}

        <div className="relative ml-auto flex items-center">
          <Search className="pointer-events-none absolute left-2 h-3.5 w-3.5 text-muted-foreground" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="筛选中文名或 ID..."
            aria-label="筛选素材"
            className="h-7 w-44 rounded-[2px] border border-border bg-background pl-7 pr-6 text-xs text-foreground outline-none focus:border-foreground/50 lg:w-52"
          />
          {query && (
            <button
              type="button"
              aria-label="清空筛选关键词"
              title="清空筛选"
              onClick={() => setQuery('')}
              className="absolute right-1.5 text-muted-foreground hover:text-foreground cursor-pointer"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </PageHeader>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <ScrollArea className="flex-1">
          <div key={tab} className="aic-fade-swap p-4">
            {tab === 'buildings' ? (
              <BuildingCardGrid
                buildings={filteredBuildings}
                selectedId={activeBuilding?.id ?? null}
                onSelect={(building) => setSelectedBuildingId(building.id)}
              />
            ) : (
              <ItemCardGrid
                items={filteredItems}
                selectedId={activeItem?.id ?? null}
                onSelect={(item) => setSelectedItemId(item.id)}
              />
            )}
          </div>
        </ScrollArea>

        <SidePanel
          contentKey={activeItem?.id ?? activeBuilding?.id ?? `empty:${tab}`}
        >
          <AssetDetailDrawer
            tab={tab}
            filteredCount={filteredCount}
            totalCount={totalCount}
            building={activeBuilding}
            item={activeItem}
            recipeIndex={RECIPE_INDEX}
            itemMap={ITEM_MAP}
            buildingMap={BUILDING_MAP}
            onClearSelection={() => {
              if (tab === 'buildings') setSelectedBuildingId(null);
              else setSelectedItemId(null);
            }}
            onPickItem={(itemId) => openEntity({ kind: 'item', id: itemId })}
            onOpenRecipe={(recipeId) =>
              openEntity({ kind: 'recipe', id: recipeId })
            }
            onOpenBuilding={(buildingId) =>
              openEntity({ kind: 'building', id: buildingId })
            }
          />
        </SidePanel>
      </div>
    </div>
  );
}
