/**
 * 素材图鉴右侧检视面板：128px 单图预览 + 两列规格 + 一跳配方，详情对照走全屏覆盖层。
 *
 * 侧栏图片只承担「识别」职责；三图对照通过「放大对照」进入 `AssetZoomOverlay`，
 * 避免面板被三张 288px 大图撑到必须滚动。
 */

import { Maximize2 } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import {
  ITEM_CATEGORY_LABELS,
  buildingIconUrl,
  buildingTopDownRefUrl,
  hasBuildingUiIcon,
  itemFormZh,
  itemIconUrl,
} from '@/domain/catalog';
import { modeZh } from '@/domain/palette';
import { recipesForBuilding, type RecipeIndex } from '@/domain/recipes';
import type { BuildingDef, ItemDef } from '@/domain/types';
import { ItemRecipeSections } from '@/features/recipe/ItemRecipeSections';
import {
  EMPTY_BUILDING_RECIPES,
  RecipeList,
} from '@/features/recipe/RecipeList';
import { AssetImage, CHECKER_BG_STYLE } from './AssetImage';
import { AssetZoomOverlay, type ZoomEntry } from './AssetZoomOverlay';
import { VectorPreviewImage } from './VectorPreviewImage';

interface AssetDetailDrawerProps {
  building: BuildingDef | null;
  item: ItemDef | null;
  recipeIndex: RecipeIndex;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  onPickItem: (itemId: string) => void;
  onOpenRecipe: (recipeId: string) => void;
  onOpenBuilding: (buildingId: string) => void;
}

/** 建筑预览页签。 */
type PreviewTab = 'icon' | 'topdown' | 'vector';

/** 侧栏预览高度（px）。 */
const PREVIEW_HEIGHT = 128;

/** 图鉴中每类配方的默认展示条数。 */
const RECIPE_LIMIT = 2;

const PREVIEW_TABS: { key: PreviewTab; label: string }[] = [
  { key: 'icon', label: '图标' },
  { key: 'vector', label: '结构' },
  { key: 'topdown', label: '俯视图参考' },
];

