/**
 * 原始游戏图标与参考俯视图素材图鉴视图。
 *
 * 用于集中检视全部 54 项建筑（原始 UI 图标 + 参考俯视图并排对照）与 128 项物品图标，
 * 便于核对覆盖完整性并评估自研 2D 俯视图重绘风格。
 */

import { Search, X } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import {
  ITEM_CATEGORY_LABELS,
  buildingIconUrl,
  buildingTopDownRefUrl,
  itemFormZh,
  itemIconUrl,
} from '@/domain/assets';
import { CATEGORY_STYLES, modeZh } from '@/domain/palette';
import type {
  BuildingCategory,
  BuildingDef,
  ItemCategory,
  ItemDef,
} from '@/domain/types';
import { useWorkspaceStore } from '@/store/workspaceStore';

type GalleryTab = 'buildings' | 'items';

const BUILDING_CATEGORY_ORDER: BuildingCategory[] = [
  'logistics',
  'resource_extraction',
  'warehouse',
  'basic_production',
  'advanced_manufacturing',
  'power',
  'functional',
];

const ITEM_CATEGORY_ORDER: ItemCategory[] = [
  'natural_resource',
  'industrial_product',
  'usable_item',
  'functional_item',
];

/** 带缺失回退提示的图像容器（避免缺少参考俯视图的野外矿机显示破图）。 */
function AssetImage({
  src,
  alt,
  className,
  fallbackText = '暂无',
}: {
  src: string;
  alt: string;
  className?: string;
  fallbackText?: string;
}) {
  const [failed, setFailed] = useState(false);

  if (failed) {
    return (
      <div className="flex h-full w-full items-center justify-center bg-muted/60 font-mono-tech text-[10px] text-muted-foreground">
        {fallbackText}
      </div>
    );
  }

  return (
    <img
      src={src}
      alt={alt}
      loading="lazy"
      onError={() => setFailed(true)}
      className={className}
    />
  );
}

/** 轻量棋盘格底纹样式，便于看清透明通道边缘。 */
const CHECKER_BG_STYLE = {
  backgroundImage:
    'linear-gradient(45deg, #e5e7eb 25%, transparent 25%), linear-gradient(-45deg, #e5e7eb 25%, transparent 25%), linear-gradient(45deg, transparent 75%, #e5e7eb 75%), linear-gradient(-45deg, transparent 75%, #e5e7eb 75%)',
  backgroundSize: '12px 12px',
  backgroundPosition: '0 0, 0 6px, 6px -6px, -6px 0px',
  backgroundColor: '#f8fafc',
} as const;

