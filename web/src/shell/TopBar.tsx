/**
 * 顶部统一全局导航栏：品牌标识、一级视图切换、上下文精简下拉定位与右侧检视面板开关。
 *
 * 两大主标签页共用同一套顶栏骨架与工具栏控件高度：
 * - 蓝图页使用两个独立下拉框选择「地区」与「基地」；
 * - 素材图鉴页使用二级标签切换「建筑 / 物品」并用下拉框筛选官方分类；
 * 彻底释放顶栏呼吸空间，避免多选项挤压或横向滚动。
 */

import {
  Images,
  Map as MapIcon,
  PanelRightClose,
  PanelRightOpen,
  Search,
  X,
} from 'lucide-react';
import { useMemo } from 'react';
import {
  BUILDING_CATEGORY_ORDER,
  ITEM_CATEGORY_LABELS,
  ITEM_CATEGORY_ORDER,
} from '@/domain/catalog';
import { CATEGORY_STYLES } from '@/domain/palette';
import type { BuildingCategory, ItemCategory } from '@/domain/types';
import { useCatalogStore } from '@/store/catalogStore';
import {
  type AssetGalleryTab,
  type WorkspaceView,
  useWorkspaceStore,
} from '@/store/workspaceStore';
import { Button } from '@/ui/Button';
import { Select, type SelectOption } from '@/ui/Select';
import { Tabs, TabsList, TabsTrigger } from '@/ui/Tabs';
import { ToolbarDivider } from '@/ui/ToolbarDivider';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/ui/Tooltip';

export function TopBar() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const setActiveView = useWorkspaceStore((s) => s.setActiveView);
  const catalog = useCatalogStore((s) => s.catalog);
  const availableRegions = useCatalogStore((s) => s.availableRegions);
  const regionCache = useCatalogStore((s) => s.regionCache);
  const activeRegionId = useCatalogStore((s) => s.activeRegionId);
  const activeZone = useCatalogStore((s) => s.activeZone);
  const inspectorOpen = useWorkspaceStore((s) => s.inspectorOpen);
  const selectRegion = useCatalogStore((s) => s.selectRegion);
  const selectZone = useCatalogStore((s) => s.selectZone);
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

  const regionOptions = useMemo<SelectOption[]>(
    () =>
      availableRegions.map((r) => ({
        value: r.region,
        label: r.name,
      })),
    [availableRegions],
  );

  const zoneOptions = useMemo<SelectOption[]>(
    () =>
      (activeRegionData?.validations ?? []).map((v) => ({
        value: v.zone,
        label: v.zone_name,
        meta: `${v.width}×${v.height}`,
        alertDot: v.errors.length > 0,
      })),
    [activeRegionData],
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

  return (
    <header className="relative z-30 flex h-11 shrink-0 items-center justify-between gap-3 border-b border-border bg-card px-4">
      {/* 左侧：品牌 + 一级视图 + 上下文下拉定位 */}
      <div className="flex min-w-0 items-center gap-2">
        <div className="flex shrink-0 items-center gap-2">
          <span className="h-3.5 w-1.5 bg-signal ring-1 ring-foreground/25" />
          <span className="font-mono text-xs font-semibold tracking-wider text-foreground">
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
            <TabsTrigger value="blueprint" className="gap-2">
              <MapIcon className="h-3.5 w-3.5" />
              <span>蓝图</span>
            </TabsTrigger>
            <TabsTrigger value="assets" className="gap-2">
              <Images className="h-3.5 w-3.5" />
              <span>素材图鉴</span>
            </TabsTrigger>
          </TabsList>
        </Tabs>

        {activeView === 'blueprint' ? (
          regionOptions.length > 0 &&
          activeRegionId && (
            <>
              <ToolbarDivider />
              <div className="flex items-center gap-2">
                <Select
                  value={activeRegionId}
                  options={regionOptions}
                  onValueChange={(val) => void selectRegion(val)}
                />
                {zoneOptions.length > 0 && activeZone && (
                  <Select
                    value={activeZone}
                    options={zoneOptions}
                    onValueChange={selectZone}
                  />
                )}
              </div>
            </>
          )
        ) : (
          <>
            <ToolbarDivider />
            <Tabs
              className="shrink-0"
              value={galleryTab}
              onValueChange={(val) => setGalleryTab(val as AssetGalleryTab)}
            >
              <TabsList>
                <TabsTrigger value="buildings" className="gap-2">
                  <span>建筑</span>
                  {catalog && (
                    <span className="font-mono text-xs text-muted-foreground">
                      {catalog.buildings.length}
                    </span>
                  )}
                </TabsTrigger>
                <TabsTrigger value="items" className="gap-2">
                  <span>物品</span>
                  {catalog && (
                    <span className="font-mono text-xs text-muted-foreground">
                      {catalog.items.length}
                    </span>
                  )}
                </TabsTrigger>
              </TabsList>
            </Tabs>

            <ToolbarDivider />

            {galleryTab === 'buildings' ? (
              <Select
                value={galleryBuildingCat}
                options={buildingCategoryOptions}
                onValueChange={(val) =>
                  setGalleryBuildingCat(val as 'all' | BuildingCategory)
                }
              />
            ) : (
              <Select
                value={galleryItemCat}
                options={itemCategoryOptions}
                onValueChange={(val) =>
                  setGalleryItemCat(val as 'all' | ItemCategory)
                }
              />
            )}
          </>
        )}
      </div>

      {/* 右侧：图鉴检索框（仅图鉴态）+ 统一的右侧检视面板展开/收起按钮 */}
      <div className="flex shrink-0 items-center gap-2">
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
            {inspectorOpen ? '收起检视面板' : '展开检视面板'}
          </TooltipContent>
        </Tooltip>
      </div>
    </header>
  );
}
