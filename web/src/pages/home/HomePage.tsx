/**
 * 主界面：按地区浏览蓝图，右侧检视基础信息并打开预览弹窗。
 */

import { Eye, Map as MapIcon, Pencil, RefreshCw } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import { SidePanel } from '@/ui/SidePanel';
import type { BlueprintBaseSummary, BlueprintRegionSummary } from '@/domain/types';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useWorkspaceStore } from '@/store/workspaceStore';
import { BlueprintDialog } from './BlueprintDialog';

/** 蓝图缩略图标底纹：细网格暗示可建区。 */
const BLUEPRINT_TILE_STYLE = {
  backgroundImage:
    'linear-gradient(to right, var(--border) 1px, transparent 1px), linear-gradient(to bottom, var(--border) 1px, transparent 1px)',
  backgroundSize: '9px 9px',
};

interface SelectedBase {
  region: string;
  zone: string;
}

interface BlueprintCardProps {
  region: BlueprintRegionSummary;
  base: BlueprintBaseSummary;
  active: boolean;
  onSelect: () => void;
  onOpen: () => void;
}

function BlueprintCard({
  region,
  base,
  active,
  onSelect,
  onOpen,
}: BlueprintCardProps) {
  return (
    <button
      type="button"
      onClick={onSelect}
      onDoubleClick={onOpen}
      className={`flex items-center gap-3 border bg-card p-3 text-left transition-colors cursor-pointer ${
        active
          ? 'border-foreground shadow-[inset_0_0_0_1.5px_var(--signal)]'
          : 'border-border hover:border-foreground/40'
      }`}
    >
      <div
        className="grid h-14 w-14 shrink-0 place-items-center border border-border bg-background"
        style={BLUEPRINT_TILE_STYLE}
      >
        <MapIcon className="h-5 w-5 text-muted-foreground" />
      </div>

      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <span className="truncate text-sm font-semibold text-foreground">
            {base.base_name}
          </span>
          {!base.valid && (
            <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-destructive" />
          )}
        </div>
        <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
          {region.name} / {base.zone_name}
        </div>
        <div className="mt-1.5 flex items-center gap-3 font-mono text-3xs text-muted-foreground">
          <span>
            {base.width}×{base.height}
          </span>
          <span>{base.building_count} 建筑</span>
          <span>{base.belt_segments} 带段</span>
          {base.pipe_segments > 0 && <span>{base.pipe_segments} 管段</span>}
        </div>
      </div>
    </button>
  );
}

