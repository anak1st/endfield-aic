/**
 * 素材图鉴主视图：左侧素材网格 + 右侧可收起检视面板。
 *
 * 分类与关键词筛选在顶栏，这里只消费筛选结果；筛选与当前项选择由
 * `domain/gallery` 提供，状态栏复用同一套函数。
 */

import { useMemo } from 'react';
import { ScrollArea } from '@/ui/ScrollArea';
import { SidePanel } from '@/ui/SidePanel';
import { filterBuildings, filterItems, pickActive } from '@/domain/gallery';
import { useCatalogStore } from '@/store/catalogStore';
import { openEntity } from '@/store/entityNavStore';
import { useWorkspaceStore } from '@/store/workspaceStore';
import { AssetDetailDrawer } from './AssetDetailDrawer';
import { BuildingCardGrid } from './BuildingCardGrid';
import { ItemCardGrid } from './ItemCardGrid';

export function GalleryPage() {
  const catalog = useCatalogStore((s) => s.catalog);
  const itemMap = useCatalogStore((s) => s.itemMap);
  const buildingMap = useCatalogStore((s) => s.buildingMap);
  const recipeIndex = useCatalogStore((s) => s.recipeIndex);
  const inspectorOpen = useWorkspaceStore((s) => s.inspectorOpen);
  const tab = useWorkspaceStore((s) => s.galleryTab);
  const bldCat = useWorkspaceStore((s) => s.galleryBuildingCat);
  const itemCat = useWorkspaceStore((s) => s.galleryItemCat);
  const query = useWorkspaceStore((s) => s.galleryQuery);
  const selectedBuildingId = useWorkspaceStore(
    (s) => s.gallerySelectedBuildingId,
  );
  const selectedItemId = useWorkspaceStore((s) => s.gallerySelectedItemId);
  const setSelectedBuildingId = useWorkspaceStore(
    (s) => s.setGallerySelectedBuildingId,
  );
  const setSelectedItemId = useWorkspaceStore(
    (s) => s.setGallerySelectedItemId,
  );
  const setInspectorOpen = useWorkspaceStore((s) => s.setInspectorOpen);

  const filteredBuildings = useMemo(
    () => filterBuildings(catalog?.buildings ?? [], bldCat, query),
    [catalog, bldCat, query],
  );
  const filteredItems = useMemo(
    () => filterItems(catalog?.items ?? [], itemCat, query),
    [catalog, itemCat, query],
  );

  const activeBuilding =
    tab === 'buildings' ? pickActive(filteredBuildings, selectedBuildingId) : null;
  const activeItem =
    tab === 'items' ? pickActive(filteredItems, selectedItemId) : null;

  if (!catalog) {
    return (
      <div className="flex h-full items-center justify-center font-mono text-xs text-muted-foreground">
        LOADING CATALOG...
      </div>
    );
  }

  return (
    <div className="flex h-full min-h-0 flex-1 overflow-hidden bg-background">
      <ScrollArea className="flex-1">
        <div key={tab} className="aic-fade-swap p-4">
          {tab === 'buildings' ? (
            <BuildingCardGrid
              buildings={filteredBuildings}
              selectedId={activeBuilding?.id ?? null}
              onSelect={(b) => {
                setSelectedBuildingId(b.id);
                setInspectorOpen(true);
              }}
            />
          ) : (
            <ItemCardGrid
              items={filteredItems}
              selectedId={activeItem?.id ?? null}
              onSelect={(i) => {
                setSelectedItemId(i.id);
                setInspectorOpen(true);
              }}
            />
          )}
        </div>
      </ScrollArea>

      <SidePanel
        open={inspectorOpen}
        contentKey={activeItem?.id ?? activeBuilding?.id ?? 'none'}
      >
        <AssetDetailDrawer
          building={activeBuilding}
          item={activeItem}
          recipeIndex={recipeIndex}
          itemMap={itemMap}
          buildingMap={buildingMap}
          onPickItem={(itemId) => openEntity({ kind: 'item', id: itemId })}
          onOpenRecipe={(recipeId) => openEntity({ kind: 'recipe', id: recipeId })}
          onOpenBuilding={(buildingId) => openEntity({ kind: 'building', id: buildingId })}
        />
      </SidePanel>
    </div>
  );
}
