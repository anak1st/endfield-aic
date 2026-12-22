/**
 * 未选中实体时的右侧基地概览子视图：规格指标、静态校验诊断、设备 BOM 与工程图例。
 */

import {
  AlertTriangle,
  CheckCircle2 } from 'lucide-react';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import { CANVAS_PALETTE,
  CATEGORY_STYLES,
  cssHex } from '@/domain/view/palette';
import type {
  BuildingDef,
} from '@/domain/model/catalog';
import { IssueSeverity, ValidationReport } from '@/domain/model/factory';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { CollapsibleSection } from '@/ui/CollapsibleSection';
import { ScrollArea } from '@/ui/ScrollArea';

interface BaseOverviewProps {
  layout: ResolvedBaseLayout;
  validation: ValidationReport | undefined;
  buildingMap: Map<string, BuildingDef>;
  onFocusCell: (x: number, y: number) => void;
  onOpenBuilding: (buildingId: string) => void;
}

/** 校验问题的统一展示形态；`cells` 为空时不可点击定位。 */
interface Diagnostic {
  severity: IssueSeverity;
  message: string;
  cells: [number, number][];
}

/** 把后端静态校验结果与前端路径展开错误合并为统一诊断列表。 */
function toDiagnostics(
  validation: ValidationReport | undefined,
  layout: ResolvedBaseLayout,
): Diagnostic[] {
  const result: Diagnostic[] = (validation?.issues ?? []).map((issue) => ({
    severity: issue.severity,
    message: issue.message,
    cells: issue.cells,
  }));
  const seen = new Set(result.map((item) => item.message));
  for (const err of layout.pathErrors) {
    const channelName = err.channel === 'pipe' ? '管道' : '传送带';
    const message = `${channelName} #${err.index} 非法：${err.reason}`;
    if (seen.has(message) || result.some((item) => item.message.includes(err.reason))) {
      continue;
    }
    result.push({
      severity: 'error',
      message,
      cells: err.cells,
    });
  }
  return result;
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
    <div className="flex items-center gap-2">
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
  onOpenBuilding,
}: BaseOverviewProps) {
  const occPct =
    validation && validation.total_cells > 0
      ? ((validation.ground_occupied_cells * 100) / validation.total_cells).toFixed(1)
      : '0.0';
  const bomEntries = validation
    ? Object.entries(validation.building_counts).sort((a, b) => b[1] - a[1])
    : [];
  const diagnostics = toDiagnostics(validation, layout);
  const errorCount = diagnostics.filter(
    (diagnostic) => diagnostic.severity === 'error',
  ).length;
  const showDiagnostics = Boolean(validation) || diagnostics.length > 0;

  return (
    <div className="flex h-full w-full flex-col">
      <div className="flex h-11 shrink-0 items-center justify-between gap-2 border-b border-border px-3">
        <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
          OVERVIEW // 基地概览
        </span>
        {showDiagnostics && (
          <Badge
            variant={errorCount === 0 ? 'success' : 'destructive'}
          >
            {errorCount === 0 ? '校验通过' : `${errorCount} 错误`}
          </Badge>
        )}
      </div>

      <ScrollArea className="flex-1">
        <div className="space-y-4 p-3">
          {/* 基地核心指标 */}
          {validation && (
            <section>
              <span className="font-mono mb-2 block text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
                METRICS // 基地规格
              </span>
              <div className="grid grid-cols-2 gap-2">
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-3xs text-muted-foreground">网格尺寸</div>
                  <div className="font-mono mt-0.5 text-sm font-semibold">
                    {validation.width} × {validation.height}
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-3xs text-muted-foreground">地面占用率</div>
                  <div className="font-mono mt-0.5 text-sm font-semibold">
                    {occPct}%
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-3xs text-muted-foreground">传送带 / 管道</div>
                  <div className="font-mono mt-0.5 text-sm font-semibold">
                    {validation.belt_cells} / {validation.pipe_cells}
                  </div>
                </div>
                <div className="border border-border bg-background/50 p-2">
                  <div className="text-3xs text-muted-foreground">额定功率</div>
                  <div className="font-mono mt-0.5 text-sm font-semibold">
                    {validation.power_demand}
                  </div>
                </div>
              </div>
            </section>
          )}

          {/* 静态校验报告 */}
          {showDiagnostics && (
            <section>
              <span className="font-mono mb-2 block text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
                DIAGNOSTICS // 蓝图检查
              </span>
              {diagnostics.length === 0 ? (
                <div className="flex items-center gap-2 border border-emerald-700/20 bg-emerald-50/70 px-2 py-2 text-xs text-emerald-900">
                  <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-emerald-700" />
                  <span>空间占用、高度跨越、供电与端口均无冲突</span>
                </div>
              ) : (
                <div className="space-y-2">
                  {diagnostics.map((item, i) => {
                    const coord = item.cells[0];
                    const isError = item.severity === 'error';
                    return (
                      <button
                        key={`diag-${i}`}
                        type="button"
                        disabled={!coord}
                        onClick={() => coord && onFocusCell(coord[0], coord[1])}
                        className={
                          isError
                            ? 'flex w-full items-start gap-2 border border-destructive/30 bg-destructive/5 px-2 py-2 text-left text-2xs text-destructive hover:bg-destructive/10 disabled:cursor-default cursor-pointer'
                            : 'flex w-full items-start gap-2 border border-amber-600/30 bg-amber-50 px-2 py-2 text-left text-2xs text-amber-900 hover:bg-amber-100/70 disabled:cursor-default cursor-pointer'
                        }
                      >
                        <AlertTriangle
                          className={`mt-0.5 h-3.5 w-3.5 shrink-0 ${
                            isError ? '' : 'text-amber-600'
                          }`}
                        />
                        <span className="min-w-0 flex-1">{item.message}</span>
                        {coord && (
                          <span className="font-mono shrink-0 text-3xs opacity-70">
                            {coord[0]},{coord[1]}
                          </span>
                        )}
                      </button>
                    );
                  })}
                </div>
              )}
            </section>
          )}

          {/* 设备 BOM 统计：整段折叠收纳，展开后全量列出 */}
          <CollapsibleSection
            title="BOM // 实建设备"
            hint={`${bomEntries.length} 类 / ${layout.buildings.length} 台`}
            defaultOpen
          >
            <div className="divide-y divide-border/60 border-y border-border">
              {bomEntries.map(([id, count]) => {
                const def = buildingMap.get(id);
                const catStyle = def
                  ? CATEGORY_STYLES[def.category]
                  : CATEGORY_STYLES.functional;
                return (
                  <button
                    key={id}
                    type="button"
                    onClick={() => onOpenBuilding(id)}
                    title={`查看设备：${def?.name ?? id}`}
                    className="flex w-full items-center justify-between gap-2 px-1 py-1 text-left text-2xs transition-colors hover:bg-accent/70 cursor-pointer"
                  >
                    <div className="flex min-w-0 items-center gap-2">
                      <BuildingIcon
                        buildingId={id}
                        className="h-4 w-4 shrink-0"
                        fallbackIconClassName="h-3.5 w-3.5"
                      />
                      <span
                        className="h-2 w-2 shrink-0"
                        style={{ backgroundColor: catStyle.accentCss }}
                      />
                      <span className="truncate text-foreground">
                        {def?.name ?? id}
                      </span>
                    </div>
                    <span className="font-mono shrink-0 text-2xs text-muted-foreground">
                      ×{count}
                    </span>
                  </button>
                );
              })}
            </div>
          </CollapsibleSection>

          {/* 精简工程图例 */}
          <CollapsibleSection title="LEGEND // 符号图例">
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
                label="明相位"
              />
              <LegendSwatch
                color={CANVAS_PALETTE.projectionDarkBorder}
                label="晦相位"
              />
              <LegendSwatch
                color={CANVAS_PALETTE.projectionEquilibriumBorder}
                label="衡相位"
              />
            </div>
          </CollapsibleSection>
        </div>
      </ScrollArea>
    </div>
  );
}
