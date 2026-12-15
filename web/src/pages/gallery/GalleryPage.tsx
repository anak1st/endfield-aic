/**
 * 素材图鉴全屏页（`/gallery`）：统一页头筛选条 + 左侧素材网格 + 右侧常驻检视面板。
 */

import { Search, X } from 'lucide-react';
import { useMemo } from 'react';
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
  RECIPES,
  RECIPE_INDEX,
} from '@/domain/catalogData';
import {
  filterBuildings,
  filterItems,
  filterRecipes,
  pickActive,
} from '@/domain/gallery';
import { CATEGORY_STYLES } from '@/domain/palette';
import {
  RECIPE_KIND_LABELS,
  RECIPE_KIND_ORDER,
  type RecipeKindKey,
} from '@/domain/recipes';
import type { BuildingCategory, ItemCategory } from '@/domain/types';
import { usePageBack } from '@/shell/usePageBack';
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
import { RecipeCardGrid } from './RecipeCardGrid';

export function GalleryPage() {
  const { backLabel, onBack } = usePageBack();
  const tab = useGalleryStore((s) => s.tab);
  const bldCat = useGalleryStore((s) => s.buildingCat);
  const itemCat = useGalleryStore((s) => s.itemCat);
  const recipeKind = useGalleryStore((s) => s.recipeKind);
  const recipeBuilding = useGalleryStore((s) => s.recipeBuilding);
  const query = useGalleryStore((s) => s.query);
  const selectedBuildingId = useGalleryStore((s) => s.selectedBuildingId);
  const selectedItemId = useGalleryStore((s) => s.selectedItemId);
  const selectedRecipeId = useGalleryStore((s) => s.selectedRecipeId);
  const setTab = useGalleryStore((s) => s.setTab);
  const setBuildingCat = useGalleryStore((s) => s.setBuildingCat);
  const setItemCat = useGalleryStore((s) => s.setItemCat);
  const setRecipeKind = useGalleryStore((s) => s.setRecipeKind);
  const setRecipeBuilding = useGalleryStore((s) => s.setRecipeBuilding);
  const setQuery = useGalleryStore((s) => s.setQuery);
  const setSelectedBuildingId = useGalleryStore((s) => s.setSelectedBuildingId);
  const setSelectedItemId = useGalleryStore((s) => s.setSelectedItemId);
  const setSelectedRecipeId = useGalleryStore((s) => s.setSelectedRecipeId);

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

  const recipeKindOptions = useMemo<SelectOption[]>(
    () => [
      { value: 'all', label: '全部分类' },
      ...RECIPE_KIND_ORDER.map((kind) => ({
        value: kind,
        label: RECIPE_KIND_LABELS[kind],
      })),
    ],
    [],
  );

  const recipeBuildingOptions = useMemo<SelectOption[]>(
    () => [
      { value: 'all', label: '全部设备' },
      ...BUILDINGS.filter((b) => RECIPE_INDEX.byBuilding.has(b.id)).map(
        (b) => ({
          value: b.id,
          label: b.name,
          swatchCss: CATEGORY_STYLES[b.category].accentCss,
        }),
      ),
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
  const filteredRecipes = useMemo(
    () =>
      filterRecipes(
        RECIPES,
        recipeKind,
        recipeBuilding,
        query,
        ITEM_MAP,
        BUILDING_MAP,
      ),
    [recipeKind, recipeBuilding, query],
  );

  const activeBuilding =
    tab === 'buildings'
      ? pickActive(filteredBuildings, selectedBuildingId)
      : null;
  const activeItem =
    tab === 'items' ? pickActive(filteredItems, selectedItemId) : null;
  const activeRecipe =
    tab === 'recipes' ? pickActive(filteredRecipes, selectedRecipeId) : null;

  const filteredCount =
    tab === 'buildings'
      ? filteredBuildings.length
      : tab === 'items'
        ? filteredItems.length
        : filteredRecipes.length;
  const totalCount =
    tab === 'buildings'
      ? BUILDINGS.length
      : tab === 'items'
        ? ITEMS.length
        : RECIPES.length;

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background">
      <PageHeader
        backLabel={backLabel}
        onBack={onBack}
        title="图鉴"
      >
        <Tabs
          className="shrink-0"
          value={tab}
          onValueChange={(value) => setTab(value as GalleryTab)}
        >
          <TabsList>
            <TabsTrigger value="buildings">建筑</TabsTrigger>
            <TabsTrigger value="items">物品</TabsTrigger>
            <TabsTrigger value="recipes">配方</TabsTrigger>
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
        ) : tab === 'items' ? (
          <Select
            value={itemCat}
            options={itemCategoryOptions}
            onValueChange={(value) =>
              setItemCat(value as 'all' | ItemCategory)
            }
          />
        ) : (
          <>
            <Select
              value={recipeKind}
              options={recipeKindOptions}
              onValueChange={(value) =>
                setRecipeKind(value as 'all' | RecipeKindKey)
              }
            />
            <Select
              value={recipeBuilding}
              options={recipeBuildingOptions}
              onValueChange={setRecipeBuilding}
            />
          </>
        )}

        <div className="relative ml-auto flex items-center">
          <Search className="pointer-events-none absolute left-2 h-3.5 w-3.5 text-muted-foreground" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={
              tab === 'recipes'
                ? '筛选配方、物品或设备...'
                : '筛选中文名或 ID...'
            }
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
            ) : tab === 'items' ? (
              <ItemCardGrid
                items={filteredItems}
                selectedId={activeItem?.id ?? null}
                onSelect={(item) => setSelectedItemId(item.id)}
              />
            ) : (
              <RecipeCardGrid
                recipes={filteredRecipes}
                itemMap={ITEM_MAP}
                buildingMap={BUILDING_MAP}
                selectedId={activeRecipe?.id ?? null}
                onSelect={(recipe) => setSelectedRecipeId(recipe.id)}
              />
            )}
          </div>
        </ScrollArea>

        <SidePanel
          contentKey={
            activeRecipe?.id ??
            activeItem?.id ??
            activeBuilding?.id ??
            `empty:${tab}`
          }
        >
          <AssetDetailDrawer
            tab={tab}
            filteredCount={filteredCount}
            totalCount={totalCount}
            building={activeBuilding}
            item={activeItem}
            recipe={activeRecipe}
            recipeIndex={RECIPE_INDEX}
            itemMap={ITEM_MAP}
            buildingMap={BUILDING_MAP}
            onClearSelection={() => {
              if (tab === 'buildings') setSelectedBuildingId(null);
              else if (tab === 'items') setSelectedItemId(null);
              else setSelectedRecipeId(null);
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
