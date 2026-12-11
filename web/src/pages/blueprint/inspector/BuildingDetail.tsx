/**
 * 选中具体建筑时的右侧详情子视图：属性参数、物理端口连通表与上下游邻接链路。
 */

import { ArrowDownLeft, ArrowUpRight, GitBranch, X } from 'lucide-react';
import { Badge } from '@/ui/badge';
import { Button } from '@/ui/button';
import { ScrollArea } from '@/ui/scroll-area';
import { buildingIconUrl, itemIconUrl } from '@/domain/catalog';
import type { ResolvedBaseLayout, ResolvedBuilding } from '@/domain/geometry';
import { CATEGORY_STYLES, directionZh, modeZh } from '@/domain/palette';
import {
  type StaticTopology,
  parseSelectionKey,
  traceConnectedChain,
} from '@/domain/topology';
import type { ItemDef, SelectionRef } from '@/domain/types';
import { KVRow, describeSelectionRef } from './shared';

interface BuildingDetailProps {
  building: ResolvedBuilding;
  layout: ResolvedBaseLayout;
  topology: StaticTopology;
  itemMap: Map<string, ItemDef>;
  selection: SelectionRef;
  traceEnabled: boolean;
  onClose: () => void;
  onToggleTrace: () => void;
  onJumpTo: (ref: SelectionRef) => void;
}

