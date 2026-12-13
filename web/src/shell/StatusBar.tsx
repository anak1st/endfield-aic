/**
 * 底部统一工程状态条：
 * - 蓝图模式：坐标读数、悬停格简报、视图旋转角与缩放倍率；
 * - 素材图鉴模式：筛选计数、当前选中素材与当前视图提示。
 */

import { useMemo } from 'react';
import { filterBuildings, filterItems, pickActive } from '@/domain/gallery';
import { useCatalogStore } from '@/store/catalogStore';
import { useWorkspaceStore } from '@/store/workspaceStore';

export function StatusBar() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const hover = useWorkspaceStore((s) => s.hover);
  const zoomPercent = useWorkspaceStore((s) => s.zoomPercent);
  const viewRotation = useWorkspaceStore((s) => s.viewRotation);

  const catalog = useCatalogStore((s) => s.catalog);
  const layout = useCatalogStore((s) => s.activeLayout);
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
    const buildings = filterBuildings(
      catalog?.buildings ?? [],
      galleryBuildingCat,
      galleryQuery,
    );
    const items = filterItems(
      catalog?.items ?? [],
      galleryItemCat,
      galleryQuery,
    );
    const isBuildingTab = galleryTab === 'buildings';
    return {
      isBuildingTab,
      total: isBuildingTab
        ? (catalog?.buildings.length ?? 0)
        : (catalog?.items.length ?? 0),
      count: isBuildingTab ? buildings.length : items.length,
      active: isBuildingTab
        ? pickActive(buildings, gallerySelectedBuildingId)
        : pickActive(items, gallerySelectedItemId),
    };
  }, [
    catalog,
    galleryBuildingCat,
    galleryItemCat,
    galleryQuery,
    galleryTab,
    gallerySelectedBuildingId,
    gallerySelectedItemId,
  ]);

  if (activeView === 'assets') {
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

  let hoverSummary = '移动指针检视网格 · 滚轮缩放 · 拖拽平移 · 单击选中追踪链路';
  if (hover && layout) {
    const parts: string[] = [];
    if (hover.buildingIndex !== null) {
      const b = layout.buildings[hover.buildingIndex];
      if (b) parts.push(`${b.def.name} (${b.rot}°)`);
    }
    if (hover.beltIndex !== null) {
      parts.push(`传送带 #${hover.beltIndex}`);
    }
    if (hover.pipeIndex !== null) {
      parts.push(`高架管道 #${hover.pipeIndex}`);
    }
    hoverSummary = parts.length > 0 ? parts.join(' / ') : '空地网格';
  }

  return (
    <footer className="flex h-7 shrink-0 items-center justify-between border-t border-border bg-card px-4 text-2xs text-muted-foreground">
      <div className="flex min-w-0 items-center gap-3">
        <span className="font-mono shrink-0 font-medium text-foreground">
          {hover
            ? `X:${String(hover.x).padStart(2, '0')} Y:${String(hover.y).padStart(2, '0')}`
            : 'X:-- Y:--'}
        </span>
        <span className="truncate">{hoverSummary}</span>
      </div>

      <div className="flex shrink-0 items-center gap-3 font-mono">
        <span className="uppercase tracking-wider">
          STATIC INSPECT · PIXI 2D
        </span>
        <span className="font-medium text-foreground">{zoomPercent}%</span>
        <span className="text-muted-foreground">ROT</span>
        <span className="font-medium text-foreground">{viewRotation}°</span>
      </div>
    </footer>
  );
}
