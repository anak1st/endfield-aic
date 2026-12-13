/**
 * 选中具体建筑时的右侧详情子视图：紧凑身份条 + 两列规格 + 一跳配方 + 可折叠端口/链路。
 *
 * 面板尺寸原则：图片只做识别（40px），长列表一律折叠；完整配方与全局链路不在侧栏展开。
 */

import { ArrowDownLeft, ArrowUpRight, GitBranch, X } from 'lucide-react';
import { useState } from 'react';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { CollapsibleSection } from '@/ui/CollapsibleSection';
import { ExpandMoreButton } from '@/ui/ExpandableList';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { ScrollArea } from '@/ui/ScrollArea';
import { buildingIconUrl, itemIconUrl } from '@/domain/catalog';
import type { ResolvedBaseLayout, ResolvedBuilding } from '@/domain/geometry';
import { CATEGORY_STYLES, directionZh, modeZh } from '@/domain/palette';
import type { RecipeIndex } from '@/domain/recipes';
import {
  type StaticTopology,
  parseSelectionKey,
  traceConnectedChain,
} from '@/domain/topology';
import type { BuildingDef, ItemDef, SelectionRef } from '@/domain/types';
import { BuildingRecipeSection } from './BuildingRecipeSection';
import { describeSelectionRef } from './Shared';

interface BuildingDetailProps {
  building: ResolvedBuilding;
  layout: ResolvedBaseLayout;
  topology: StaticTopology;
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  recipeIndex: RecipeIndex;
  selection: SelectionRef;
  traceEnabled: boolean;
  onClose: () => void;
  onToggleTrace: () => void;
  onJumpTo: (ref: SelectionRef) => void;
  onPickItem: (itemId: string) => void;
  onOpenRecipe: (recipeId: string) => void;
  onOpenBuilding: (buildingId: string) => void;
}

/** 邻接链路单侧最多展示的跳转条目数。 */
const MAX_TRACE_CHIPS = 8;

