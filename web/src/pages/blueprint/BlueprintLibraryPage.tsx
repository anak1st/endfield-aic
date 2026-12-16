/**
 * 蓝图库全屏页（`/blueprints`）：
 *
 * 蓝图按来源只分 `builtin`（内置）与 `user`（用户），按来源、标签（含地区标签）与关键词平铺筛选，
 * 右侧栏常驻展示基础规格、标签与建议项并进入单图预览。
 */

import { Dialog } from 'radix-ui';
import {
  AlertTriangle,
  Eye,
  Layers,
  Map as MapIcon,
  RefreshCw,
  Search,
  Trash2,
  X,
} from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { useNavigate } from 'react-router';
import {
  type BlueprintSort,
  type BlueprintSourceFilter,
  blueprintDisplayName,
  collectBlueprintTags,
  filterAndSortBlueprints,
} from '@/domain/blueprintLibrary';
import { itemIconUrl } from '@/domain/catalog';
import { BUILDING_MAP, ITEM_MAP, REGION_MAP } from '@/domain/catalogData';
import type {
  BlueprintIcon,
  BlueprintSource,
  BlueprintSummary,
} from '@/domain/types';
import { ASSET_STAGE_STYLE } from '@/pages/gallery/AssetImage';
import { blueprintDetailPath } from '@/shell/routes';
import { usePageBack } from '@/shell/usePageBack';
import { Z_LAYER } from '@/ui/layers';
import { blueprintKey, useBlueprintStore } from '@/store/blueprintStore';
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

