/**
 * 第一层全屏悬浮层：蓝图库。
 *
 * 按地区以紧凑图标网格呈现已有蓝图；点击任意蓝图图标后右侧展开基础信息侧边栏，
 * 进一步点击进入第二层全屏「蓝图预览与编辑」悬浮层。
 */

import { Eye, Map as MapIcon, RefreshCw, X } from 'lucide-react';
import { useEffect } from 'react';
import { createPortal } from 'react-dom';
import type {
  BlueprintBaseSummary,
  BlueprintRegionSummary,
} from '@/domain/types';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useOverlayStore } from '@/store/overlayStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import { SidePanel } from '@/ui/SidePanel';
import { Z_LAYER } from '@/ui/layers';

/** 蓝图图标底纹：细网格暗示可建区。 */
const BLUEPRINT_TILE_STYLE = {
  backgroundImage:
    'linear-gradient(to right, var(--border) 1px, transparent 1px), linear-gradient(to bottom, var(--border) 1px, transparent 1px)',
  backgroundSize: '10px 10px',
};

interface BlueprintIconTileProps {
  base: BlueprintBaseSummary;
  active: boolean;
  onSelect: () => void;
  onOpenEditor: () => void;
}

function BlueprintIconTile({
  base,
  active,
  onSelect,
  onOpenEditor,
}: BlueprintIconTileProps) {
  return (
    <button
      type="button"
      onClick={onSelect}
      onDoubleClick={onOpenEditor}
      title={`${base.base_name} (${base.width}×${base.height})`}
      className={`group flex flex-col items-center gap-2 border bg-card p-3 text-center transition-colors cursor-pointer ${
        active
          ? 'border-foreground shadow-[inset_0_0_0_1.5px_var(--signal)]'
          : 'border-border hover:border-foreground/45'
      }`}
    >
      <div
        className="relative grid h-20 w-20 place-items-center border border-border bg-background"
        style={BLUEPRINT_TILE_STYLE}
      >
        <MapIcon className="h-6 w-6 text-muted-foreground transition-colors group-hover:text-foreground" />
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
        {base.base_name}
      </span>
    </button>
  );
}