export function BuildingDetail({
  building: b,
  layout,
  topology,
  itemMap,
  buildingMap,
  recipeIndex,
  selection,
  traceEnabled,
  onClose,
  onToggleTrace,
  onJumpTo,
  onPickItem,
  onOpenRecipe,
  onOpenBuilding,
}: BuildingDetailProps) {
  const catStyle = CATEGORY_STYLES[b.def.category];
  const portConns = topology.buildingPorts.get(b.index) ?? [];
  const connectedPorts = portConns.filter((c) => c.connected).length;
  const chain = traceConnectedChain(layout, topology, selection);

  const demandW =
    typeof b.def.power === 'object' && 'consumer' in b.def.power
      ? `${b.def.power.consumer.demand_w} W`
      : typeof b.def.power === 'object' && 'base_supply' in b.def.power
        ? `+${b.def.power.base_supply.output_w} W`
        : b.def.power === 'generator'
          ? '燃料发电'
          : '0 W';

  const specEntries: KVEntry[] = [
    { label: '坐标', value: `[${b.x}, ${b.y}]`, mono: true },
    { label: '旋转角', value: `${b.rot}°`, mono: true },
    { label: '实际占地', value: `${b.width} × ${b.height} 格`, mono: true },
    { label: '电力特性', value: demandW, mono: true },
  ];
  if (b.placement.item) {
    specEntries.push({
      label: '配置物品',
      value: itemMap.get(b.placement.item)?.name ?? b.placement.item,
      iconSrc: itemIconUrl(b.placement.item),
    });
  }
  if (b.placement.rate !== undefined) {
    specEntries.push({ label: '限流速率', value: `${b.placement.rate} / min`, mono: true });
  }
  if (b.placement.limit !== undefined) {
    specEntries.push({ label: '定量通行', value: `${b.placement.limit}`, mono: true });
  }
  if (b.placement.source) {
    specEntries.push({
      label: '外部供料',
      value: itemMap.get(b.placement.source)?.name ?? b.placement.source,
      iconSrc: itemIconUrl(b.placement.source),
    });
  }
  if (b.placement.sink) {
    specEntries.push({ label: '外部排污', value: '启用' });
  }
  if (b.placement.projections && b.placement.projections.length > 0) {
    specEntries.push({
      label: '投影相位',
      value: b.placement.projections.map((p) => (p === 'light' ? '明' : '晦')).join(' / '),
    });
  }
  for (const [slot, item] of Object.entries(b.placement.outputs ?? {})) {
    specEntries.push({
      label: `输出槽 ${slot}`,
      value: itemMap.get(item)?.name ?? item,
      iconSrc: itemIconUrl(item),
    });
  }

  return (
    <aside className="flex h-full w-full flex-col">
      <div className="border-b border-border px-3 py-1.5">
        <div className="flex items-start justify-between gap-2">
          <div className="flex min-w-0 items-center gap-2">
            {b.def.id !== 'water_purifier_node' ? (
              <img
                src={buildingIconUrl(b.def.id)}
                alt={b.def.name}
                className="h-10 w-10 shrink-0 border border-border bg-muted/40 object-contain p-0.5"
              />
            ) : (
              <div className="flex h-10 w-10 shrink-0 items-center justify-center border border-border bg-muted/40 font-mono text-3xs font-medium text-muted-foreground">
                {b.def.width}×{b.def.height}
              </div>
            )}
            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <span
                  className="h-2 w-2 shrink-0"
                  style={{ backgroundColor: catStyle.accentCss }}
                />
                <h2 className="truncate text-sm font-semibold text-foreground">
                  {b.def.name}
                </h2>
              </div>
              <p className="font-mono truncate text-3xs text-muted-foreground">
                {b.def.id} · #{b.index}
              </p>
            </div>
          </div>
          <div className="flex shrink-0 items-center gap-0.5">
            <Button
              size="icon-sm"
              variant={traceEnabled ? 'signal' : 'ghost'}
              title={traceEnabled ? '关闭链路高亮' : '开启链路高亮'}
              onClick={onToggleTrace}
            >
              <GitBranch className="h-3.5 w-3.5" />
            </Button>
            <Button size="icon-sm" variant="ghost" onClick={onClose}>
              <X className="h-3.5 w-3.5" />
            </Button>
          </div>
        </div>
        <div className="mt-1.5 flex flex-wrap items-center gap-1">
          <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
            {catStyle.label}
          </Badge>
          <Badge variant="outline" className="px-1.5 py-0 text-3xs">
            {modeZh(b.mode)}模式
          </Badge>
          {b.disabled && (
            <Badge variant="secondary" className="px-1.5 py-0 text-3xs">
              手动停机
            </Badge>
          )}
          {b.unpowered && (
            <Badge variant="destructive" className="px-1.5 py-0 text-3xs">
              未覆盖供电
            </Badge>
          )}
        </div>
      </div>

      <ScrollArea className="flex-1">
        <div className="space-y-3 p-3">
          <KVGrid entries={specEntries} />

          <BuildingRecipeSection
            building={b}
            index={recipeIndex}
            itemMap={itemMap}
            buildingMap={buildingMap}
            onPickItem={onPickItem}
            onOpenRecipe={onOpenRecipe}
            onOpenBuilding={onOpenBuilding}
            limit={3}
          />

          {b.ports.length > 0 && (
            <CollapsibleSection
              title="PORTS // 物理端口"
              hint={`已接 ${connectedPorts}/${b.ports.length}`}
            >
              <div className="space-y-1">
                {b.ports.map((p, idx) => {
                  const conn = portConns[idx];
                  const flowText =
                    p.flow === 'input'
                      ? '入'
                      : p.flow === 'activation_input'
                        ? '激活'
                        : '出';
                  return (
                    <div
                      key={`${p.portIndex}-${p.x}-${p.y}-${p.dir}`}
                      className="flex items-center justify-between gap-2 border border-border bg-background/60 px-2 py-1 text-2xs"
                    >
                      <div className="flex min-w-0 items-center gap-1.5">
                        <Badge
                          variant={p.kind === 'pipe' ? 'secondary' : 'outline'}
                          className="px-1 py-0 text-3xs"
                        >
                          {p.kind === 'pipe' ? '管' : '带'}·{flowText}
                        </Badge>
                        <span className="font-mono text-3xs text-muted-foreground">
                          ({p.x},{p.y}) {directionZh(p.dir)}
                        </span>
                      </div>
                      {conn?.connected && conn.peer ? (
                        <button
                          type="button"
                          onClick={() => onJumpTo(conn.peer!)}
                          className="max-w-[110px] truncate text-right text-3xs font-medium text-foreground underline decoration-border underline-offset-2 hover:decoration-foreground cursor-pointer"
                        >
                          {conn.peerLabel}
                        </button>
                      ) : (
                        <span className="font-mono text-3xs text-muted-foreground">
                          悬空
                        </span>
                      )}
                    </div>
                  );
                })}
              </div>
            </CollapsibleSection>
          )}

          {(chain.upstream.size > 0 || chain.downstream.size > 0) && (
            <CollapsibleSection
              title="TRACE // 邻接链路"
              hint={`上 ${chain.upstream.size} · 下 ${chain.downstream.size}`}
            >
              <TraceContent chain={chain} layout={layout} onJumpTo={onJumpTo} />
            </CollapsibleSection>
          )}
        </div>
      </ScrollArea>
    </aside>
  );
}

