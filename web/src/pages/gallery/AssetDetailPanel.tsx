/**
 * 素材图鉴右侧常驻检视面板：
 * - 未选中目标时展示终末地工业终端待机空态与收录概况；
 * - 选中建筑或物品时展示 128px 识别预览、两列规格、端口与一跳配方，放大对照走全屏灯箱。
 */

import { BookOpen, GitFork, Maximize2, TableProperties, X } from 'lucide-react';
import { useState } from 'react';
import { useNavigate } from 'react-router';
import {
  ITEM_CATEGORY_LABELS,
  buildingIconUrl,
  hasBuildingUiIcon,
  itemMatterZh,
  itemIconUrl,
} from '@/domain/view/catalogDisplay';
import { candidateRecipesForItem } from '@/domain/production/itemTree';
import { modeZh } from '@/domain/view/palette';
import { recipesForBuilding, type RecipeIndex } from '@/domain/production/recipes';
import type { BuildingDef, ItemDef, RecipeDef } from '@/domain/model/catalog';
import { PortGroups } from '@/features/entity/PortGroups';
import { ItemRecipeSections } from '@/features/recipe/ItemRecipeSections';
import {
  EMPTY_BUILDING_RECIPES,
  RecipeList,
} from '@/features/recipe/RecipeList';
import { PLAN_PATH } from '@/app/routes';
import { openItemChain } from '@/store/entityNavStore';
import type { GalleryTab } from '@/store/galleryStore';
import { usePlanStore } from '@/store/planStore';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { PanelEmptyState } from '@/ui/PanelEmptyState';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import { ASSET_STAGE_STYLE, AssetImage } from '@/ui/AssetImage';
import { AssetZoomOverlay, type ZoomEntry } from './AssetZoomOverlay';
import { RecipeDetailBody } from './RecipeDetailBody';
import { VectorPreviewImage } from './VectorPreviewImage';

interface AssetDetailPanelProps {
  tab: GalleryTab;
  filteredCount: number;
  totalCount: number;
  building: BuildingDef | null;
  item: ItemDef | null;
  recipe: RecipeDef | null;
  recipeIndex: RecipeIndex;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  onClearSelection: () => void;
  onPickItem: (itemId: string) => void;
  onOpenRecipe: (recipeId: string) => void;
  onOpenBuilding: (buildingId: string) => void;
}

/** 建筑预览页签。 */
type PreviewTab = 'icon' | 'vector';

/** 侧栏预览高度（px）。 */
const PREVIEW_HEIGHT = 128;

/** 图鉴中每类配方的默认展示条数。 */
const RECIPE_LIMIT = 2;

const PREVIEW_TABS: { key: PreviewTab; label: string }[] = [
  { key: 'icon', label: '图标' },
  { key: 'vector', label: '结构' },
];

