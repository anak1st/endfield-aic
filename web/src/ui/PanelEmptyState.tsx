/**
 * 常驻侧边栏待机空态：未选中目标时的终末地工业终端待机界面。
 *
 * 顶部状态条 + 居中精密准星徽记与引导说明 + 可选底部统计指标卡，
 * 让常驻侧栏在默认无选中时保持饱满、平衡与游戏机能质感。
 */

import type { LucideIcon } from 'lucide-react';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';

/** 细密工业网格底纹。 */
const RETICLE_GRID_STYLE = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.05) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.05) 1px, transparent 1px)',
  backgroundSize: '12px 12px',
};

interface PanelEmptyStateProps {
  /** 顶部英文语义代号（如 `INSPECTOR // STANDBY`）。 */
  code: string;
  /** 居中图标。 */
  icon: LucideIcon;
  /** 主引导标题。 */
  title: string;
  /** 简短操作说明。 */
  description: string;
  /** 可选底部上下文统计（如当前筛选数、地区/蓝图数）。 */
  metrics?: KVEntry[];
  /** 底部统计区小节标题。 */
  metricsTitle?: string;
}

export function PanelEmptyState({
  code,
  icon: Icon,
  title,
  description,
  metrics,
  metricsTitle,
}: PanelEmptyStateProps) {
  return (
    <div className="flex h-full w-full flex-col">
      <header className="flex h-11 shrink-0 items-center justify-between border-b border-border px-4">
        <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
          {code}
        </span>
        <span className="inline-flex items-center gap-1.5 font-mono text-3xs text-muted-foreground">
          <span className="aic-standby-pulse h-1.5 w-1.5 rounded-full bg-signal ring-1 ring-foreground/25" />
          <span>IDLE</span>
        </span>
      </header>

      <div className="flex min-h-0 flex-1 flex-col items-center justify-center px-5 py-6 text-center">
        {/* 精密工业四角瞄准准星徽记 */}
        <div
          className="relative flex h-24 w-24 items-center justify-center border border-border/80 bg-background/70"
          style={RETICLE_GRID_STYLE}
        >
          <span className="absolute -left-px -top-px h-2.5 w-2.5 border-l-2 border-t-2 border-foreground/70" />
          <span className="absolute -right-px -top-px h-2.5 w-2.5 border-r-2 border-t-2 border-foreground/70" />
          <span className="absolute -bottom-px -left-px h-2.5 w-2.5 border-b-2 border-l-2 border-foreground/70" />
          <span className="absolute -bottom-px -right-px h-2.5 w-2.5 border-b-2 border-r-2 border-foreground/70" />

          <span className="absolute inset-x-3 top-1/2 h-px -translate-y-1/2 bg-border/60" />
          <span className="absolute inset-y-3 left-1/2 w-px -translate-x-1/2 bg-border/60" />

          <span className="relative flex h-10 w-10 items-center justify-center border border-border bg-card shadow-xs">
            <Icon className="h-4.5 w-4.5 text-muted-foreground" />
          </span>
        </div>

        <h2 className="mt-4 text-xs font-semibold text-foreground">{title}</h2>
        <p className="mt-1.5 max-w-[210px] text-2xs leading-relaxed text-muted-foreground">
          {description}
        </p>
      </div>

      {metrics && metrics.length > 0 && (
        <footer className="shrink-0 border-t border-border bg-background/50 p-4">
          {metricsTitle && (
            <div className="font-mono mb-2 text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
              {metricsTitle}
            </div>
          )}
          <KVGrid entries={metrics} />
        </footer>
      )}
    </div>
  );
}
