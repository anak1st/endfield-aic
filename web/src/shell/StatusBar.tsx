/**
 * 底部统一工程状态条：
 * - 主界面：蓝图库的地区 / 基地数量与校验概况；
 * - 素材图鉴：筛选计数、当前选中素材与当前视图提示。
 */

import { useMemo } from 'react';
import { useLocation } from 'react-router';
import { BUILDINGS, ITEMS } from '@/domain/catalogData';
import { filterBuildings, filterItems, pickActive } from '@/domain/gallery';
import { isGalleryPath } from '@/shell/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useWorkspaceStore } from '@/store/workspaceStore';

export function StatusBar() {
  const { pathname } = useLocation();
  const isGallery = isGalleryPath(pathname);

  const availableRegions = useBlueprintStore((s) => s.availableRegions);
  const galleryTab = useWorkspaceStore((s) => s.galleryTab);
  const galleryBuildingCat = useWorkspaceStore((s) => s.galleryBuildingCat);
  const galleryItemCat = useWorkspaceStore((s) => s.galleryItemCat);
  const galleryQuery = useWorkspaceStore((s) => s.galleryQuery);
  const gallerySelectedBuildingId = useWorkspaceStore(
    (s) => s.gallerySelectedBuildingId,
  );
  const gallerySelectedItemId = useWorkspaceStore(
    (s) => s.gallerySelectedItemId,
  );

  const gallery = useMemo(() => {
    const buildings = filterBuildings(BUILDINGS, galleryBuildingCat, galleryQuery);
    const items = filterItems(ITEMS, galleryItemCat, galleryQuery);
    const isBuildingTab = galleryTab === 'buildings';
    return {
      isBuildingTab,
      total: isBuildingTab ? BUILDINGS.length : ITEMS.length,
      count: isBuildingTab ? buildings.length : items.length,
      active: isBuildingTab
        ? pickActive(buildings, gallerySelectedBuildingId)
        : pickActive(items, gallerySelectedItemId),
    };
  }, [
    galleryBuildingCat,
    galleryItemCat,
    galleryQuery,
    galleryTab,
    gallerySelectedBuildingId,
    gallerySelectedItemId,
  ]);

  const baseCount = availableRegions.reduce(
    (total, region) => total + region.bases.length,
    0,
  );
  const errorCount = availableRegions.reduce(
    (total, region) => total + region.error_count,
    0,
  );

  if (isGallery) {
    return (
      <footer className="flex h-7 shrink-0 items-center justify-between border-t border-border bg-card px-4 text-2xs text-muted-foreground">
        <div className="flex min-w-0 items-center gap-3">
          <span className="font-mono shrink-0 font-medium text-foreground">
            {gallery.count} / {gallery.total}
          </span>
          <span className="truncate">
            {gallery.active
              ? `${gallery.active.name} (${gallery.active.id})`
              : '未匹配到素材'}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-3 font-mono">
          <span className="uppercase tracking-wider">
            ASSET GALLERY ·{' '}
            {gallery.isBuildingTab ? 'ICON / STRUCTURE / TOP-DOWN' : 'ITEMS'}
          </span>
        </div>
      </footer>
    );
  }

  return (
    <footer className="flex h-7 shrink-0 items-center justify-between border-t border-border bg-card px-4 text-2xs text-muted-foreground">
      <div className="flex min-w-0 items-center gap-3">
        <span className="font-mono shrink-0 font-medium text-foreground">
          {availableRegions.length} 个地区 / {baseCount} 个基地
        </span>
        <span className="truncate">
          {errorCount > 0
            ? `${errorCount} 处静态校验错误，打开蓝图预览查看详情`
            : '全部蓝图静态校验通过'}
        </span>
      </div>

      <div className="flex shrink-0 items-center gap-3 font-mono">
        <span className="uppercase tracking-wider">
          BLUEPRINT LIBRARY · STATIC INSPECT
        </span>
      </div>
    </footer>
  );
}
