/**
 * 顶部统一全局导航栏：品牌标识、一级视图切换、上下文二级定位（蓝图地区基地 / 图鉴分类检索）及右侧检视面板开关。
 *
 * 两大主标签页严格共用同一条 `h-11` 顶栏骨架与 `h-7` 交互控件，切换页面无结构跳变；
 * 分割竖线与按钮/标签组等高（`h-7`），粗细克制清晰。
 */

import {
  Images,
  Map as MapIcon,
  PanelRightClose,
  PanelRightOpen,
  Search,
  X,
} from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import {
  BUILDING_CATEGORY_ORDER,
  ITEM_CATEGORY_LABELS,
  ITEM_CATEGORY_ORDER,
} from '@/domain/assets';
import { CATEGORY_STYLES } from '@/domain/palette';
import type { BuildingCategory, ItemCategory } from '@/domain/types';
import {
  type AssetGalleryTab,
  type WorkspaceView,
  useWorkspaceStore,
} from '@/store/workspaceStore';

/** 与 `h-7`（28px）按钮及标签组严格等高的顶栏分割竖线。 */
function ToolbarDivider() {
  return (
    <span
      aria-hidden
      className="h-7 w-[1.5px] shrink-0 rounded-full bg-border"
    />
  );
}

export function TopBar() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const setActiveView = useWorkspaceStore((s) => s.setActiveView);
  const catalog = useWorkspaceStore((s) => s.catalog);
  const availableRegions = useWorkspaceStore((s) => s.availableRegions);
  const regionCache = useWorkspaceStore((s) => s.regionCache);
  const activeRegionId = useWorkspaceStore((s) => s.activeRegionId);
  const activeZone = useWorkspaceStore((s) => s.activeZone);
  const inspectorOpen = useWorkspaceStore((s) => s.inspectorOpen);
  const selectRegion = useWorkspaceStore((s) => s.selectRegion);
  const selectZone = useWorkspaceStore((s) => s.selectZone);
  const setInspectorOpen = useWorkspaceStore((s) => s.setInspectorOpen);

  const galleryTab = useWorkspaceStore((s) => s.galleryTab);
  const galleryBuildingCat = useWorkspaceStore((s) => s.galleryBuildingCat);
  const galleryItemCat = useWorkspaceStore((s) => s.galleryItemCat);
  const galleryQuery = useWorkspaceStore((s) => s.galleryQuery);
  const setGalleryTab = useWorkspaceStore((s) => s.setGalleryTab);
  const setGalleryBuildingCat = useWorkspaceStore(
    (s) => s.setGalleryBuildingCat,
  );
  const setGalleryItemCat = useWorkspaceStore((s) => s.setGalleryItemCat);
  const setGalleryQuery = useWorkspaceStore((s) => s.setGalleryQuery);

  const activeRegionData = activeRegionId
    ? regionCache[activeRegionId]
    : undefined;

  return (
    <header className="flex h-11 shrink-0 items-center justify-between gap-3 overflow-hidden border-b border-border bg-card px-3">
      {/* 左侧：品牌 + 一级视图 + 上下文二级定位 */}
      <div className="flex min-w-0 flex-1 items-center gap-2.5 overflow-hidden">
        <div className="flex shrink-0 items-center gap-2">
          <span className="h-3.5 w-1.5 bg-signal ring-1 ring-foreground/25" />
          <span className="font-mono-tech text-xs font-semibold tracking-wider text-foreground">
            ENDFIELD // AIC
          </span>
        </div>

        <ToolbarDivider />

        {/* 一级模块导航 */}
        <Tabs
          className="shrink-0"
          value={activeView}
          onValueChange={(val) => setActiveView(val as WorkspaceView)}
        >
          <TabsList>
            <TabsTrigger value="blueprint" className="gap-1.5">
              <MapIcon className="h-3.5 w-3.5" />
              <span>蓝图</span>
            </TabsTrigger>
            <TabsTrigger value="assets" className="gap-1.5">
              <Images className="h-3.5 w-3.5" />
              <span>素材图鉴</span>
            </TabsTrigger>
          </TabsList>
        </Tabs>

        {activeView === 'blueprint' ? (
          <>
            {availableRegions.length > 0 && activeRegionId && (
              <>
                <ToolbarDivider />
                <Tabs
                  className="shrink-0"
                  value={activeRegionId}
                  onValueChange={(val) => void selectRegion(val)}
                >
                  <TabsList>
                    {availableRegions.map((r) => (
                      <TabsTrigger key={r.region} value={r.region}>
                        {r.name}
                      </TabsTrigger>
                    ))}
                  </TabsList>
                </Tabs>
              </>
            )}

            {activeRegionData && activeZone && (
              <>
                <ToolbarDivider />
                <div className="flex min-w-0 flex-1 items-center overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
                  <Tabs value={activeZone} onValueChange={selectZone}>
                    <TabsList className="w-max">
                      {activeRegionData.validations.map((v) => (
                        <TabsTrigger
                          key={v.zone}
                          value={v.zone}
                          className="gap-1.5"
                        >
                          <span>{v.zone_name}</span>
                          <span className="hidden font-mono-tech text-[10px] text-muted-foreground lg:inline">
                            {v.width}×{v.height}
                          </span>
                          {v.errors.length > 0 && (
                            <span className="h-1.5 w-1.5 rounded-full bg-destructive" />
                          )}
                        </TabsTrigger>
                      ))}
                    </TabsList>
                  </Tabs>
                </div>
              </>
            )}
          </>
        ) : (
          <>
            <ToolbarDivider />
            <Tabs
              className="shrink-0"
              value={galleryTab}
              onValueChange={(val) => setGalleryTab(val as AssetGalleryTab)}
            >
              <TabsList>
                <TabsTrigger value="buildings" className="gap-1.5">
                  <span>建筑</span>
                  {catalog && (
                    <span className="font-mono-tech text-[10px] text-muted-foreground">
                      {catalog.buildings.length}
                    </span>
                  )}
                </TabsTrigger>
                <TabsTrigger value="items" className="gap-1.5">
                  <span>物品</span>
                  {catalog && (
                    <span className="font-mono-tech text-[10px] text-muted-foreground">
                      {catalog.items.length}
                    </span>
                  )}
                </TabsTrigger>
              </TabsList>
            </Tabs>

            <ToolbarDivider />

            <div className="flex min-w-0 flex-1 items-center overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
              {galleryTab === 'buildings' ? (
                <Tabs
                  value={galleryBuildingCat}
                  onValueChange={(val) =>
                    setGalleryBuildingCat(val as 'all' | BuildingCategory)
                  }
                >
                  <TabsList className="w-max">
                    <TabsTrigger value="all">全部</TabsTrigger>
                    {BUILDING_CATEGORY_ORDER.map((cat) => (
                      <TabsTrigger key={cat} value={cat}>
                        {CATEGORY_STYLES[cat].label}
                      </TabsTrigger>
                    ))}
                  </TabsList>
                </Tabs>
              ) : (
                <Tabs
                  value={galleryItemCat}
                  onValueChange={(val) =>
                    setGalleryItemCat(val as 'all' | ItemCategory)
                  }
                >
                  <TabsList className="w-max">
                    <TabsTrigger value="all">全部</TabsTrigger>
                    {ITEM_CATEGORY_ORDER.map((cat) => (
                      <TabsTrigger key={cat} value={cat}>
                        {ITEM_CATEGORY_LABELS[cat]}
                      </TabsTrigger>
                    ))}
                  </TabsList>
                </Tabs>
              )}
            </div>
          </>
        )}
      </div>

      {/* 右侧：图鉴检索框（仅图鉴态）+ 统一的右侧检视面板展开/收起按钮 */}
      <div className="flex shrink-0 items-center gap-2.5">
        {activeView === 'assets' && (
          <>
            <div className="relative flex items-center">
              <Search className="pointer-events-none absolute left-2 h-3.5 w-3.5 text-muted-foreground" />
              <input
                type="text"
                value={galleryQuery}
                onChange={(e) => setGalleryQuery(e.target.value)}
                placeholder="筛选中文名或 ID..."
                className="h-7 w-44 rounded-[2px] border border-border bg-background pl-7 pr-6 text-xs text-foreground outline-none focus:border-foreground/50 lg:w-52"
              />
              {galleryQuery && (
                <button
                  type="button"
                  onClick={() => setGalleryQuery('')}
                  className="absolute right-1.5 text-muted-foreground hover:text-foreground cursor-pointer"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              )}
            </div>
            <ToolbarDivider />
          </>
        )}

        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              size="icon"
              variant="outline"
              onClick={() => setInspectorOpen(!inspectorOpen)}
            >
              {inspectorOpen ? (
                <PanelRightClose className="h-3.5 w-3.5" />
              ) : (
                <PanelRightOpen className="h-3.5 w-3.5" />
              )}
            </Button>
          </TooltipTrigger>
          <TooltipContent>
            {inspectorOpen ? '收起右侧检视面板' : '展开右侧检视面板'}
          </TooltipContent>
        </Tooltip>
      </div>
    </header>
  );
}