interface TraceContentProps {
  chain: ReturnType<typeof traceConnectedChain>;
  layout: ResolvedBaseLayout;
  onJumpTo: (ref: SelectionRef) => void;
}

/** 邻接链路内容：默认各展示前若干条，末尾提供一次性展开；折叠小节后随组件卸载清零。 */
function TraceContent({ chain, layout, onJumpTo }: TraceContentProps) {
  const [expanded, setExpanded] = useState(false);
  const upstream = Array.from(chain.upstream);
  const downstream = Array.from(chain.downstream);
  const upstreamChips = expanded ? upstream : upstream.slice(0, MAX_TRACE_CHIPS);
  const downstreamChips = expanded ? downstream : downstream.slice(0, MAX_TRACE_CHIPS);
  const collapsible =
    upstream.length > MAX_TRACE_CHIPS || downstream.length > MAX_TRACE_CHIPS;

  return (
    <div className="space-y-1.5">
      {upstreamChips.length > 0 && (
        <div>
          <div className="mb-1 flex items-center gap-1 text-3xs font-medium text-emerald-700">
            <ArrowDownLeft className="h-3 w-3" />
            <span>上游直接邻接</span>
          </div>
          <div className="flex flex-wrap gap-1">
            {upstreamChips.map((key) => {
              const ref = parseSelectionKey(key);
              return (
                <button
                  key={key}
                  type="button"
                  onClick={() => onJumpTo(ref)}
                  className="max-w-full truncate border border-emerald-700/25 bg-emerald-50 px-1.5 py-0.5 text-3xs text-emerald-900 hover:bg-emerald-100 cursor-pointer"
                >
                  {describeSelectionRef(layout, ref)}
                </button>
              );
            })}
          </div>
        </div>
      )}
      {downstreamChips.length > 0 && (
        <div>
          <div className="mb-1 flex items-center gap-1 text-3xs font-medium text-orange-700">
            <ArrowUpRight className="h-3 w-3" />
            <span>下游直接邻接</span>
          </div>
          <div className="flex flex-wrap gap-1">
            {downstreamChips.map((key) => {
              const ref = parseSelectionKey(key);
              return (
                <button
                  key={key}
                  type="button"
                  onClick={() => onJumpTo(ref)}
                  className="max-w-full truncate border border-orange-700/25 bg-orange-50 px-1.5 py-0.5 text-3xs text-orange-900 hover:bg-orange-100 cursor-pointer"
                >
                  {describeSelectionRef(layout, ref)}
                </button>
              );
            })}
          </div>
        </div>
      )}
      {!expanded && collapsible && (
        <ExpandMoreButton
          label={`展开全部（上 ${upstream.length} · 下 ${downstream.length}）`}
          onClick={() => setExpanded(true)}
        />
      )}
    </div>
  );
}
