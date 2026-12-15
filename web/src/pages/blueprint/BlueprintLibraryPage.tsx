/**
 * 蓝图库全屏页（`/blueprints`）：按来源、地区与关键词筛选蓝图，右侧栏查看基础信息并进入预览。
 */

import { Eye, Layers, Map as MapIcon, RefreshCw, Search, X } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { useNavigate } from 'react-router';
import {
  type BlueprintSort,
  type BlueprintSourceFilter,
  blueprintDisplayName,
  filterAndSortBlueprintRegions,
} from '@/domain/blueprintLibrary';
import { itemIconUrl } from '@/domain/catalog';
import { BUILDING_MAP, ITEM_MAP } from '@/domain/catalogData';
import type {
  BlueprintBaseSummary,
  BlueprintIcon,
  BlueprintRegionSummary,
  BlueprintSource,
} from '@/domain/types';
import { ASSET_STAGE_STYLE } from '@/pages/gallery/AssetImage';
import { blueprintDetailPath } from '@/shell/routes';
import { usePageBack } from '@/shell/usePageBack';
import { useBlueprintStore } from '@/store/blueprintStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { PageHeader } from '@/ui/PageHeader';
import { PanelEmptyState } from '@/ui/PanelEmptyState';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import { Select, type SelectOption } from '@/ui/Select';
import { SidePanel } from '@/ui/SidePanel';
import { Tabs, TabsList, TabsTrigger } from '@/ui/Tabs';

interface SelectedBlueprint {
  region: string;
  zone: string;
}

interface BlueprintIconTileProps {
  base: BlueprintBaseSummary;
  active: boolean;
  onSelect: () => void;
  onOpenEditor: () => void;
}

function BlueprintTileGlyph({
  icon,
  sizeClass = 'h-12 w-12',
}: {
  icon?: BlueprintIcon;
  sizeClass?: string;
}) {
  if (icon && 'item' in icon) {
    const label = ITEM_MAP.get(icon.item)?.name ?? icon.item;
    return (
      <img
        src={itemIconUrl(icon.item)}
        alt={label}
        className={`${sizeClass} object-contain`}
        draggable={false}
      />
    );
  }
  if (icon && 'building' in icon) {
    const label = BUILDING_MAP.get(icon.building)?.name ?? icon.building;
    return (
      <BuildingIcon
        buildingId={icon.building}
        alt={label}
        className={`${sizeClass} object-contain`}
      />
    );
  }
  return (
    <MapIcon className="h-6 w-6 text-muted-foreground transition-colors group-hover:text-foreground" />
  );
}

function BlueprintIconTile({
  base,
  active,
  onSelect,
  onOpenEditor,
}: BlueprintIconTileProps) {
  const displayName = blueprintDisplayName(base);
  const source: BlueprintSource = base.source ?? 'builtin';
  return (
    <button
      type="button"
      onClick={onSelect}
      onDoubleClick={onOpenEditor}
      title={`${displayName} (${base.width}×${base.height})`}
      className={`group flex flex-col items-center gap-2 border bg-card p-3 text-center transition-colors cursor-pointer ${
        active
          ? 'border-foreground shadow-[inset_0_0_0_1.5px_var(--signal)]'
          : 'border-border hover:border-foreground/45'
      }`}
    >
      <div
        className="relative grid h-20 w-20 place-items-center"
        style={ASSET_STAGE_STYLE}
      >
        <span
          className={`absolute left-1 top-1 px-1 text-[10px] leading-tight ${
            source === 'user'
              ? 'bg-signal/85 font-medium text-foreground'
              : 'bg-card/90 text-muted-foreground'
          }`}
        >
          {source === 'user' ? '自建' : '内置'}
        </span>
        <BlueprintTileGlyph icon={base.info?.icon} />
        {!base.valid && (
          <span
            className="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-destructive"
            title="静态校验存在错误"
          />
        )}
        <span className="font-mono absolute bottom-1 right-1 bg-card/90 px-1 text-3xs text-muted-foreground">
          {base.width}×{base.height}
        </span>
      </div>

      <span className="w-full truncate text-xs font-medium text-foreground">
        {displayName}
      </span>
    </button>
  );
}