export function AssetDetailPanel({
  tab: galleryTab,
  filteredCount,
  totalCount,
  building,
  item,
  recipe,
  recipeIndex,
  itemMap,
  buildingMap,
  onClearSelection,
  onPickItem,
  onOpenRecipe,
  onOpenBuilding,
}: AssetDetailPanelProps) {
  const navigate = useNavigate();
  const seedForItem = usePlanStore((s) => s.seedForItem);
  const [previewTab, setPreviewTab] = useState<PreviewTab>('icon');
  const [zoomed, setZoomed] = useState(false);

  if (!building && !item && !recipe) {
    const viewLabel =
      galleryTab === 'buildings'
        ? '建筑设备'
        : galleryTab === 'items'
          ? '工业物品'
          : '工业配方';
    const targetNoun =
      galleryTab === 'buildings'
        ? '建筑'
        : galleryTab === 'items'
          ? '物品'
          : '配方';
    return (
      <PanelEmptyState
        code="ARCHIVE // STANDBY"
        icon={BookOpen}
        title={filteredCount === 0 ? '未匹配到素材' : '等待选择检视目标'}
        description={
          filteredCount === 0
            ? '调整分类或清空关键词后，点击任意卡片查看完整规格与配方。'
            : `点击左侧任意${targetNoun}卡片，在此展开规格、端口与关联信息。`
        }
        metricsTitle="CATALOG // 收录概况"
        metrics={[
          { label: '当前视图', value: viewLabel },
          {
            label: '筛选命中',
            value: `${filteredCount} / ${totalCount}`,
            mono: true,
          },
          galleryTab === 'recipes'
            ? {
                label: '涉及设备',
                value: `${recipeIndex.byBuilding.size} 种`,
                mono: true,
              }
            : {
                label: '全量配方',
                value: `${recipeIndex.all.length} 条`,
                mono: true,
              },
        ]}
      />
    );
  }

  const buildingRecipes = building
    ? recipesForBuilding(recipeIndex, building.id)
    : [];

  const buildingEntries: ZoomEntry[] = building
    ? [
        ...(hasBuildingUiIcon(building.id)
          ? [{ key: 'icon', label: '图标', src: buildingIconUrl(building.id) }]
          : []),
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
      ]
    : [];

  const buildingSpecs: KVEntry[] = building
    ? [
        {
          label: '碰撞占地',
          value: `${building.width} × ${building.height}`,
          mono: true,
        },
        { label: '引入版本', value: building.introduced_in, mono: true },
        { label: '运行模式', value: building.modes.map(modeZh).join(' / ') },
      ]
    : [];

  const itemSpecs: KVEntry[] = item
    ? [
        { label: '官方分类', value: ITEM_CATEGORY_LABELS[item.category] },
        { label: '物态', value: itemMatterZh(item.matter) },
      ]
    : [];

  return (
    <div className="flex h-full w-full flex-col">
      <div className="flex items-start justify-between gap-2 border-b border-border px-3 py-2">
        <div className="min-w-0">
          <h3 className="truncate text-sm font-semibold text-foreground">
            {building?.name ?? item?.name ?? recipe?.name}
          </h3>
          <p className="font-mono truncate text-3xs text-muted-foreground select-text">
            {building?.id ?? item?.id ?? recipe?.id}
          </p>
        </div>
        <Button
          size="icon-sm"
          variant="ghost"
          title="取消选中"
          aria-label="取消选中"
          onClick={onClearSelection}
        >
          <X className="h-3.5 w-3.5" />
        </Button>
      </div>

      <ScrollArea className="flex-1">
        <div className="space-y-4 p-3">
          {building ? (
            <>
              <section>
                <div
                  className="flex items-center justify-center p-2"
                  style={{ height: PREVIEW_HEIGHT, ...ASSET_STAGE_STYLE }}
                >
                  {previewTab === 'icon' &&
                    (hasBuildingUiIcon(building.id) ? (
                      <AssetImage
                        src={buildingIconUrl(building.id)}
                        alt={`${building.name} 图标`}
                        className="h-full w-full object-contain"
                        fallbackText="暂无面板图标"
                      />
                    ) : (
                      <span className="font-mono text-3xs text-muted-foreground">
                        暂无面板图标
                      </span>
                    ))}
                  {previewTab === 'vector' && (
                    <VectorPreviewImage
                      building={building}
                      className="h-full w-full object-contain"
                    />
                  )}
                </div>
                <div className="mt-1.5 flex items-center gap-1.5">
                  {PREVIEW_TABS.map((entry) => (
                    <button
                      key={entry.key}
                      type="button"
                      onClick={() => setPreviewTab(entry.key)}
                      className={`inline-flex h-6 items-center rounded-[2px] border px-2 text-2xs font-medium transition-colors cursor-pointer ${
                        previewTab === entry.key
                          ? 'border-foreground bg-secondary text-foreground'
                          : 'border-border bg-card text-muted-foreground hover:bg-accent hover:text-foreground'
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

              <Section title="RECIPE // 可执行配方">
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

              {building.ports.length > 0 && (
                <Section title="PORTS // 物理端口">
                  <PortGroups ports={building.ports} variant="sidebar" />
                </Section>
              )}
            </>
          ) : item ? (
            <>
              <section>
                <div
                  className="flex items-center justify-center rounded-[2px] p-2"
                  style={{ height: PREVIEW_HEIGHT, ...ASSET_STAGE_STYLE }}
                >
                  <AssetImage
                    src={itemIconUrl(item.id)}
                    alt={item.name}
                    className="h-full w-full object-contain"
                  />
                </div>
                {candidateRecipesForItem(item.id).length > 0 && (
                  <div className="mt-2 grid grid-cols-2 gap-2">
                    <Button
                      size="default"
                      variant="outline"
                      onClick={() => openItemChain(item.id)}
                    >
                      <GitFork className="h-3.5 w-3.5" />
                      <span>横向合成树</span>
                    </Button>
                    <Button
                      size="default"
                      variant="signal"
                      onClick={() => {
                        seedForItem(item.id);
                        navigate(PLAN_PATH);
                      }}
                    >
                      <TableProperties className="h-3.5 w-3.5" />
                      <span>配方分析</span>
                    </Button>
                  </div>
                )}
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
          ) : recipe ? (
            <RecipeDetailBody
              recipe={recipe}
              itemMap={itemMap}
              buildingMap={buildingMap}
              onPickItem={onPickItem}
              onOpenBuilding={onOpenBuilding}
              onOpenItemChain={(itemId) => openItemChain(itemId)}
              onAnalyzeItem={(itemId) => {
                seedForItem(itemId);
                navigate(PLAN_PATH);
              }}
            />
          ) : null}
        </div>
      </ScrollArea>

      {building && (
        <AssetZoomOverlay
          open={zoomed}
          title={`${building.name} · 图标与结构对照`}
          entries={buildingEntries}
          onClose={() => setZoomed(false)}
        />
      )}
    </div>
  );
}
