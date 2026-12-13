/**
 * 素材图鉴主视图：与蓝图工作区保持完全一致的“左侧主内容区 + 右侧可收起检视面板”双栏骨架。
 *
 * 分类切换与关键词检索已上提至全局 `TopBar`，消除两个一级标签页之间的顶部结构割裂感。
 */

import { useMemo } from 'react';
import { ScrollArea } from '@/ui/ScrollArea';
import { SidePanel } from '@/ui/SidePanel';
import { openEntity } from '@/shell/overlayStore';
import { useWorkspaceStore } from '@/shell/workspaceStore';
import { AssetDetailDrawer } from './AssetDetailDrawer';
import { BuildingCardGrid } from './BuildingCardGrid';
import { ItemCardGrid } from './ItemCardGrid';

export function GalleryPage() {
  const catalog = useWorkspaceStore((s) => s.catalog);
  const itemMap = useWorkspaceStore((s) => s.itemMap);
  const buildingMap = useWorkspaceStore((s) => s.buildingMap);
  const recipeIndex = useWorkspaceStore((s) => s.recipeIndex);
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

  const normalizedQuery = query.trim().toLowerCase();

  const filteredBuildings = useMemo(() => {
    const list = catalog?.buildings ?? [];
    return list.filter((b) => {
      if (bldCat !== 'all' && b.category !== bldCat) return false;
      if (!normalizedQuery) return true;
      return (
        b.name.toLowerCase().includes(normalizedQuery) ||
        b.id.toLowerCase().includes(normalizedQuery)
      );
    });
  }, [catalog, bldCat, normalizedQuery]);

  const filteredItems = useMemo(() => {
    const list = catalog?.items ?? [];
    return list.filter((i) => {
      if (itemCat !== 'all' && i.category !== itemCat) return false;
      if (!normalizedQuery) return true;
      return (
        i.name.toLowerCase().includes(normalizedQuery) ||
        i.id.toLowerCase().includes(normalizedQuery)
      );
    });
  }, [catalog, itemCat, normalizedQuery]);

  // 默认选中当前筛选列表第一项；右侧检视面板宽度由 `--layout-inspector` 统一提供，点击卡片不会引起网格重排
  const activeBuilding =
    tab === 'buildings'
      ? (filteredBuildings.find((b) => b.id === selectedBuildingId) ??
        filteredBuildings[0] ??
        null)
      : null;

  const activeItem =
    tab === 'items'
      ? (filteredItems.find((i) => i.id === selectedItemId) ??
        filteredItems[0] ??
        null)
      : null;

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
