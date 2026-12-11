/**
 * 右侧可折叠工程检视面板：
 * - 选中建筑或传送带/管道时：展示精确属性、端口连通状态与上下游快速跳转；
 * - 未选中时：展示基地规格概况、静态校验诊断（支持点击坐标聚焦）与设备 BOM 清单。
 */

import {
  AlertTriangle,
  ArrowDownLeft,
  ArrowUpRight,
  CheckCircle2,
  GitBranch,
  X,
} from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Separator } from '@/components/ui/separator';
import { buildingIconUrl, itemIconUrl } from '@/domain/assets';
import {
  CATEGORY_STYLES,
  directionZh,
  modeZh,
} from '@/domain/palette';
import {
  parseSelectionKey,
  traceConnectedChain,
} from '@/domain/topology';
import type { SelectionRef } from '@/domain/types';
import { useWorkspaceStore } from '@/store/workspaceStore';

/** 从校验文本中提取形如 `(x, y)` 或 `[x, y]` 的坐标以便一键跳转。 */
function extractCoord(msg: string): [number, number] | null {
  const m = msg.match(/[([（]\s*(\d+)\s*,\s*(\d+)\s*[)\]）]/);
  if (!m) return null;
  return [Number(m[1]), Number(m[2])];
}

function KVRow({
  label,
  value,
  mono = false,
  iconSrc,
}: {
  label: string;
  value: string;
  mono?: boolean;
  iconSrc?: string;
}) {
  return (
    <div className="flex items-center justify-between gap-2 py-1 text-xs">
      <span className="shrink-0 text-muted-foreground">{label}</span>
      <span
        className={
          mono
            ? 'font-mono-tech flex items-center justify-end gap-1.5 text-right font-medium text-foreground'
            : 'flex items-center justify-end gap-1.5 text-right font-medium text-foreground'
        }
      >
        {iconSrc && (
          <img
            src={iconSrc}
            alt=""
            className="h-4 w-4 shrink-0 object-contain"
          />
        )}
        <span>{value}</span>
      </span>
    </div>
  );
}