export function BuildingDetail({
  building: b,
  layout,
  topology,
  itemMap,
  selection,
  traceEnabled,
  onClose,
  onToggleTrace,
  onJumpTo,
}: BuildingDetailProps) {
  const catStyle = CATEGORY_STYLES[b.def.category];
  const portConns = topology.buildingPorts.get(b.index) ?? [];
  const chain = traceConnectedChain(layout, topology, selection);

  const demandW =
    typeof b.def.power === 'object' && 'consumer' in b.def.power
      ? `${b.def.power.consumer.demand_w} W`
      : typeof b.def.power === 'object' && 'base_supply' in b.def.power
        ? `+${b.def.power.base_supply.output_w} W`
        : b.def.power === 'generator'
          ? '燃料发电'
          : '0 W';

  return (
    <aside className="flex w-[312px] shrink-0 flex-col border-l border-border bg-card">
      <div className="border-b border-border px-3.5 py-2.5">
        <div className="flex items-start justify-between gap-2">
          <div className="flex min-w-0 items-center gap-2.5">
            {b.def.id !== 'water_purifier_node' ? (
              <img
                src={buildingIconUrl(b.def.id)}
                alt={b.def.name}
                className="h-9 w-9 shrink-0 border border-border bg-muted/40 object-contain p-0.5"
              />
            ) : (
              <div className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-muted/40 font-mono-tech text-[10px] font-medium text-muted-foreground">
                {b.def.width}×{b.def.height}
              </div>
            )}
            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <span
                  className="h-2.5 w-2.5 shrink-0"
                  style={{ backgroundColor: catStyle.accentCss }}
                />
                <h2 className="truncate text-sm font-semibold text-foreground">
                  {b.def.name}
                </h2>
              </div>
              <p className="font-mono-tech mt-0.5 truncate text-[11px] text-muted-foreground">
                {b.def.id} · #{b.index}
              </p>
            </div>
          </div>
          <Button size="icon-sm" variant="ghost" onClick={onClose}>
            <X className="h-3.5 w-3.5" />
          </Button>
        </div>
        <div className="mt-2 flex flex-wrap items-center gap-1.5">
          <Badge variant="secondary">{catStyle.label}</Badge>
          <Badge variant="outline">{modeZh(b.mode)}模式</Badge>
          {b.disabled && <Badge variant="secondary">手动停机</Badge>}
          {b.unpowered && <Badge variant="destructive">未覆盖供电</Badge>}
        </div>
      </div>

      <ScrollArea className="flex-1">
        <div className="space-y-4 p-3.5">
          {/* 几何与运行参数 */}
          <section>
            <div className="mb-1 flex items-center justify-between">
              <span className="font-mono-tech text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                SPEC // 空间与配置
              </span>
              <Button
                size="sm"
                variant={traceEnabled ? 'signal' : 'outline'}
                onClick={onToggleTrace}
              >
                <GitBranch className="h-3 w-3" />
                <span>{traceEnabled ? '链路高亮中' : '链路高亮'}</span>
              </Button>
            </div>
            <div className="divide-y divide-border/60 border-y border-border">
              <KVRow label="坐标" value={`[${b.x}, ${b.y}]`} mono />
              <KVRow label="实际占地" value={`${b.width} × ${b.height} 格`} mono />
              <KVRow label="旋转角" value={`${b.rot}°`} mono />
              <KVRow label="电力特性" value={demandW} mono />
              {b.placement.item && (
                <KVRow
                  label="配置物品"
                  value={itemMap.get(b.placement.item)?.name ?? b.placement.item}
                  iconSrc={itemIconUrl(b.placement.item)}
                />
              )}
              {b.placement.rate !== undefined && (
                <KVRow label="限流速率" value={`${b.placement.rate} / min`} mono />
              )}
              {b.placement.limit !== undefined && (
                <KVRow label="定量通行上限" value={`${b.placement.limit}`} mono />
              )}
              {b.placement.source && (
                <KVRow
                  label="外部边界供料"
                  value={
                    itemMap.get(b.placement.source)?.name ?? b.placement.source
                  }
                  iconSrc={itemIconUrl(b.placement.source)}
                />
              )}
              {b.placement.sink && <KVRow label="外部排污口" value="启用" />}
              {b.placement.projections && b.placement.projections.length > 0 && (
                <KVRow
                  label="明晦投影相位"
                  value={b.placement.projections
                    .map((p) => (p === 'light' ? '明' : '晦'))
                    .join(' / ')}
                />
              )}
              {b.placement.outputs &&
                Object.entries(b.placement.outputs).map(([slot, item]) => (
                  <KVRow
                    key={slot}
                    label={`输出槽 ${slot}`}
                    value={itemMap.get(item)?.name ?? item}
                    iconSrc={itemIconUrl(item)}
                  />
                ))}
            </div>
          </section>

          {/* 物理端口连通明细 */}
          {b.ports.length > 0 && (
            <section>
              <div className="mb-1.5 flex items-center justify-between">
                <span className="font-mono-tech text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                  PORTS // 物理端口 ({b.ports.length})
                </span>
                <span className="font-mono-tech text-[10px] text-muted-foreground">
                  已接 {portConns.filter((c) => c.connected).length}/
                  {b.ports.length}
                </span>
              </div>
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
                      className="flex items-center justify-between gap-2 rounded-[2px] border border-border bg-background/60 px-2 py-1.5 text-[11px]"
                    >
                      <div className="flex min-w-0 items-center gap-1.5">
                        <Badge
                          variant={p.kind === 'pipe' ? 'secondary' : 'outline'}
                          className="px-1 py-0 text-[10px]"
                        >
                          {p.kind === 'pipe' ? '管' : '带'}·{flowText}
                        </Badge>
                        <span className="font-mono-tech text-[10px] text-muted-foreground">
                          ({p.x},{p.y}) {directionZh(p.dir)}
                        </span>
                      </div>
                      {conn?.connected && conn.peer ? (
                        <button
                          type="button"
                          onClick={() => onJumpTo(conn.peer!)}
                          className="max-w-[120px] truncate text-right text-[11px] font-medium text-foreground underline decoration-border underline-offset-2 hover:decoration-foreground cursor-pointer"
                        >
                          {conn.peerLabel}
                        </button>
                      ) : (
                        <span className="font-mono-tech text-[10px] text-muted-foreground">
                          悬空
                        </span>
                      )}
                    </div>
                  );
                })}
              </div>
            </section>
          )}

          {/* 邻接链路摘要 */}
          {(chain.upstream.size > 0 || chain.downstream.size > 0) && (
            <section>
              <span className="font-mono-tech mb-1.5 block text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                TRACE // 邻接链路
              </span>
              <div className="space-y-2 text-[11px]">
                {chain.upstream.size > 0 && (
                  <div>
                    <div className="mb-1 flex items-center gap-1 font-medium text-emerald-700">
                      <ArrowDownLeft className="h-3 w-3" />
                      <span>上游链路 ({chain.upstream.size})</span>
                    </div>
                    <div className="flex flex-wrap gap-1">
                      {Array.from(chain.upstream)
                        .slice(0, 12)
                        .map((k) => {
                          const ref = parseSelectionKey(k);
                          return (
                            <button
                              key={k}
                              type="button"
                              onClick={() => onJumpTo(ref)}
                              className="rounded-[2px] border border-emerald-700/25 bg-emerald-50 px-1.5 py-0.5 text-[10px] text-emerald-900 hover:bg-emerald-100 cursor-pointer"
                            >
                              {describeSelectionRef(layout, ref)}
                            </button>
                          );
                        })}
                    </div>
                  </div>
                )}
                {chain.downstream.size > 0 && (
                  <div>
                    <div className="mb-1 flex items-center gap-1 font-medium text-orange-700">
                      <ArrowUpRight className="h-3 w-3" />
                      <span>下游链路 ({chain.downstream.size})</span>
                    </div>
                    <div className="flex flex-wrap gap-1">
                      {Array.from(chain.downstream)
                        .slice(0, 12)
                        .map((k) => {
                          const ref = parseSelectionKey(k);
                          return (
                            <button
                              key={k}
                              type="button"
                              onClick={() => onJumpTo(ref)}
                              className="rounded-[2px] border border-orange-700/25 bg-orange-50 px-1.5 py-0.5 text-[10px] text-orange-900 hover:bg-orange-100 cursor-pointer"
                            >
                              {describeSelectionRef(layout, ref)}
                            </button>
                          );
                        })}
                    </div>
                  </div>
                )}
              </div>
            </section>
          )}
        </div>
      </ScrollArea>
    </aside>
  );
}