export function AssetGalleryView() {
  const catalog = useWorkspaceStore((s) => s.catalog);
  const [tab, setTab] = useState<GalleryTab>('buildings');
  const [query, setQuery] = useState('');
  const [bldCat, setBldCat] = useState<'all' | BuildingCategory>('all');
  const [itemCat, setItemCat] = useState<'all' | ItemCategory>('all');
  const [selectedBuilding, setSelectedBuilding] = useState<BuildingDef | null>(
    null,
  );
  const [selectedItem, setSelectedItem] = useState<ItemDef | null>(null);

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

  if (!catalog) {
    return (
      <div className="flex h-full items-center justify-center font-mono-tech text-xs text-muted-foreground">
        LOADING CATALOG...
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col bg-background">
      {/* 顶部筛选控制栏 */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border bg-card px-4 py-2">
        <div className="flex flex-wrap items-center gap-2">
          <Tabs
            value={tab}
            onValueChange={(v) => {
              setTab(v as GalleryTab);
              setSelectedBuilding(null);
              setSelectedItem(null);
            }}
          >
            <TabsList className="h-7">
              <TabsTrigger value="buildings">
                建筑图标 &amp; 参考俯视图 ({catalog.buildings.length})
              </TabsTrigger>
              <TabsTrigger value="items">
                物品图标 ({catalog.items.length})
              </TabsTrigger>
            </TabsList>
          </Tabs>

          <div className="flex flex-wrap items-center gap-1">
            {tab === 'buildings' ? (
              <>
                <Button
                  size="sm"
                  variant={bldCat === 'all' ? 'default' : 'outline'}
                  className="h-6 px-2 text-[11px]"
                  onClick={() => setBldCat('all')}
                >
                  全部
                </Button>
                {BUILDING_CATEGORY_ORDER.map((cat) => (
                  <Button
                    key={cat}
                    size="sm"
                    variant={bldCat === cat ? 'default' : 'outline'}
                    className="h-6 px-2 text-[11px]"
                    onClick={() => setBldCat(cat)}
                  >
                    {CATEGORY_STYLES[cat].label}
                  </Button>
                ))}
              </>
            ) : (
              <>
                <Button
                  size="sm"
                  variant={itemCat === 'all' ? 'default' : 'outline'}
                  className="h-6 px-2 text-[11px]"
                  onClick={() => setItemCat('all')}
                >
                  全部
                </Button>
                {ITEM_CATEGORY_ORDER.map((cat) => (
                  <Button
                    key={cat}
                    size="sm"
                    variant={itemCat === cat ? 'default' : 'outline'}
                    className="h-6 px-2 text-[11px]"
                    onClick={() => setItemCat(cat)}
                  >
                    {ITEM_CATEGORY_LABELS[cat]}
                  </Button>
                ))}
              </>
            )}
          </div>
        </div>

        {/* 关键词检索 */}
        <div className="relative flex items-center">
          <Search className="pointer-events-none absolute left-2 h-3.5 w-3.5 text-muted-foreground" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="筛选中文名或内部 ID..."
            className="h-7 w-56 rounded-[2px] border border-border bg-background pl-7 pr-7 text-xs text-foreground outline-none focus:border-foreground/50"
          />
          {query && (
            <button
              type="button"
              onClick={() => setQuery('')}
              className="absolute right-1.5 text-muted-foreground hover:text-foreground cursor-pointer"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </div>

      {/* 主区域：素材卡片网格 + 可选右侧原寸放大概览 */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        <ScrollArea className="flex-1">
          <div className="p-4">
            {tab === 'buildings' ? (
              <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5">
                {filteredBuildings.map((b) => {
                  const catStyle = CATEGORY_STYLES[b.category];
                  const active = selectedBuilding?.id === b.id;
                  return (
                    <button
                      key={b.id}
                      type="button"
                      onClick={() => setSelectedBuilding(b)}
                      className={`flex flex-col border bg-card p-2.5 text-left transition-colors cursor-pointer ${
                        active
                          ? 'border-foreground ring-1 ring-signal'
                          : 'border-border hover:border-foreground/40'
                      }`}
                    >
                      <div className="flex items-start justify-between gap-2">
                        <div className="min-w-0">
                          <div className="flex items-center gap-1.5">
                            <span
                              className="h-2 w-2 shrink-0"
                              style={{ backgroundColor: catStyle.accentCss }}
                            />
                            <span className="truncate text-xs font-semibold text-foreground">
                              {b.name}
                            </span>
                          </div>
                          <div className="font-mono-tech mt-0.5 truncate text-[10px] text-muted-foreground">
                            {b.id}
                          </div>
                        </div>
                        <Badge
                          variant="outline"
                          className="shrink-0 font-mono-tech text-[10px]"
                        >
                          {b.width}×{b.height}
                        </Badge>
                      </div>

                      {/* 双图并排：左为原始 UI 图标，右为参考俯视贴图 */}
                      <div className="mt-2 grid grid-cols-2 gap-2">
                        <div className="flex flex-col">
                          <div
                            className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 p-1.5"
                            style={CHECKER_BG_STYLE}
                          >
                            <AssetImage
                              src={buildingIconUrl(b.id)}
                              alt={`${b.name} UI 图标`}
                              className="h-full w-full object-contain"
                            />
                          </div>
                          <span className="font-mono-tech mt-1 text-center text-[9px] text-muted-foreground">
                            UI 图标
                          </span>
                        </div>
                        <div className="flex flex-col">
                          <div
                            className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 p-1.5"
                            style={CHECKER_BG_STYLE}
                          >
                            <AssetImage
                              src={buildingTopDownRefUrl(b.id)}
                              alt={`${b.name} 参考俯视图`}
                              className="h-full w-full object-contain"
                              fallbackText="暂无参考俯视图"
                            />
                          </div>
                          <span className="font-mono-tech mt-1 text-center text-[9px] text-muted-foreground">
                            参考俯视图
                          </span>
                        </div>
                      </div>

                      <div className="mt-2 flex flex-wrap items-center gap-1 border-t border-border/60 pt-1.5 text-[10px] text-muted-foreground">
                        <span>{catStyle.label}</span>
                        <span>·</span>
                        <span>{b.modes.map(modeZh).join('/')}</span>
                        <span>·</span>
                        <span className="font-mono-tech">{b.ports.length}口</span>
                      </div>
                    </button>
                  );
                })}
              </div>
            ) : (
              <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6 xl:grid-cols-8">
                {filteredItems.map((item) => {
                  const active = selectedItem?.id === item.id;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      onClick={() => setSelectedItem(item)}
                      className={`flex flex-col border bg-card p-2 text-left transition-colors cursor-pointer ${
                        active
                          ? 'border-foreground ring-1 ring-signal'
                          : 'border-border hover:border-foreground/40'
                      }`}
                    >
                      <div
                        className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 p-2"
                        style={CHECKER_BG_STYLE}
                      >
                        <AssetImage
                          src={itemIconUrl(item.id)}
                          alt={item.name}
                          className="h-full w-full object-contain"
                        />
                      </div>
                      <div className="mt-1.5 truncate text-xs font-medium text-foreground">
                        {item.name}
                      </div>
                      <div className="font-mono-tech truncate text-[10px] text-muted-foreground">
                        {item.id}
                      </div>
                      <div className="mt-0.5 text-[10px] text-muted-foreground">
                        {itemFormZh(item.form)}
                      </div>
                    </button>
                  );
                })}
              </div>
            )}
          </div>
        </ScrollArea>

        {/* 右侧原寸细节放大抽屉（点击任意卡片展开） */}
        {(selectedBuilding || selectedItem) && (
          <aside className="flex w-[320px] shrink-0 flex-col border-l border-border bg-card">
            <div className="flex items-start justify-between gap-2 border-b border-border px-3.5 py-2.5">
              <div className="min-w-0">
                <h3 className="truncate text-sm font-semibold text-foreground">
                  {selectedBuilding?.name ?? selectedItem?.name}
                </h3>
                <p className="font-mono-tech mt-0.5 truncate text-[11px] text-muted-foreground">
                  {selectedBuilding?.id ?? selectedItem?.id}
                </p>
              </div>
              <Button
                size="icon"
                variant="ghost"
                className="h-6 w-6"
                onClick={() => {
                  setSelectedBuilding(null);
                  setSelectedItem(null);
                }}
              >
                <X className="h-3.5 w-3.5" />
              </Button>
            </div>

            <ScrollArea className="flex-1">
              <div className="space-y-4 p-3.5">
                {selectedBuilding ? (
                  <>
                    <div>
                      <div className="font-mono-tech mb-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                        UI ICON // 原始面板图标 (256×256)
                      </div>
                      <div
                        className="flex aspect-square items-center justify-center border border-border p-3"
                        style={CHECKER_BG_STYLE}
                      >
                        <AssetImage
                          key={`ui-${selectedBuilding.id}`}
                          src={buildingIconUrl(selectedBuilding.id)}
                          alt={selectedBuilding.name}
                          className="h-full w-full object-contain"
                        />
                      </div>
                      <div className="font-mono-tech mt-1 break-all text-[10px] text-muted-foreground">
                        {buildingIconUrl(selectedBuilding.id)}
                      </div>
                    </div>

                    <div>
                      <div className="font-mono-tech mb-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                        TOP-DOWN REF // 参考俯视图
                      </div>
                      <div
                        className="flex aspect-square items-center justify-center border border-border p-3"
                        style={CHECKER_BG_STYLE}
                      >
                        <AssetImage
                          key={`top-${selectedBuilding.id}`}
                          src={buildingTopDownRefUrl(selectedBuilding.id)}
                          alt={`${selectedBuilding.name} 参考俯视图`}
                          className="h-full w-full object-contain"
                          fallbackText="暂无参考俯视图"
                        />
                      </div>
                      <div className="font-mono-tech mt-1 break-all text-[10px] text-muted-foreground">
                        {buildingTopDownRefUrl(selectedBuilding.id)}
                      </div>
                    </div>

                    <div className="space-y-1 border-t border-border pt-2.5 text-xs">
                      <div className="flex justify-between">
                        <span className="text-muted-foreground">占地尺寸</span>
                        <span className="font-mono-tech font-medium">
                          {selectedBuilding.width} × {selectedBuilding.height}
                        </span>
                      </div>
                      <div className="flex justify-between">
                        <span className="text-muted-foreground">引入版本</span>
                        <span className="font-mono-tech font-medium">
                          {selectedBuilding.introduced_in}
                        </span>
                      </div>
                      <div className="flex justify-between">
                        <span className="text-muted-foreground">运行模式</span>
                        <span className="font-medium">
                          {selectedBuilding.modes.map(modeZh).join(' / ')}
                        </span>
                      </div>
                      <div className="flex justify-between">
                        <span className="text-muted-foreground">端口数量</span>
                        <span className="font-mono-tech font-medium">
                          {selectedBuilding.ports.length}
                        </span>
                      </div>
                    </div>
                  </>
                ) : selectedItem ? (
                  <>
                    <div>
                      <div className="font-mono-tech mb-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                        ITEM ICON // 原始物品图标 (256×256)
                      </div>
                      <div
                        className="flex aspect-square items-center justify-center border border-border p-3"
                        style={CHECKER_BG_STYLE}
                      >
                        <AssetImage
                          key={`item-${selectedItem.id}`}
                          src={itemIconUrl(selectedItem.id)}
                          alt={selectedItem.name}
                          className="h-full w-full object-contain"
                        />
                      </div>
                      <div className="font-mono-tech mt-1 break-all text-[10px] text-muted-foreground">
                        {itemIconUrl(selectedItem.id)}
                      </div>
                    </div>
                    <div className="space-y-1 border-t border-border pt-2.5 text-xs">
                      <div className="flex justify-between">
                        <span className="text-muted-foreground">官方分类</span>
                        <span className="font-medium">
                          {ITEM_CATEGORY_LABELS[selectedItem.category]}
                        </span>
                      </div>
                      <div className="flex justify-between">
                        <span className="text-muted-foreground">物态与堆叠</span>
                        <span className="font-medium">
                          {itemFormZh(selectedItem.form)}
                        </span>
                      </div>
                    </div>
                  </>
                ) : null}
              </div>
            </ScrollArea>
          </aside>
        )}
      </div>
    </div>
  );
}
