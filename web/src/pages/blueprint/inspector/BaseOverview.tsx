/**
 * 未选中实体时的右侧基地概览子视图：规格指标、静态校验诊断、设备 BOM 与工程图例。
 */

import { AlertTriangle, CheckCircle2 } from 'lucide-react';
import { Badge } from '@/ui/badge';
import { ScrollArea } from '@/ui/scroll-area';
import { Separator } from '@/ui/separator';
import { buildingIconUrl } from '@/domain/catalog';
import type { ResolvedBaseLayout } from '@/domain/geometry';
import { CATEGORY_STYLES, CANVAS_PALETTE, cssHex } from '@/domain/palette';
import type { BuildingDef, ValidationReport } from '@/domain/types';
import { extractCoord } from './shared';

interface BaseOverviewProps {
  layout: ResolvedBaseLayout;
  validation: ValidationReport | undefined;
  buildingMap: Map<string, BuildingDef>;
  onFocusCell: (x: number, y: number) => void;
}

/** 图例色块：颜色统一取自画布色板，避免与画布真实渲染结果漂移。 */
function LegendSwatch({
  color,
  label,
  shape = 'bar',
  bordered = false,
}: {
  color: number;
  label: string;
  shape?: 'bar' | 'dot' | 'round';
  bordered?: boolean;
}) {
  const shapeClass =
    shape === 'bar'
      ? 'h-2 w-4'
      : shape === 'dot'
        ? 'h-2 w-2'
        : 'h-2 w-2 rounded-full';
  return (
    <div className="flex items-center gap-1.5">
      <span
        className={`${shapeClass} shrink-0${bordered ? ' border border-foreground/40' : ''}`}
        style={{ backgroundColor: cssHex(color) }}
      />
      <span>{label}</span>
    </div>
  );
}

export function BaseOverview({
  layout,
  validation,
  buildingMap,
  onFocusCell,
}: BaseOverviewProps) {
  const occPct =
    validation && validation.total_cells > 0
      ? ((validation.ground_occupied_cells * 100) / validation.total_cells).toFixed(1)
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
            <p className="font-mono-tech mt-0.5 text-2xs text-muted-foreground">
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
              <span className="font-mono-tech mb-1.5 block text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
                METRICS // 基地规格
              </span>
              <div className="grid grid-cols-2 gap-1.5">
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-3xs text-muted-foreground">网格尺寸</div>
                  <div className="font-mono-tech mt-0.5 text-sm font-semibold">
                    {validation.width} × {validation.height}
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-3xs text-muted-foreground">地面占用率</div>
                  <div className="font-mono-tech mt-0.5 text-sm font-semibold">
                    {occPct}%
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-3xs text-muted-foreground">传送带 / 管道</div>
                  <div className="font-mono-tech mt-0.5 text-sm font-semibold">
                    {validation.belt_cells} / {validation.pipe_cells}
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-3xs text-muted-foreground">额定耗电</div>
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
              <span className="font-mono-tech mb-1.5 block text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
                DIAGNOSTICS // 静态校验
              </span>
              {validation.errors.length === 0 && validation.warnings.length === 0 ? (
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
                        onClick={() => coord && onFocusCell(coord[0], coord[1])}
                        className="flex w-full items-start gap-1.5 border border-destructive/30 bg-destructive/5 px-2 py-1.5 text-left text-2xs text-destructive hover:bg-destructive/10 disabled:cursor-default cursor-pointer"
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
                        onClick={() => coord && onFocusCell(coord[0], coord[1])}
                        className="flex w-full items-start gap-1.5 border border-amber-600/30 bg-amber-50 px-2 py-1.5 text-left text-2xs text-amber-900 hover:bg-amber-100/70 disabled:cursor-default cursor-pointer"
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
              <span className="font-mono-tech text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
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
            <span className="font-mono-tech mb-1.5 block text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
              LEGEND // 符号图例
            </span>
            <div className="grid grid-cols-2 gap-y-1.5 text-2xs text-muted-foreground">
              <LegendSwatch
                color={CANVAS_PALETTE.beltBase}
                label="地面传送带"
              />
              <LegendSwatch
                color={CANVAS_PALETTE.pipeBase}
                label="高架管道"
              />
              <LegendSwatch
                color={CANVAS_PALETTE.portInput}
                label="输入口（实接/空悬）"
                shape="dot"
              />
              <LegendSwatch
                color={CANVAS_PALETTE.portOutput}
                label="输出口（实接/空悬）"
                shape="dot"
              />
              <LegendSwatch
                color={CANVAS_PALETTE.portActivation}
                label="管道/激活口"
                shape="round"
              />
              <LegendSwatch
                color={CANVAS_PALETTE.signalYellow}
                label="当前选中实体"
                bordered
              />
              <LegendSwatch
                color={CANVAS_PALETTE.powerBorder}
                label="供电覆盖"
              />
              <LegendSwatch color={CANVAS_PALETTE.gasBorder} label="气体扩散" />
              <LegendSwatch
                color={CANVAS_PALETTE.projectionLightBorder}
                label="明晦投影"
              />
            </div>
          </section>
        </div>
      </ScrollArea>
    </aside>
  );
}