interface SelectedKey {
  source: BlueprintSource;
  id: string;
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
  entry,
  active,
  onSelect,
  onOpenPreview,
}: {
  entry: BlueprintSummary;
  active: boolean;
  onSelect: () => void;
  onOpenPreview: () => void;
}) {
  const displayName = blueprintDisplayName(entry);
  return (
    <button
      type="button"
      onClick={onSelect}
      onDoubleClick={onOpenPreview}
      title={`${displayName} (${entry.width}×${entry.height})`}
      className={`group flex flex-col items-center gap-2 rounded-[2px] border bg-card p-3 text-center transition-colors cursor-pointer ${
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
          className={`absolute left-1 top-1 px-1 text-3xs leading-4 ${
            entry.source === 'user'
              ? 'bg-signal/85 font-medium text-foreground'
              : 'bg-card/90 text-muted-foreground'
          }`}
        >
          {entry.source === 'user' ? '自建' : '内置'}
        </span>
        <BlueprintTileGlyph icon={entry.info?.icon} />
        {!entry.valid && (
          <span
            className="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-destructive"
            title={entry.error ?? '蓝图文件校验存在错误'}
          />
        )}
        <span className="font-mono absolute bottom-1 right-1 bg-card/90 px-1 text-3xs text-muted-foreground">
          {entry.width}×{entry.height}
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
  const [selected, setSelected] = useState<SelectedKey | null>(null);
  const [sourceFilter, setSourceFilter] =
    useState<BlueprintSourceFilter>('all');
  const [tagFilter, setTagFilter] = useState<string>('all');
  const [sortBy, setSortBy] = useState<BlueprintSort>('default');
  const [query, setQuery] = useState<string>('');

  const entries = useBlueprintStore((s) => s.entries);
  const loading = useBlueprintStore((s) => s.listLoading);
  const error = useBlueprintStore((s) => s.listError);
  const actionError = useBlueprintStore((s) => s.actionError);
  const clearActionError = useBlueprintStore((s) => s.clearActionError);
  const loadBlueprints = useBlueprintStore((s) => s.loadBlueprints);
  const removeUserBlueprint = useBlueprintStore((s) => s.removeUserBlueprint);
  const [deleteTarget, setDeleteTarget] = useState<{
    id: string;
    name: string;
  } | null>(null);
  const [deleting, setDeleting] = useState(false);

  const handleConfirmDelete = async () => {
    if (!deleteTarget) return;
    setDeleting(true);
    const ok = await removeUserBlueprint(deleteTarget.id);
    setDeleting(false);
    setDeleteTarget(null);
    if (ok) {
      setSelected(null);
    }
  };

  useEffect(() => {
    void loadBlueprints();
  }, [loadBlueprints]);

  const allTags = useMemo(() => collectBlueprintTags(entries), [entries]);
  const activeTagFilter =
    tagFilter === 'all' || allTags.includes(tagFilter) ? tagFilter : 'all';

  const tagOptions = useMemo<SelectOption[]>(
    () => [
      { value: 'all', label: '全部标签' },
      ...allTags.map((tag) => ({ value: tag, label: tag })),
    ],
    [allTags],
  );

  const filtered = useMemo(
    () =>
      filterAndSortBlueprints(entries, {
        source: sourceFilter,
        tag: activeTagFilter,
        query,
        sort: sortBy,
      }),
    [entries, sourceFilter, activeTagFilter, query, sortBy],
  );

  const selectedEntry = selected
    ? filtered.find(
        (item) => item.source === selected.source && item.id === selected.id,
      )
    : undefined;

  const hasFilter =
    sourceFilter !== 'all' ||
    activeTagFilter !== 'all' ||
    query.trim().length > 0;
  const builtinCount = entries.filter((e) => e.source === 'builtin').length;
  const userCount = entries.filter((e) => e.source === 'user').length;
  const invalidCount = entries.filter((e) => !e.valid).length;

  const resetFilters = () => {
    setSourceFilter('all');
    setTagFilter('all');
    setQuery('');
  };

  const openPreview = (source: BlueprintSource, id: string) => {
    navigate(blueprintDetailPath(source, id));
  };

  const intendedLabel = (() => {
    const scope = selectedEntry?.intended;
    if (!scope) return '通用（不限基地）';
    const reg = REGION_MAP.get(scope.region);
    const base = reg?.bases.find((b) => b.zone === scope.zone);
    if (reg && base) return `${reg.name} · ${base.zone_name}`;
    return `${scope.region} / ${scope.zone}`;
  })();

  const specs: KVEntry[] = selectedEntry
    ? [
        {
          label: '来源',
          value:
            selectedEntry.source === 'user' ? '用户自建' : '内置（只读）',
        },
        { label: '文件标识', value: selectedEntry.id, mono: true },
        {
          label: '包围盒尺寸',
          value: `${selectedEntry.width} × ${selectedEntry.height}`,
          mono: true,
        },
        {
          label: '建筑数量',
          value: `${selectedEntry.building_count}`,
          mono: true,
        },
        {
          label: '传送带段',
          value: `${selectedEntry.belt_segments}`,
          mono: true,
        },
        {
          label: '高架管道段',
          value:
            selectedEntry.pipe_segments > 0
              ? `${selectedEntry.pipe_segments}`
              : '—',
          mono: true,
        },
        {
          label: '建议适用',
          value: intendedLabel,
        },
        {
          label: '核心位置建议',
          value: selectedEntry.has_core_suggestion ? '已标注' : '无',
        },
        {
          label: '结构校验',
          value: selectedEntry.valid ? '通过' : '存在错误',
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
            onClick={() => void loadBlueprints(true)}
            title="重新扫描 builtin 与 user 蓝图目录"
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

        {allTags.length > 0 && (
          <Select
            value={activeTagFilter}
            options={tagOptions}
            onValueChange={setTagFilter}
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
            placeholder="搜索蓝图名、ID 或标签..."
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

      {actionError && (
        <div className="flex items-center justify-between gap-3 border-b border-destructive/30 bg-destructive/5 px-5 py-2 text-xs text-destructive">
          <span>{actionError}</span>
          <button
            type="button"
            aria-label="关闭提示"
            onClick={clearActionError}
            className="text-muted-foreground hover:text-foreground cursor-pointer"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      )}

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <ScrollArea className="flex-1">
          <div className="space-y-4 p-5">
            {error ? (
              <div className="flex h-64 flex-col items-center justify-center gap-3 text-center">
                <p className="text-xs text-muted-foreground select-text">
                  {error}
                </p>
                <Button
                  variant="outline"
                  onClick={() => void loadBlueprints(true)}
                >
                  <RefreshCw className="h-3.5 w-3.5" />
                  <span>重新加载</span>
                </Button>
              </div>
            ) : entries.length === 0 ? (
              <div className="flex h-64 items-center justify-center font-mono text-xs text-muted-foreground">
                {loading ? 'LOADING BLUEPRINTS...' : '暂无可用蓝图'}
              </div>
            ) : filtered.length === 0 ? (
              <div className="flex h-64 flex-col items-center justify-center gap-3 text-xs text-muted-foreground">
                <span>
                  {sourceFilter === 'user' &&
                  !query.trim() &&
                  activeTagFilter === 'all'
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
              <div className="grid grid-cols-3 gap-3 sm:grid-cols-4 md:grid-cols-5 lg:grid-cols-6 xl:grid-cols-8">
                {filtered.map((entry) => (
                  <BlueprintIconTile
                    key={blueprintKey(entry.source, entry.id)}
                    entry={entry}
                    active={
                      selected?.source === entry.source &&
                      selected.id === entry.id
                    }
                    onSelect={() =>
                      setSelected({ source: entry.source, id: entry.id })
                    }
                    onOpenPreview={() => {
                      if (entry.valid) openPreview(entry.source, entry.id);
                    }}
                  />
                ))}
              </div>
            )}
          </div>
        </ScrollArea>

        {/* 右侧检视侧边栏永远常驻 */}
        <SidePanel
          contentKey={
            selectedEntry
              ? blueprintKey(selectedEntry.source, selectedEntry.id)
              : 'standby'
          }
        >
          {selectedEntry ? (
            <div className="flex h-full flex-col">
              <header className="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
                <div className="flex min-w-0 items-center gap-2.5">
                  <div className="grid h-10 w-10 shrink-0 place-items-center border border-border bg-background">
                    <BlueprintTileGlyph
                      icon={selectedEntry.info?.icon}
                      sizeClass="h-7 w-7"
                    />
                  </div>
                  <div className="min-w-0">
                    <div className="truncate text-sm font-semibold text-foreground">
                      {blueprintDisplayName(selectedEntry)}
                    </div>
                    <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground select-text">
                      {selectedEntry.source} / {selectedEntry.id}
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
                  {selectedEntry.error && (
                    <div className="border border-destructive/30 bg-destructive/5 px-3 py-2 text-xs text-destructive select-text">
                      {selectedEntry.error}
                    </div>
                  )}
                  {selectedEntry.info?.description && (
                    <p className="text-xs leading-relaxed text-muted-foreground">
                      {selectedEntry.info.description}
                    </p>
                  )}
                  {selectedEntry.info?.tags &&
                    selectedEntry.info.tags.length > 0 && (
                      <div className="flex flex-wrap gap-1.5">
                        {selectedEntry.info.tags.map((tag) => (
                          <button
                            key={tag}
                            type="button"
                            onClick={() =>
                              setTagFilter(tagFilter === tag ? 'all' : tag)
                            }
                            title={`按标签「${tag}」筛选`}
                            className="cursor-pointer"
                          >
                            <Badge
                              variant={
                                activeTagFilter === tag
                                  ? 'default'
                                  : 'secondary'
                              }
                            >
                              {tag}
                            </Badge>
                          </button>
                        ))}
                      </div>
                    )}
                  <Section title="基础信息">
                    <KVGrid entries={specs} />
                  </Section>
                </div>
              </ScrollArea>

              <footer className="flex items-center gap-2 border-t border-border p-4">
                <Button
                  size="default"
                  variant="default"
                  disabled={!selectedEntry.valid}
                  className="h-8 flex-1"
                  onClick={() =>
                    openPreview(selectedEntry.source, selectedEntry.id)
                  }
                >
                  <Eye className="h-3.5 w-3.5" />
                  <span>打开预览</span>
                </Button>
                {selectedEntry.source === 'user' && (
                  <Button
                    size="icon"
                    variant="outline"
                    disabled={deleting}
                    title="删除用户蓝图"
                    aria-label="删除用户蓝图"
                    className="h-8 w-8 text-destructive hover:border-destructive/60"
                    onClick={() => {
                      clearActionError();
                      setDeleteTarget({
                        id: selectedEntry.id,
                        name: blueprintDisplayName(selectedEntry),
                      });
                    }}
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </Button>
                )}
              </footer>
            </div>
          ) : (
            <PanelEmptyState
              code="LIBRARY // STANDBY"
              icon={Layers}
              title="等待选择蓝图"
              description="蓝图按来源只分内置与用户，可按标签筛选并在游戏中放置到任意真实地图。"
              metricsTitle="SUMMARY // 本地蓝图库"
              metrics={[
                {
                  label: '内置 / 用户',
                  value: `${builtinCount} / ${userCount}`,
                  mono: true,
                },
                {
                  label: '当前显示',
                  value: hasFilter
                    ? `${filtered.length} / ${entries.length} 张`
                    : `${entries.length} 张`,
                  mono: true,
                },
                {
                  label: '结构校验',
                  value:
                    invalidCount > 0 ? `${invalidCount} 份损坏` : '全部通过',
                },
              ]}
            />
          )}
        </SidePanel>
      </div>

      {/* 删除用户蓝图二次确认弹窗 */}
      <Dialog.Root
        open={deleteTarget !== null}
        onOpenChange={(open) => {
          if (!open && !deleting) setDeleteTarget(null);
        }}
      >
        <Dialog.Portal>
          <Dialog.Overlay
            className={`fixed inset-0 ${Z_LAYER.ENTITY_DIALOG} bg-foreground/25 backdrop-blur-[1px]`}
          />
          <Dialog.Content
            aria-describedby={undefined}
            className={`fixed left-1/2 top-1/2 ${Z_LAYER.ENTITY_DIALOG} w-full max-w-sm -translate-x-1/2 -translate-y-1/2 border border-border bg-card p-5 shadow-lg focus-visible:outline-none`}
          >
            <div className="flex items-center gap-2 text-destructive">
              <AlertTriangle className="h-4 w-4 shrink-0" />
              <Dialog.Title className="text-sm font-semibold text-foreground">
                删除用户蓝图
              </Dialog.Title>
            </div>

            <p className="mt-3 text-xs leading-relaxed text-muted-foreground">
              确认永久删除用户蓝图「{deleteTarget?.name ?? ''}」？删除后无法恢复。
            </p>

            <div className="mt-5 flex justify-end gap-2">
              <Button
                size="default"
                variant="outline"
                disabled={deleting}
                onClick={() => setDeleteTarget(null)}
              >
                取消
              </Button>
              <Button
                size="default"
                variant="default"
                disabled={deleting}
                className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                onClick={() => void handleConfirmDelete()}
              >
                <Trash2 className="h-3.5 w-3.5" />
                <span>确认删除</span>
              </Button>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>
    </div>
  );
}
