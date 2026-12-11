/**
 * 素材图鉴主视图：筛选工具栏 + 建筑/物品卡片网格 + 右侧原寸放大概览抽屉。
 */

import { Search, X } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ITEM_CATEGORY_LABELS } from '@/domain/assets';
import { CATEGORY_STYLES } from '@/domain/palette';
import type {
  BuildingCategory,
  BuildingDef,
  ItemCategory,
  ItemDef,
} from '@/domain/types';
import { useWorkspaceStore } from '@/store/workspaceStore';
import { AssetDetailDrawer } from './AssetDetailDrawer';
import { BuildingCardGrid } from './BuildingCardGrid';
import { ItemCardGrid } from './ItemCardGrid';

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

  // 默认选中当前筛选列表第一项，右侧固定预留 312px 检视位，点击卡片绝不引起网格重排
  const activeBuilding =
    tab === 'buildings'
      ? (filteredBuildings.find((b) => b.id === selectedBuilding?.id) ??
        filteredBuildings[0] ??
        null)
      : null;

  const activeItem =
    tab === 'items'
      ? (filteredItems.find((i) => i.id === selectedItem?.id) ??
        filteredItems[0] ??
        null)
      : null;

  if (!catalog) {
    return (
      <div className="flex h-full items-center justify-center font-mono-tech text-xs text-muted-foreground">
        LOADING CATALOG...
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col bg-background">
      {/* 顶部筛选控制栏（全部交互控件统一 h-7 + text-xs） */}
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
            <TabsList>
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
                  size="default"
                  variant={bldCat === 'all' ? 'default' : 'outline'}
                  onClick={() => setBldCat('all')}
                >
                  全部
                </Button>
                {BUILDING_CATEGORY_ORDER.map((cat) => (
                  <Button
                    key={cat}
                    size="default"
                    variant={bldCat === cat ? 'default' : 'outline'}
                    onClick={() => setBldCat(cat)}
                  >
                    {CATEGORY_STYLES[cat].label}
                  </Button>
                ))}
              </>
            ) : (
              <>
                <Button
                  size="default"
                  variant={itemCat === 'all' ? 'default' : 'outline'}
                  onClick={() => setItemCat('all')}
                >
                  全部
                </Button>
                {ITEM_CATEGORY_ORDER.map((cat) => (
                  <Button
                    key={cat}
                    size="default"
                    variant={itemCat === cat ? 'default' : 'outline'}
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

      {/* 主区域：左侧卡片网格 + 右侧固定宽度的原寸细节面板 */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        <ScrollArea className="flex-1">
          <div className="p-4">
            {tab === 'buildings' ? (
              <BuildingCardGrid
                buildings={filteredBuildings}
                selectedId={activeBuilding?.id ?? null}
                onSelect={setSelectedBuilding}
              />
            ) : (
              <ItemCardGrid
                items={filteredItems}
                selectedId={activeItem?.id ?? null}
                onSelect={setSelectedItem}
              />
            )}
          </div>
        </ScrollArea>

        <AssetDetailDrawer building={activeBuilding} item={activeItem} />
      </div>
    </div>
  );
}
