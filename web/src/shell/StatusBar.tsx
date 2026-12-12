/**
 * 底部统一工程状态条：
 * - 蓝图模式：坐标读数、悬停格简报、视图旋转角、当前视口模式与缩放倍率；
 * - 素材图鉴模式：当前选中素材标识、筛选统计与资源打包状态提示。
 */

import { useWorkspaceStore } from '@/shell/workspaceStore';

export function StatusBar() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const hover = useWorkspaceStore((s) => s.hover);
  const layout = useWorkspaceStore((s) => s.activeLayout);
  const zoomPercent = useWorkspaceStore((s) => s.zoomPercent);
  const viewRotation = useWorkspaceStore((s) => s.viewRotation);

  const catalog = useWorkspaceStore((s) => s.catalog);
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

  if (activeView === 'assets') {
    const q = galleryQuery.trim().toLowerCase();
    const totalCount =
      galleryTab === 'buildings'
        ? (catalog?.buildings.length ?? 0)
        : (catalog?.items.length ?? 0);
    const filteredList =
      galleryTab === 'buildings'
        ? (catalog?.buildings ?? []).filter(
            (b) =>
              (galleryBuildingCat === 'all' ||
                b.category === galleryBuildingCat) &&
              (!q ||
                b.name.toLowerCase().includes(q) ||
                b.id.toLowerCase().includes(q)),
          )
        : (catalog?.items ?? []).filter(
            (i) =>
              (galleryItemCat === 'all' || i.category === galleryItemCat) &&
              (!q ||
                i.name.toLowerCase().includes(q) ||
                i.id.toLowerCase().includes(q)),
          );

    const activeEntry =
      galleryTab === 'buildings'
        ? (catalog?.buildings.find((b) => b.id === gallerySelectedBuildingId) ??
          filteredList[0])
        : (catalog?.items.find((i) => i.id === gallerySelectedItemId) ??
          filteredList[0]);

    return (
      <footer className="flex h-7 shrink-0 items-center justify-between border-t border-border bg-card px-4 text-2xs text-muted-foreground">
        <div className="flex min-w-0 items-center gap-3">
          <span className="font-mono-tech shrink-0 font-medium text-foreground">
            {filteredList.length} / {totalCount}
          </span>
          <span className="truncate">
            {activeEntry
              ? `${activeEntry.name} (${activeEntry.id})`
              : '未匹配到素材'}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-3 font-mono-tech">
          <span className="uppercase tracking-wider">
            ASSET GALLERY ·{' '}
            {galleryTab === 'buildings' ? 'ICON / TOP-DOWN / VECTOR' : 'ITEMS'}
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
        <span className="font-mono-tech shrink-0 font-medium text-foreground">
          {hover
            ? `X:${String(hover.x).padStart(2, '0')} Y:${String(hover.y).padStart(2, '0')}`
            : 'X:-- Y:--'}
        </span>
        <span className="truncate">{hoverSummary}</span>
      </div>

      <div className="flex shrink-0 items-center gap-3 font-mono-tech">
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
