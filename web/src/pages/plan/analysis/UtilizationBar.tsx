/**
 * 分析表共用的满载率微条。
 */

/** 固定宽度满载率微条。 */
export function UtilizationBar({
  exact,
  actual,
  capped,
}: {
  exact: number;
  actual: number;
  capped?: boolean;
}) {
  const pct = actual > 0 ? Math.min(100, (exact / actual) * 100) : 0;
  return (
    <div className="flex items-center gap-1.5">
      <div className="h-1.5 w-11 shrink-0 overflow-hidden rounded-[2px] bg-secondary">
        <div
          className={`h-full transition-all ${
            capped
              ? 'bg-destructive'
              : pct >= 95
                ? 'bg-emerald-600'
                : 'bg-foreground/70'
          }`}
          style={{ width: `${pct}%` }}
        />
      </div>
      <span className="font-mono w-8 shrink-0 text-right text-3xs text-muted-foreground">
        {Math.round(pct)}%
      </span>
    </div>
  );
}