export function AssetDetailDrawer({
  building,
  item,
  recipeIndex,
  itemMap,
  buildingMap,
  onPickItem,
  onOpenRecipe,
  onOpenBuilding,
}: AssetDetailDrawerProps) {
  const [tab, setTab] = useState<PreviewTab>('icon');
  const [zoomed, setZoomed] = useState(false);

  const buildingRecipes = building
    ? recipesForBuilding(recipeIndex, building.id)
    : [];

  if (!building && !item) {
    return (
      <aside className="flex h-full w-full items-center justify-center px-4 text-center text-xs text-muted-foreground">
        未匹配到符合条件的素材
      </aside>
    );
  }

  const buildingEntries: ZoomEntry[] = building
    ? [
        { key: 'icon', label: '图标', src: buildingIconUrl(building.id) },
        {
          key: 'vector',
          label: '结构',
          node: (
            <VectorPreviewImage
              building={building}
              className="h-full w-full object-contain"
            />
          ),
        },
        {
          key: 'topdown',
          label: '俯视图参考',
          src: buildingTopDownRefUrl(building.id),
        },
      ]
    : [];

  const buildingSpecs: KVEntry[] = building
    ? [
        { label: '碰撞占地', value: `${building.width} × ${building.height}`, mono: true },
        { label: '引入版本', value: building.introduced_in, mono: true },
        { label: '运行模式', value: building.modes.map(modeZh).join(' / ') },
        { label: '端口数量', value: `${building.ports.length} 个`, mono: true },
      ]
    : [];

  const itemSpecs: KVEntry[] = item
    ? [
        { label: '官方分类', value: ITEM_CATEGORY_LABELS[item.category] },
        { label: '物态与堆叠', value: itemFormZh(item.form) },
      ]
    : [];

  return (
    <aside className="flex h-full w-full flex-col">
      <div className="border-b border-border px-3 py-1.5">
        <h3 className="truncate text-sm font-semibold text-foreground">
          {building?.name ?? item?.name}
        </h3>
        <p className="font-mono truncate text-3xs text-muted-foreground">
          {building?.id ?? item?.id}
        </p>
      </div>

      <ScrollArea className="flex-1">
        <div className="space-y-4 p-3">
          {building ? (
            <>
              <section>
                <div
                  className="flex items-center justify-center border border-border p-2"
                  style={{ height: PREVIEW_HEIGHT, ...CHECKER_BG_STYLE }}
                >
                  {tab === 'icon' &&
                    (hasBuildingUiIcon(building.id) ? (
                      <AssetImage
                        src={buildingIconUrl(building.id)}
                        alt={`${building.name} 图标`}
                        className="h-full w-full object-contain"
                        fallbackText="暂无面板图标"
                      />
                    ) : (
                      <span className="font-mono text-3xs text-muted-foreground">
                        不可建造 · 无面板图标
                      </span>
                    ))}
                  {tab === 'topdown' && (
                    <AssetImage
                      src={buildingTopDownRefUrl(building.id)}
                      alt={`${building.name} 俯视图`}
                      className="h-full w-full object-contain"
                      fallbackText="暂无原始俯视图"
                    />
                  )}
                  {tab === 'vector' && (
                    <VectorPreviewImage
                      building={building}
                      className="h-full w-full object-contain"
                    />
                  )}
                </div>
                <div className="mt-1 flex items-center gap-1">
                  {PREVIEW_TABS.map((entry) => (
                    <button
                      key={entry.key}
                      type="button"
                      onClick={() => setTab(entry.key)}
                      className={`border px-1.5 py-0.5 text-3xs cursor-pointer ${
                        tab === entry.key
                          ? 'border-foreground bg-secondary text-foreground'
                          : 'border-border bg-card text-muted-foreground hover:bg-accent'
                      }`}
                    >
                      {entry.label}
                    </button>
                  ))}
                  <Button
                    size="sm"
                    variant="ghost"
                    className="ml-auto"
                    onClick={() => setZoomed(true)}
                  >
                    <Maximize2 className="h-3 w-3" />
                    <span>放大对照</span>
                  </Button>
                </div>
              </section>

              <KVGrid entries={buildingSpecs} />

              <Section
                title="RECIPE // 可执行配方"
                count={buildingRecipes.length}
              >
                <RecipeList
                  key={building.id}
                  recipes={buildingRecipes}
                  itemMap={itemMap}
                  buildingMap={buildingMap}
                  limit={RECIPE_LIMIT}
                  empty={EMPTY_BUILDING_RECIPES}
                  onPickItem={onPickItem}
                  onOpenRecipe={onOpenRecipe}
                  onOpenBuilding={onOpenBuilding}
                />
              </Section>
            </>
          ) : item ? (
            <>
              <section>
                <div
                  className="flex items-center justify-center border border-border p-2"
                  style={{ height: PREVIEW_HEIGHT, ...CHECKER_BG_STYLE }}
                >
                  <AssetImage
                    src={itemIconUrl(item.id)}
                    alt={item.name}
                    className="h-full w-full object-contain"
                  />
                </div>
              </section>

              <KVGrid entries={itemSpecs} />

              <ItemRecipeSections
                key={item.id}
                itemId={item.id}
                index={recipeIndex}
                itemMap={itemMap}
                buildingMap={buildingMap}
                onPickItem={onPickItem}
                onOpenRecipe={onOpenRecipe}
                onOpenBuilding={onOpenBuilding}
                limit={RECIPE_LIMIT}
              />
            </>
          ) : null}
        </div>
      </ScrollArea>

      {zoomed && building && (
        <AssetZoomOverlay
          title={`${building.name} · 三图对照`}
          entries={buildingEntries}
          onClose={() => setZoomed(false)}
        />
      )}
    </aside>
  );
}