/** 蓝图库排序选项。 */
const SORT_OPTIONS: SelectOption[] = [
  { value: 'default', label: '默认顺序' },
  { value: 'name', label: '按名称' },
  { value: 'size', label: '按规模' },
];

export function BlueprintLibraryPage() {
  const navigate = useNavigate();
  const { backLabel, onBack } = usePageBack();
  const [selected, setSelected] = useState<SelectedBlueprint | null>(null);
  const [sourceFilter, setSourceFilter] = useState<BlueprintSourceFilter>('all');
  const [regionFilter, setRegionFilter] = useState<string>('all');
  const [sortBy, setSortBy] = useState<BlueprintSort>('default');
  const [query, setQuery] = useState<string>('');

  const availableRegions = useBlueprintStore((s) => s.availableRegions);
  const loading = useBlueprintStore((s) => s.regionsLoading);
  const error = useBlueprintStore((s) => s.regionsError);
  const loadRegions = useBlueprintStore((s) => s.loadRegions);

  useEffect(() => {
    void loadRegions();
  }, [loadRegions]);

  // 地区列表更新后，若已选地区不存在则回到全部地区
  const activeRegionFilter =
    regionFilter === 'all' ||
    availableRegions.some((r) => r.region === regionFilter)
      ? regionFilter
      : 'all';

  const regionOptions = useMemo<SelectOption[]>(
    () => [
      { value: 'all', label: '全部地区' },
      ...availableRegions.map((region) => ({
        value: region.region,
        label: region.name,
      })),
    ],
    [availableRegions],
  );

  const filteredRegions = useMemo(
    () =>
      filterAndSortBlueprintRegions(availableRegions, {
        source: sourceFilter,
        regionId: activeRegionFilter,
        query,
        sort: sortBy,
      }),
    [availableRegions, sourceFilter, activeRegionFilter, query, sortBy],
  );

  const selectedRegion: BlueprintRegionSummary | undefined = selected
    ? filteredRegions.find((item) => item.region === selected.region)
    : undefined;
  const selectedBase: BlueprintBaseSummary | undefined =
    selectedRegion?.bases.find((base) => base.zone === selected?.zone);

  const totalBases = availableRegions.reduce(
    (sum, region) => sum + region.bases.length,
    0,
  );
  const filteredBases = filteredRegions.reduce(
    (sum, region) => sum + region.bases.length,
    0,
  );
  const hasFilter =
    sourceFilter !== 'all' ||
    activeRegionFilter !== 'all' ||
    query.trim().length > 0;
  const totalErrors = availableRegions.reduce(
    (sum, region) => sum + region.error_count,
    0,
  );

  const resetFilters = () => {
    setSourceFilter('all');
    setRegionFilter('all');
    setQuery('');
  };

  const openEditor = (region: string, zone: string) => {
    navigate(blueprintDetailPath(region, zone));
  };

  const selectedSource: BlueprintSource = selectedBase?.source ?? 'builtin';
  const specs: KVEntry[] = selectedBase
    ? [
        {
          label: '来源',
          value: selectedSource === 'user' ? '用户自建' : '内置（只读）',
        },
        { label: '地区', value: selectedRegion?.name ?? selectedBase.zone_name },
        { label: '区域标识', value: selectedBase.zone, mono: true },
        {
          label: '碰撞占地',
          value: `${selectedBase.width} × ${selectedBase.height}`,
          mono: true,
        },
        { label: '建筑数量', value: `${selectedBase.building_count}`, mono: true },
        { label: '传送带段', value: `${selectedBase.belt_segments}`, mono: true },
        {
          label: '高架管道段',
          value:
            selectedBase.pipe_segments > 0
              ? `${selectedBase.pipe_segments}`
              : '—',
          mono: true,
        },
        {
          label: '静态校验',
          value: selectedBase.valid ? '通过' : '存在错误',
        },
        {
          label: '管道支持',
          value: selectedRegion?.supports_pipes ? '是' : '否',
        },
      ]
    : [];

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background">
      <PageHeader
        backLabel={backLabel}
        onBack={onBack}
        title="蓝图库"
        actions={
          <Button
            size="default"
            variant="outline"
            disabled={loading}
            onClick={() => void loadRegions(true)}
            title="重新扫描本地蓝图"
          >
            <RefreshCw
              className={`h-3.5 w-3.5 ${loading ? 'animate-spin' : ''}`}
            />
            <span>刷新</span>
          </Button>
        }
      >
        <Tabs
          className="shrink-0"
          value={sourceFilter}
          onValueChange={(v) => setSourceFilter(v as BlueprintSourceFilter)}
        >
          <TabsList>
            <TabsTrigger value="all">全部</TabsTrigger>
            <TabsTrigger value="builtin">内置</TabsTrigger>
            <TabsTrigger value="user">用户</TabsTrigger>
          </TabsList>
        </Tabs>

        {availableRegions.length > 1 && (
          <Select
            value={activeRegionFilter}
            options={regionOptions}
            onValueChange={setRegionFilter}
          />
        )}

        <Select
          value={sortBy}
          options={SORT_OPTIONS}
          onValueChange={(v) => setSortBy(v as BlueprintSort)}
        />

        <div className="relative ml-auto flex items-center">
          <Search className="pointer-events-none absolute left-2 h-3.5 w-3.5 text-muted-foreground" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="搜索蓝图名、区域或标签..."
            aria-label="搜索蓝图"
            className="h-7 w-44 rounded-[2px] border border-border bg-background pl-7 pr-6 text-xs text-foreground outline-none focus:border-foreground/50 lg:w-52"
          />
          {query && (
            <button
              type="button"
              aria-label="清空搜索关键词"
              title="清空搜索"
              onClick={() => setQuery('')}
              className="absolute right-1.5 text-muted-foreground hover:text-foreground cursor-pointer"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </PageHeader>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <ScrollArea className="flex-1">
          <div className="space-y-6 p-5">
            {error ? (
              <div className="flex h-64 flex-col items-center justify-center gap-3 text-center">
                <p className="text-xs text-muted-foreground select-text">
                  {error}
                </p>
                <Button variant="outline" onClick={() => void loadRegions(true)}>
                  <RefreshCw className="h-3.5 w-3.5" />
                  <span>重新加载</span>
                </Button>
              </div>
            ) : availableRegions.length === 0 ? (
              <div className="flex h-64 items-center justify-center font-mono text-xs text-muted-foreground">
                {loading ? 'LOADING BLUEPRINTS...' : '暂无可用蓝图'}
              </div>
            ) : filteredRegions.length === 0 ? (
              <div className="flex h-64 flex-col items-center justify-center gap-3 text-xs text-muted-foreground">
                <span>
                  {sourceFilter === 'user' && !query.trim() && activeRegionFilter === 'all'
                    ? '暂无用户自建蓝图'
                    : '当前筛选下没有匹配的蓝图'}
                </span>
                {hasFilter && (
                  <Button variant="outline" size="sm" onClick={resetFilters}>
                    <span>重置筛选</span>
                  </Button>
                )}
              </div>
            ) : (
              filteredRegions.map((region) => (
                <section key={region.region}>
                  <header className="mb-3 flex items-center gap-2">
                    <span className="text-xs font-semibold text-foreground">
                      {region.name}
                    </span>
                    <Badge
                      variant={region.supports_pipes ? 'outline' : 'secondary'}
                    >
                      {region.supports_pipes ? '支持管道' : '无管道'}
                    </Badge>
                    {region.error_count > 0 && (
                      <Badge variant="destructive">
                        {region.error_count} 错误
                      </Badge>
                    )}
                  </header>

                  {region.error ? (
                    <div className="border border-destructive/30 bg-destructive/5 px-3 py-2.5 text-xs text-destructive select-text">
                      该地区蓝图加载失败（不影响其他地区）：{region.error}
                    </div>
                  ) : (
                    <div className="grid grid-cols-3 gap-3 sm:grid-cols-4 md:grid-cols-5 lg:grid-cols-6 xl:grid-cols-8">
                      {region.bases.map((base) => (
                        <BlueprintIconTile
                          key={base.zone}
                          base={base}
                          active={
                            selected?.region === region.region &&
                            selected.zone === base.zone
                          }
                          onSelect={() =>
                            setSelected({
                              region: region.region,
                              zone: base.zone,
                            })
                          }
                          onOpenEditor={() =>
                            openEditor(region.region, base.zone)
                          }
                        />
                      ))}
                    </div>
                  )}
                </section>
              ))
            )}
          </div>
        </ScrollArea>

        {/* 右侧检视侧边栏永远常驻；默认无选中时显示工业终端待机空态 */}
        <SidePanel
          contentKey={
            selectedBase && selected
              ? `${selected.region}:${selected.zone}`
              : 'standby'
          }
        >
          {selectedBase && selected ? (
            <div className="flex h-full flex-col">
              <header className="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
                <div className="flex min-w-0 items-center gap-2.5">
                  <div className="grid h-10 w-10 shrink-0 place-items-center border border-border bg-background">
                    <BlueprintTileGlyph
                      icon={selectedBase.info?.icon}
                      sizeClass="h-7 w-7"
                    />
                  </div>
                  <div className="min-w-0">
                    <div className="truncate text-sm font-semibold text-foreground">
                      {selectedBase.info?.name || selectedBase.base_name}
                    </div>
                    <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground select-text">
                      {selectedRegion?.name} / {selectedBase.zone_name}
                    </div>
                  </div>
                </div>
                <Button
                  size="icon-sm"
                  variant="ghost"
                  title="取消选中"
                  aria-label="取消选中蓝图"
                  onClick={() => setSelected(null)}
                >
                  <X className="h-3.5 w-3.5" />
                </Button>
              </header>

              <ScrollArea className="min-h-0 flex-1">
                <div className="space-y-4 p-4">
                  {selectedBase.info?.description && (
                    <p className="text-xs leading-relaxed text-muted-foreground">
                      {selectedBase.info.description}
                    </p>
                  )}
                  {selectedBase.info?.tags &&
                    selectedBase.info.tags.length > 0 && (
                      <div className="flex flex-wrap gap-1.5">
                        {selectedBase.info.tags.map((tag) => (
                          <Badge key={tag} variant="secondary">
                            {tag}
                          </Badge>
                        ))}
                      </div>
                    )}
                  <Section title="基础信息">
                    <KVGrid entries={specs} />
                  </Section>
                </div>
              </ScrollArea>

              <footer className="border-t border-border p-4">
                <Button
                  size="default"
                  variant="default"
                  className="h-8 w-full"
                  onClick={() => openEditor(selected.region, selected.zone)}
                >
                  <Eye className="h-3.5 w-3.5" />
                  <span>打开预览与编辑</span>
                </Button>
              </footer>
            </div>
          ) : (
            <PanelEmptyState
              code="LIBRARY // STANDBY"
              icon={Layers}
              title="等待选择蓝图"
              description="点击左侧任意蓝图图标查看基础规格，双击或点击底部按钮进入预览与编辑。"
              metricsTitle="SUMMARY // 本地蓝图库"
              metrics={[
                {
                  label: '覆盖地区',
                  value: `${availableRegions.length} 个`,
                  mono: true,
                },
                {
                  label: '蓝图总数',
                  value: hasFilter
                    ? `${filteredBases} / ${totalBases} 张`
                    : `${totalBases} 张`,
                  mono: true,
                },
                {
                  label: '静态校验',
                  value: totalErrors > 0 ? `${totalErrors} 处错误` : '全部通过',
                },
              ]}
            />
          )}
        </SidePanel>
      </div>
    </div>
  );
}