export function InspectorPanel() {
  const activeRegionId = useWorkspaceStore((s) => s.activeRegionId);
  const activeZone = useWorkspaceStore((s) => s.activeZone);
  const regionCache = useWorkspaceStore((s) => s.regionCache);
  const layout = useWorkspaceStore((s) => s.activeLayout);
  const topology = useWorkspaceStore((s) => s.activeTopology);
  const itemMap = useWorkspaceStore((s) => s.itemMap);
  const buildingMap = useWorkspaceStore((s) => s.buildingMap);
  const selection = useWorkspaceStore((s) => s.selection);
  const traceEnabled = useWorkspaceStore((s) => s.traceEnabled);
  const setSelection = useWorkspaceStore((s) => s.setSelection);
  const toggleTrace = useWorkspaceStore((s) => s.toggleTrace);
  const focusCell = useWorkspaceStore((s) => s.focusCell);

  if (!layout || !topology) {
    return (
      <aside className="flex w-[312px] shrink-0 items-center justify-center border-l border-border bg-card text-xs text-muted-foreground">
        等待加载基地数据...
      </aside>
    );
  }

  const regionData = activeRegionId ? regionCache[activeRegionId] : undefined;
  const validation = regionData?.validations.find((v) => v.zone === activeZone);

  const jumpToRef = (ref: SelectionRef) => {
    setSelection(ref);
    if (ref.type === 'building') {
      const b = layout.buildings[ref.index];
      if (b) {
        focusCell(b.x + Math.floor(b.width / 2), b.y + Math.floor(b.height / 2));
      }
    } else if (ref.type === 'belt') {
      const seg = layout.belts[ref.index];
      const mid = seg?.cells[Math.floor(seg.cells.length / 2)];
      if (mid) focusCell(mid.x, mid.y);
    } else if (ref.type === 'pipe') {
      const seg = layout.pipes[ref.index];
      const mid = seg?.cells[Math.floor(seg.cells.length / 2)];
      if (mid) focusCell(mid.x, mid.y);
    }
  };

  const describeRef = (ref: SelectionRef): string => {
    if (ref.type === 'building') {
      const b = layout.buildings[ref.index];
      return b ? `${b.def.name} (${b.x},${b.y})` : `建筑 #${ref.index}`;
    }
    if (ref.type === 'belt') {
      const seg = layout.belts[ref.index];
      return `传送带 #${ref.index} (${seg?.cells.length ?? 0}格)`;
    }
    const seg = layout.pipes[ref.index];
    return `高架管道 #${ref.index} (${seg?.cells.length ?? 0}格)`;
  };

  // === 分支 1：选中了具体建筑 ===
  if (selection?.type === 'building') {
    const b = layout.buildings[selection.index];
    if (b) {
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
                <img
                  src={buildingIconUrl(b.def.id)}
                  alt={b.def.name}
                  className="h-9 w-9 shrink-0 border border-border bg-muted/40 object-contain p-0.5"
                />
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
              <Button
                size="icon"
                variant="ghost"
                className="h-6 w-6"
                onClick={() => setSelection(null)}
              >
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
                    onClick={toggleTrace}
                  >
                    <GitBranch className="h-3 w-3" />
                    <span>{traceEnabled ? '链路高亮中' : '链路高亮'}</span>
                  </Button>
                </div>
                <div className="divide-y divide-border/60 border-y border-border">
                  <KVRow label="坐标" value={`[${b.x}, ${b.y}]`} mono />
                  <KVRow
                    label="实际占地"
                    value={`${b.width} × ${b.height} 格`}
                    mono
                  />
                  <KVRow label="旋转角" value={`${b.rot}°`} mono />
                  <KVRow label="电力特性" value={demandW} mono />
                  {b.placement.item && (
                    <KVRow
                      label="配置物品"
                      value={
                        itemMap.get(b.placement.item)?.name ?? b.placement.item
                      }
                      iconSrc={itemIconUrl(b.placement.item)}
                    />
                  )}
                  {b.placement.rate !== undefined && (
                    <KVRow
                      label="限流速率"
                      value={`${b.placement.rate} / min`}
                      mono
                    />
                  )}
                  {b.placement.limit !== undefined && (
                    <KVRow
                      label="定量通行上限"
                      value={`${b.placement.limit}`}
                      mono
                    />
                  )}
                  {b.placement.source && (
                    <KVRow
                      label="外部边界供料"
                      value={
                        itemMap.get(b.placement.source)?.name ??
                        b.placement.source
                      }
                      iconSrc={itemIconUrl(b.placement.source)}
                    />
                  )}
                  {b.placement.sink && <KVRow label="外部排污口" value="启用" />}
                  {b.placement.projections &&
                    b.placement.projections.length > 0 && (
                      <KVRow
                        label="明晦投影相位"
                        value={b.placement.projections
                          .map((p) => (p === 'light' ? '明' : '晦'))
                          .join(' / ')}
                      />
                    )}
                  {b.placement.outputs &&
                    Object.keys(b.placement.outputs).length > 0 &&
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
                          <div className="min-w-0">
                            <div className="flex items-center gap-1.5">
                              <Badge
                                variant={
                                  p.kind === 'pipe' ? 'secondary' : 'outline'
                                }
                                className="px-1 py-0 text-[10px]"
                              >
                                {p.kind === 'pipe' ? '管' : '带'}·{flowText}
                              </Badge>
                              <span className="font-mono-tech text-[10px] text-muted-foreground">
                                ({p.x},{p.y}) {directionZh(p.dir)}
                              </span>
                            </div>
                          </div>
                          {conn?.connected && conn.peer ? (
                            <button
                              type="button"
                              onClick={() => jumpToRef(conn.peer!)}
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

              {/* 追踪链路摘要 */}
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
                                  onClick={() => jumpToRef(ref)}
                                  className="rounded-[2px] border border-emerald-700/25 bg-emerald-50 px-1.5 py-0.5 text-[10px] text-emerald-900 hover:bg-emerald-100 cursor-pointer"
                                >
                                  {describeRef(ref)}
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
                                  onClick={() => jumpToRef(ref)}
                                  className="rounded-[2px] border border-orange-700/25 bg-orange-50 px-1.5 py-0.5 text-[10px] text-orange-900 hover:bg-orange-100 cursor-pointer"
                                >
                                  {describeRef(ref)}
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
  }

  // === 分支 2：选中了传送带或高架管道 ===
  if (selection?.type === 'belt' || selection?.type === 'pipe') {
    const isPipe = selection.type === 'pipe';
    const seg = isPipe
      ? layout.pipes[selection.index]
      : layout.belts[selection.index];
    const link = isPipe
      ? topology.pipeLinks.get(selection.index)
      : topology.beltLinks.get(selection.index);

    if (seg) {
      const first = seg.cells[0];
      const last = seg.cells[seg.cells.length - 1];
      return (
        <aside className="flex w-[312px] shrink-0 flex-col border-l border-border bg-card">
          <div className="border-b border-border px-3.5 py-2.5">
            <div className="flex items-start justify-between gap-2">
              <div>
                <h2 className="text-sm font-semibold text-foreground">
                  {isPipe ? '高架管道段' : '地面传送带段'} #{seg.index}
                </h2>
                <p className="font-mono-tech mt-0.5 text-[11px] text-muted-foreground">
                  {isPipe ? '120 / min · 1 tick/格' : '30 / min · 4 tick/格'}
                </p>
              </div>
              <Button
                size="icon"
                variant="ghost"
                className="h-6 w-6"
                onClick={() => setSelection(null)}
              >
                <X className="h-3.5 w-3.5" />
              </Button>
            </div>
          </div>

          <ScrollArea className="flex-1">
            <div className="space-y-4 p-3.5">
              <div className="flex items-center justify-between">
                <span className="font-mono-tech text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                  PATH // 路径几何与对接
                </span>
                <Button
                  size="sm"
                  variant={traceEnabled ? 'signal' : 'outline'}
                  onClick={toggleTrace}
                >
                  <GitBranch className="h-3 w-3" />
                  <span>{traceEnabled ? '链路高亮中' : '链路高亮'}</span>
                </Button>
              </div>

              <div className="divide-y divide-border/60 border-y border-border">
                <KVRow label="展开格数" value={`${seg.cells.length} 格`} mono />
                {first && (
                  <KVRow
                    label="起点 / 来料面"
                    value={`(${first.x},${first.y}) ${directionZh(seg.segment.in)}`}
                    mono
                  />
                )}
                {last && (
                  <KVRow
                    label="终点 / 出料面"
                    value={`(${last.x},${last.y}) ${directionZh(seg.segment.out)}`}
                    mono
                  />
                )}
                <KVRow
                  label="上游连接"
                  value={
                    link?.upstream
                      ? describeRef(link.upstream)
                      : '未接通（悬空）'
                  }
                />
                <KVRow
                  label="下游连接"
                  value={
                    link?.downstream
                      ? describeRef(link.downstream)
                      : '未接通（悬空）'
                  }
                />
              </div>

              <div className="flex gap-2">
                {link?.upstream && (
                  <Button
                    size="sm"
                    variant="outline"
                    className="flex-1"
                    onClick={() => jumpToRef(link.upstream!)}
                  >
                    <ArrowDownLeft className="h-3 w-3" />
                    <span>跳至上游</span>
                  </Button>
                )}
                {link?.downstream && (
                  <Button
                    size="sm"
                    variant="outline"
                    className="flex-1"
                    onClick={() => jumpToRef(link.downstream!)}
                  >
                    <ArrowUpRight className="h-3 w-3" />
                    <span>跳至下游</span>
                  </Button>
                )}
              </div>
            </div>
          </ScrollArea>
        </aside>
      );
    }
  }

  // === 分支 3：未选中对象，展示基地概览、校验诊断与 BOM ===
  const occPct = validation
    ? validation.total_cells > 0
      ? ((validation.ground_occupied_cells * 100) / validation.total_cells).toFixed(1)
      : '0.0'
    : '0.0';
  const bomEntries = validation
    ? Object.entries(validation.building_counts).sort((a, b) => b[1] - a[1])
    : [];

  return (
    <aside className="flex w-[312px] shrink-0 flex-col border-l border-border bg-card">
      <div className="border-b border-border px-3.5 py-2.5">
        <div className="flex items-center justify-between gap-2">
          <div className="min-w-0">
            <h2 className="truncate text-sm font-semibold text-foreground">
              {layout.baseDef.zone_name} · {layout.baseDef.name}
            </h2>
            <p className="font-mono-tech mt-0.5 text-[11px] text-muted-foreground">
              {layout.baseDef.region} / {layout.baseDef.zone}
            </p>
          </div>
          {validation && (
            <Badge
              variant={validation.errors.length === 0 ? 'success' : 'destructive'}
            >
              {validation.errors.length === 0
                ? '校验通过'
                : `${validation.errors.length} 错误`}
            </Badge>
          )}
        </div>
      </div>

      <ScrollArea className="flex-1">
        <div className="space-y-4 p-3.5">
          {/* 基地核心指标 */}
          {validation && (
            <section>
              <span className="font-mono-tech mb-1.5 block text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                METRICS // 基地规格
              </span>
              <div className="grid grid-cols-2 gap-1.5">
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-[10px] text-muted-foreground">
                    网格尺寸
                  </div>
                  <div className="font-mono-tech mt-0.5 text-sm font-semibold">
                    {validation.width} × {validation.height}
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-[10px] text-muted-foreground">
                    地面占用率
                  </div>
                  <div className="font-mono-tech mt-0.5 text-sm font-semibold">
                    {occPct}%
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-[10px] text-muted-foreground">
                    传送带 / 管道
                  </div>
                  <div className="font-mono-tech mt-0.5 text-sm font-semibold">
                    {validation.belt_cells} / {validation.pipe_cells}
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-[10px] text-muted-foreground">
                    额定耗电
                  </div>
                  <div className="font-mono-tech mt-0.5 text-sm font-semibold">
                    {validation.power_demand} W
                  </div>
                </div>
              </div>
            </section>
          )}

          {/* 静态校验报告 */}
          {validation && (
            <section>
              <span className="font-mono-tech mb-1.5 block text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                DIAGNOSTICS // 静态校验
              </span>
              {validation.errors.length === 0 &&
              validation.warnings.length === 0 ? (
                <div className="flex items-center gap-2 border border-emerald-700/20 bg-emerald-50/70 px-2.5 py-2 text-xs text-emerald-900">
                  <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-emerald-700" />
                  <span>空间占位、双层跨越、供电与端口全部合法</span>
                </div>
              ) : (
                <div className="space-y-1.5">
                  {validation.errors.map((err, i) => {
                    const coord = extractCoord(err);
                    return (
                      <button
                        key={`err-${i}`}
                        type="button"
                        disabled={!coord}
                        onClick={() => coord && focusCell(coord[0], coord[1])}
                        className="flex w-full items-start gap-1.5 border border-destructive/30 bg-destructive/5 px-2 py-1.5 text-left text-[11px] text-destructive hover:bg-destructive/10 disabled:cursor-default cursor-pointer"
                      >
                        <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
                        <span>{err}</span>
                      </button>
                    );
                  })}
                  {validation.warnings.map((warn, i) => {
                    const coord = extractCoord(warn);
                    return (
                      <button
                        key={`warn-${i}`}
                        type="button"
                        disabled={!coord}
                        onClick={() => coord && focusCell(coord[0], coord[1])}
                        className="flex w-full items-start gap-1.5 border border-amber-600/30 bg-amber-50 px-2 py-1.5 text-left text-[11px] text-amber-900 hover:bg-amber-100/70 disabled:cursor-default cursor-pointer"
                      >
                        <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-600" />
                        <span>{warn}</span>
                      </button>
                    );
                  })}
                </div>
              )}
            </section>
          )}

          {/* 设备 BOM 统计 */}
          <section>
            <div className="mb-1.5 flex items-center justify-between">
              <span className="font-mono-tech text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
                BOM // 实建设备 ({layout.buildings.length})
              </span>
            </div>
            <div className="divide-y divide-border/60 border-y border-border">
              {bomEntries.map(([id, count]) => {
                const def = buildingMap.get(id);
                const catStyle = def
                  ? CATEGORY_STYLES[def.category]
                  : CATEGORY_STYLES.functional;
                return (
                  <div
                    key={id}
                    className="flex items-center justify-between gap-2 py-1 text-xs"
                  >
                    <div className="flex min-w-0 items-center gap-1.5">
                      <img
                        src={buildingIconUrl(id)}
                        alt=""
                        className="h-4 w-4 shrink-0 object-contain"
                      />
                      <span
                        className="h-2 w-2 shrink-0"
                        style={{ backgroundColor: catStyle.accentCss }}
                      />
                      <span className="truncate text-foreground">
                        {def?.name ?? id}
                      </span>
                    </div>
                    <span className="font-mono-tech shrink-0 text-muted-foreground">
                      ×{count}
                    </span>
                  </div>
                );
              })}
            </div>
          </section>

          <Separator />

          {/* 精简工程图例 */}
          <section>
            <span className="font-mono-tech mb-1.5 block text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
              LEGEND // 符号图例
            </span>
            <div className="grid grid-cols-2 gap-y-1.5 text-[11px] text-muted-foreground">
              <div className="flex items-center gap-1.5">
                <span className="h-2 w-4 bg-[#3b424d]" />
                <span>地面传送带</span>
              </div>
              <div className="flex items-center gap-1.5">
                <span className="h-2 w-4 bg-[#0284c7]" />
                <span>高架管道</span>
              </div>
              <div className="flex items-center gap-1.5">
                <span className="h-2 w-2 bg-[#16a34a]" />
                <span>输入口（实接/空悬）</span>
              </div>
              <div className="flex items-center gap-1.5">
                <span className="h-2 w-2 bg-[#d97706]" />
                <span>输出口（实接/空悬）</span>
              </div>
              <div className="flex items-center gap-1.5">
                <span className="h-2 w-2 rounded-full bg-[#0284c7]" />
                <span>管道/激活口</span>
              </div>
              <div className="flex items-center gap-1.5">
                <span className="h-2 w-4 border border-foreground/40 bg-signal" />
                <span>当前选中实体</span>
              </div>
            </div>
          </section>
        </div>
      </ScrollArea>
    </aside>
  );
}