export function HomePage() {
  const availableRegions = useBlueprintStore((s) => s.availableRegions);
  const loading = useBlueprintStore((s) => s.loading);
  const error = useBlueprintStore((s) => s.error);
  const loadRegions = useBlueprintStore((s) => s.loadRegions);
  const selectBase = useBlueprintStore((s) => s.selectBase);

  const [selected, setSelected] = useState<SelectedBase | null>(null);
  const blueprintOpen = useWorkspaceStore((s) => s.blueprintOpen);
  const setBlueprintOpen = useWorkspaceStore((s) => s.setBlueprintOpen);

  useEffect(() => {
    void loadRegions();
  }, [loadRegions]);

  // 默认选中武陵的首个基地，否则取首个地区首个基地
  useEffect(() => {
    if (selected || availableRegions.length === 0) return;
    const region =
      availableRegions.find((item) => item.region === 'wuling') ??
      availableRegions[0];
    const base = region.bases[0];
    if (base) setSelected({ region: region.region, zone: base.zone });
  }, [availableRegions, selected]);

  // 刷新后选中项消失时回退到默认
  useEffect(() => {
    if (!selected) return;
    const region = availableRegions.find(
      (item) => item.region === selected.region,
    );
    if (!region?.bases.some((base) => base.zone === selected.zone)) {
      setSelected(null);
    }
  }, [availableRegions, selected]);

  const selectedRegion = selected
    ? availableRegions.find((item) => item.region === selected.region)
    : undefined;
  const selectedBase = selectedRegion?.bases.find(
    (base) => base.zone === selected?.zone,
  );

  const openPreview = () => {
    if (!selected) return;
    setBlueprintOpen(true);
    void selectBase(selected.region, selected.zone);
  };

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

  return (
    <div className="flex h-full min-h-0 flex-1 overflow-hidden bg-background">
      <ScrollArea className="flex-1">
        <div className="space-y-6 p-4">
          {error ? (
            <div className="flex h-64 flex-col items-center justify-center gap-3 text-center">
              <p className="text-xs text-muted-foreground">{error}</p>
              <Button variant="outline" onClick={() => void loadRegions(true)}>
                <RefreshCw className="h-3.5 w-3.5" />
                重新加载
              </Button>
            </div>
          ) : availableRegions.length === 0 ? (
            <div className="flex h-64 items-center justify-center font-mono text-xs text-muted-foreground">
              {loading ? 'LOADING BLUEPRINTS...' : '暂无可用蓝图'}
            </div>
          ) : (
            availableRegions.map((region) => (
              <section key={region.region}>
                <header className="mb-2 flex items-center gap-2">
                  <span className="text-xs font-semibold text-foreground">
                    {region.name}
                  </span>
                  <span className="font-mono text-3xs text-muted-foreground">
                    {region.bases.length} 个基地
                  </span>
                  <Badge variant={region.supports_pipes ? 'outline' : 'secondary'}>
                    {region.supports_pipes ? '支持管道' : '无管道'}
                  </Badge>
                  {region.error_count > 0 && (
                    <Badge variant="destructive">
                      {region.error_count} 错误
                    </Badge>
                  )}
                </header>

                <div className="grid grid-cols-1 gap-3 md:grid-cols-2 2xl:grid-cols-3">
                  {region.bases.map((base) => (
                    <BlueprintCard
                      key={base.zone}
                      region={region}
                      base={base}
                      active={
                        selected?.region === region.region &&
                        selected.zone === base.zone
                      }
                      onSelect={() =>
                        setSelected({ region: region.region, zone: base.zone })
                      }
                      onOpen={() => {
                        setSelected({ region: region.region, zone: base.zone });
                        setBlueprintOpen(true);
                        void selectBase(region.region, base.zone);
                      }}
                    />
                  ))}
                </div>
              </section>
            ))
          )}
        </div>
      </ScrollArea>

      <SidePanel contentKey={selectedBase?.zone ?? 'none'}>
        {selectedBase ? (
          <div className="flex h-full flex-col">
            <header className="border-b border-border px-4 py-3">
              <div className="truncate text-sm font-semibold text-foreground">
                {selectedBase.base_name}
              </div>
              <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                {selectedRegion?.name} / {selectedBase.zone_name}
              </div>
            </header>

            <ScrollArea className="min-h-0 flex-1">
              <div className="space-y-4 p-4">
                <Section title="基础信息">
                  <KVGrid entries={specs} />
                </Section>

                <Section title="操作">
                  <div className="space-y-2">
                    <Button className="w-full" onClick={openPreview}>
                      <Eye className="h-3.5 w-3.5" />
                      预览蓝图
                    </Button>
                    <Button
                      className="w-full"
                      variant="outline"
                      disabled
                      title="编辑器尚未开放"
                    >
                      <Pencil className="h-3.5 w-3.5" />
                      编辑（后续）
                    </Button>
                  </div>
                </Section>
              </div>
            </ScrollArea>
          </div>
        ) : (
          <div className="flex h-full items-center justify-center px-4 text-center text-xs text-muted-foreground">
            选择一张蓝图查看基础信息
          </div>
        )}
      </SidePanel>

      <BlueprintDialog
        open={blueprintOpen}
        onClose={() => setBlueprintOpen(false)}
        target={selected}
      />
    </div>
  );
}