export function BlueprintLibraryOverlay() {
  const open = useOverlayStore((s) => s.blueprintLibraryOpen);
  const selected = useOverlayStore((s) => s.selectedBlueprint);
  const closeLibrary = useOverlayStore((s) => s.closeBlueprintLibrary);
  const selectBlueprint = useOverlayStore((s) => s.selectBlueprint);
  const openBlueprintEditor = useOverlayStore((s) => s.openBlueprintEditor);

  const availableRegions = useBlueprintStore((s) => s.availableRegions);
  const loading = useBlueprintStore((s) => s.loading);
  const error = useBlueprintStore((s) => s.error);
  const loadRegions = useBlueprintStore((s) => s.loadRegions);
  const selectBase = useBlueprintStore((s) => s.selectBase);

  useEffect(() => {
    if (open) {
      void loadRegions();
    }
  }, [open, loadRegions]);

  // 列表刷新后若当前选中蓝图已不存在则清空选中
  useEffect(() => {
    if (!selected) return;
    const region = availableRegions.find((r) => r.region === selected.region);
    if (!region?.bases.some((b) => b.zone === selected.zone)) {
      selectBlueprint(null);
    }
  }, [availableRegions, selected, selectBlueprint]);

  if (!open) return null;

  const selectedRegion: BlueprintRegionSummary | undefined = selected
    ? availableRegions.find((item) => item.region === selected.region)
    : undefined;
  const selectedBase: BlueprintBaseSummary | undefined =
    selectedRegion?.bases.find((base) => base.zone === selected?.zone);

  const handleOpenEditor = (region: string, zone: string) => {
    openBlueprintEditor({ region, zone });
    void selectBase(region, zone);
  };

  const totalBases = availableRegions.reduce(
    (sum, region) => sum + region.bases.length,
    0,
  );

  const specs: KVEntry[] = selectedBase
    ? [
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

  return createPortal(
    <div
      role="dialog"
      aria-modal="true"
      aria-label="蓝图库"
      className={`fixed inset-0 ${Z_LAYER.BLUEPRINT_LIBRARY} flex flex-col bg-background`}
    >
      <header className="flex h-12 shrink-0 items-center justify-between gap-3 border-b border-border bg-card px-4">
        <div className="flex min-w-0 items-center gap-2.5">
          <span className="h-3.5 w-1.5 bg-signal ring-1 ring-foreground/25" />
          <h1 className="text-sm font-semibold text-foreground">蓝图库</h1>
          <span className="font-mono text-3xs text-muted-foreground">
            {availableRegions.length} 地区 / {totalBases} 蓝图
          </span>
        </div>

        <div className="flex items-center gap-2">
          <Button
            size="sm"
            variant="outline"
            onClick={() => void loadRegions(true)}
            title="重新扫描本地蓝图"
          >
            <RefreshCw className="h-3 w-3" />
            <span>刷新</span>
          </Button>
          <Button
            size="sm"
            variant="ghost"
            onClick={closeLibrary}
            title="返回游戏 (ESC)"
          >
            <X className="h-3.5 w-3.5" />
            <span>返回</span>
          </Button>
        </div>
      </header>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <ScrollArea className="flex-1">
          <div className="space-y-6 p-5">
            {error ? (
              <div className="flex h-64 flex-col items-center justify-center gap-3 text-center">
                <p className="text-xs text-muted-foreground">{error}</p>
                <Button variant="outline" onClick={() => void loadRegions(true)}>
                  <RefreshCw className="h-3.5 w-3.5" />
                  <span>重新加载</span>
                </Button>
              </div>
            ) : availableRegions.length === 0 ? (
              <div className="flex h-64 items-center justify-center font-mono text-xs text-muted-foreground">
                {loading ? 'LOADING BLUEPRINTS...' : '暂无可用蓝图'}
              </div>
            ) : (
              availableRegions.map((region) => (
                <section key={region.region}>
                  <header className="mb-3 flex items-center gap-2">
                    <span className="text-xs font-semibold text-foreground">
                      {region.name}
                    </span>
                    <span className="font-mono text-3xs text-muted-foreground">
                      {region.bases.length} 蓝图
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
                          selectBlueprint({
                            region: region.region,
                            zone: base.zone,
                          })
                        }
                        onOpenEditor={() =>
                          handleOpenEditor(region.region, base.zone)
                        }
                      />
                    ))}
                  </div>
                </section>
              ))
            )}
          </div>
        </ScrollArea>

        {/* 点击蓝图图标后才展开右侧基础信息侧边栏 */}
        {selectedBase && selected && (
          <SidePanel contentKey={`${selected.region}:${selected.zone}`}>
            <div className="flex h-full flex-col">
              <header className="flex items-start justify-between gap-2 border-b border-border px-4 py-3">
                <div className="min-w-0">
                  <div className="truncate text-sm font-semibold text-foreground">
                    {selectedBase.base_name}
                  </div>
                  <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                    {selectedRegion?.name} / {selectedBase.zone_name}
                  </div>
                </div>
                <Button
                  size="icon-sm"
                  variant="ghost"
                  title="收起详情"
                  onClick={() => selectBlueprint(null)}
                >
                  <X className="h-3.5 w-3.5" />
                </Button>
              </header>

              <ScrollArea className="min-h-0 flex-1">
                <div className="space-y-4 p-4">
                  <Section title="基础信息">
                    <KVGrid entries={specs} />
                  </Section>
                </div>
              </ScrollArea>

              <footer className="border-t border-border p-4">
                <Button
                  className="w-full"
                  onClick={() =>
                    handleOpenEditor(selected.region, selected.zone)
                  }
                >
                  <Eye className="h-3.5 w-3.5" />
                  <span>打开预览与编辑</span>
                </Button>
              </footer>
            </div>
          </SidePanel>
        )}
      </div>
    </div>,
    document.body,
  );
}
