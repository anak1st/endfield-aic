/**
 * 素材图鉴主视图：页内筛选条 + 左侧素材网格 + 右侧可收起检视面板。
 */

import { ArrowLeft, Search, X } from 'lucide-react';
import { useMemo } from 'react';
import { useNavigate } from 'react-router';
import { GAME_PATH } from '@/shell/routes';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { Select, type SelectOption } from '@/ui/Select';
import { SidePanel } from '@/ui/SidePanel';
import { Tabs, TabsList, TabsTrigger } from '@/ui/Tabs';
import { ToolbarDivider } from '@/ui/ToolbarDivider';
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
import { openEntity } from '@/store/entityNavStore';
import { type GalleryTab, useWorkspaceStore } from '@/store/workspaceStore';
import { AssetDetailDrawer } from './AssetDetailDrawer';
import { BuildingCardGrid } from './BuildingCardGrid';
import { ItemCardGrid } from './ItemCardGrid';

export function GalleryPage() {
  const navigate = useNavigate();
  const tab = useWorkspaceStore((s) => s.galleryTab);
  const bldCat = useWorkspaceStore((s) => s.galleryBuildingCat);
  const itemCat = useWorkspaceStore((s) => s.galleryItemCat);
  const query = useWorkspaceStore((s) => s.galleryQuery);
  const selectedBuildingId = useWorkspaceStore(
    (s) => s.gallerySelectedBuildingId,
  );
  const selectedItemId = useWorkspaceStore((s) => s.gallerySelectedItemId);
  const setGalleryTab = useWorkspaceStore((s) => s.setGalleryTab);
  const setGalleryBuildingCat = useWorkspaceStore(
    (s) => s.setGalleryBuildingCat,
  );
  const setGalleryItemCat = useWorkspaceStore((s) => s.setGalleryItemCat);
  const setGalleryQuery = useWorkspaceStore((s) => s.setGalleryQuery);
  const setSelectedBuildingId = useWorkspaceStore(
    (s) => s.setGallerySelectedBuildingId,
  );
  const setSelectedItemId = useWorkspaceStore(
    (s) => s.setGallerySelectedItemId,
  );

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
    tab === 'buildings' ? pickActive(filteredBuildings, selectedBuildingId) : null;
  const activeItem =
    tab === 'items' ? pickActive(filteredItems, selectedItemId) : null;

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background">
      <div className="flex h-12 shrink-0 items-center gap-2 border-b border-border bg-card px-4">
        <Button
          size="sm"
          variant="ghost"
          onClick={() => navigate(GAME_PATH)}
          title="返回游戏 (ESC)"
        >
          <ArrowLeft className="h-3.5 w-3.5" />
          <span>返回游戏</span>
        </Button>

        <ToolbarDivider />

        <h1 className="shrink-0 text-sm font-semibold text-foreground">图鉴</h1>

        <ToolbarDivider />

        <Tabs
          className="shrink-0"
          value={tab}
          onValueChange={(value) => setGalleryTab(value as GalleryTab)}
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

        <ToolbarDivider />

        {tab === 'buildings' ? (
          <Select
            value={bldCat}
            options={buildingCategoryOptions}
            onValueChange={(value) =>
              setGalleryBuildingCat(value as 'all' | BuildingCategory)
            }
          />
        ) : (
          <Select
            value={itemCat}
            options={itemCategoryOptions}
            onValueChange={(value) =>
              setGalleryItemCat(value as 'all' | ItemCategory)
            }
          />
        )}

        <div className="relative ml-auto flex items-center">
          <Search className="pointer-events-none absolute left-2 h-3.5 w-3.5 text-muted-foreground" />
          <input
            type="text"
            value={query}
            onChange={(e) => setGalleryQuery(e.target.value)}
            placeholder="筛选中文名或 ID..."
            className="h-7 w-44 rounded-[2px] border border-border bg-background pl-7 pr-6 text-xs text-foreground outline-none focus:border-foreground/50 lg:w-52"
          />
          {query && (
            <button
              type="button"
              onClick={() => setGalleryQuery('')}
              className="absolute right-1.5 text-muted-foreground hover:text-foreground cursor-pointer"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </div>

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

        <SidePanel contentKey={activeItem?.id ?? activeBuilding?.id ?? 'none'}>
          <AssetDetailDrawer
            building={activeBuilding}
            item={activeItem}
            recipeIndex={RECIPE_INDEX}
            itemMap={ITEM_MAP}
            buildingMap={BUILDING_MAP}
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
