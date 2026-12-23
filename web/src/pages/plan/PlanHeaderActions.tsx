/**
 * 配方分析页头动作：依赖树展开/收起、可选列显隐与求解提示弹层。
 */

import {
  AlertTriangle,
  Check,
  ChevronsDownUp,
  ChevronsUpDown,
  Info,
  SlidersHorizontal,
} from 'lucide-react';
import { Popover } from 'radix-ui';
import type { PlanResult } from '@/domain/model/plan';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { Z_LAYER } from '@/ui/layers';
import {
  type AnalysisTab,
  DEFAULT_VISIBLE_COLUMNS,
  type OptionalColumnKey,
  TAB_OPTIONAL_COLUMNS,
} from './analysis/columns';

interface PlanHeaderActionsProps {
  tab: AnalysisTab;
  plan: PlanResult | null;
  visibleColumns: Record<OptionalColumnKey, boolean>;
  onToggleColumn: (key: OptionalColumnKey) => void;
  onResetTabColumns: () => void;
  onExpandAll: () => void;
  onCollapseAll: () => void;
}

export function PlanHeaderActions({
  tab,
  plan,
  visibleColumns,
  onToggleColumn,
  onResetTabColumns,
  onExpandAll,
  onCollapseAll,
}: PlanHeaderActionsProps) {
  const warnings = plan?.warnings ?? [];
  const hasWarnLevel = warnings.some((w) => w.level === 'warn');
  const tabOptionalCols = TAB_OPTIONAL_COLUMNS[tab];
  const hasCustomCols = tabOptionalCols.some(
    (col) => visibleColumns[col.key] !== DEFAULT_VISIBLE_COLUMNS[col.key],
  );

  return (
    <>
      {tab === 'tree' && plan && (
        <>
          <Button
            size="default"
            variant="outline"
            onClick={onExpandAll}
          >
            <ChevronsUpDown className="h-3.5 w-3.5" />
            <span>展开全部</span>
          </Button>
          <Button size="default" variant="outline" onClick={onCollapseAll}>
            <ChevronsDownUp className="h-3.5 w-3.5" />
            <span>收起全部</span>
          </Button>
        </>
      )}

      {tabOptionalCols.length > 0 && (
        <Popover.Root>
          <Popover.Trigger asChild>
            <Button size="default" variant="outline">
              <SlidersHorizontal className="h-3.5 w-3.5" />
              <span>显示列</span>
            </Button>
          </Popover.Trigger>
          <Popover.Portal>
            <Popover.Content
              align="end"
              sideOffset={6}
              className={`${Z_LAYER.POPOVER} aic-popover-in w-48 rounded-[2px] border border-foreground/20 bg-card p-1.5 shadow-lg outline-none`}
            >
              <div className="mb-1 flex items-center justify-between border-b border-border px-1.5 pb-1 text-3xs text-muted-foreground">
                <span className="font-medium text-foreground">
                  可选列显示
                </span>
                {hasCustomCols && (
                  <button
                    type="button"
                    onClick={onResetTabColumns}
                    className="text-3xs text-muted-foreground hover:text-foreground cursor-pointer"
                  >
                    恢复默认
                  </button>
                )}
              </div>
              <div className="space-y-0.5">
                {tabOptionalCols.map((col) => {
                  const checked = visibleColumns[col.key];
                  return (
                    <button
                      key={col.key}
                      type="button"
                      onClick={() => onToggleColumn(col.key)}
                      className="flex h-7 w-full items-center justify-between rounded-[2px] px-2 text-xs text-foreground transition-colors hover:bg-accent cursor-pointer"
                    >
                      <span>{col.label}</span>
                      <span
                        className={`inline-flex h-4 w-4 items-center justify-center rounded-[2px] border ${
                          checked
                            ? 'border-foreground bg-foreground text-card'
                            : 'border-border bg-card'
                        }`}
                      >
                        {checked && <Check className="h-3 w-3" />}
                      </span>
                    </button>
                  );
                })}
              </div>
            </Popover.Content>
          </Popover.Portal>
        </Popover.Root>
      )}

      {warnings.length > 0 && (
        <Popover.Root>
          <Popover.Trigger asChild>
            <button
              type="button"
              className={`inline-flex h-7 items-center gap-1.5 rounded-[2px] border px-2.5 text-xs font-medium transition-colors cursor-pointer ${
                hasWarnLevel
                  ? 'border-amber-700/35 bg-amber-50 text-amber-900 hover:bg-amber-100/80'
                  : 'border-border bg-card text-muted-foreground hover:bg-accent hover:text-foreground'
              }`}
            >
              {hasWarnLevel ? (
                <AlertTriangle className="h-3.5 w-3.5 shrink-0 text-amber-700" />
              ) : (
                <Info className="h-3.5 w-3.5 shrink-0" />
              )}
              <span className="font-mono">{warnings.length} 条提示</span>
            </button>
          </Popover.Trigger>
          <Popover.Portal>
            <Popover.Content
              align="end"
              sideOffset={6}
              className={`${Z_LAYER.POPOVER} aic-popover-in w-96 rounded-[2px] border border-foreground/20 bg-card p-3 shadow-lg outline-none`}
            >
              <div className="mb-2 border-b border-border pb-1.5 text-xs font-semibold text-foreground">
                求解提示
              </div>
              <ScrollArea viewportClassName="max-h-64 [&>div]:!block">
                <ul className="space-y-2 pr-2">
                  {warnings.map((w, idx) => (
                    <li
                      key={idx}
                      className="flex items-start gap-2 text-2xs leading-relaxed text-foreground"
                    >
                      {w.level === 'warn' ? (
                        <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-700" />
                      ) : (
                        <Info className="mt-0.5 h-3.5 w-3.5 shrink-0 text-muted-foreground" />
                      )}
                      <span>{w.message}</span>
                    </li>
                  ))}
                </ul>
              </ScrollArea>
            </Popover.Content>
          </Popover.Portal>
        </Popover.Root>
      )}
    </>
  );
}
