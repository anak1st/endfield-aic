/**
 * 游戏路径侧栏「运行」页签：展示当前路径格上的在途物品。
 */

import type { ResolvedPath } from '@/domain/layout/geometry';
import { summarizePathOccupancy } from '@/domain/game/pathOccupancy';
import { simFrameBuffer } from '@/store/simBuffer';
import { useGameStore } from '@/store/gameStore';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import { GameItemSlot } from './GameItemSlot';

interface GamePathRuntimePanelProps {
  segment: ResolvedPath;
  isPipe: boolean;
}

/** 路径「运行」页签。 */
export function GamePathRuntimePanel({
  segment,
  isPipe,
}: GamePathRuntimePanelProps) {
  // 帧拍号变化时刷新在途物品统计
  useGameStore((s) => s.tick);

  const channel = isPipe ? 'pipe' : 'belt';
  const { current, capacity, byItem: items } = summarizePathOccupancy(
    segment.cells,
    channel,
    simFrameBuffer.cellItems,
  );
  const occupancyPercent =
    capacity > 0 ? Math.min(100, Math.round((current / capacity) * 100)) : 0;

  return (
    <ScrollArea className="min-h-0 flex-1">
      <div className="space-y-4 p-3">
        <section className="border border-border bg-background/60 p-3">
          <div className="flex items-center justify-between gap-2">
            <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
              FLOW // 在途物品
            </span>
            <span className="font-mono text-2xs text-foreground">
              {current} / {capacity} 件
            </span>
          </div>
          <div
            role="progressbar"
            aria-label={`${isPipe ? '管道' : '传送带'}在途占用`}
            aria-valuemin={0}
            aria-valuemax={capacity}
            aria-valuenow={current}
            className="mt-2 h-1.5 w-full overflow-hidden rounded-[1px] bg-muted"
          >
            <div
              className="h-full bg-foreground transition-[width] duration-150"
              style={{ width: `${occupancyPercent}%` }}
            />
          </div>
          <div className="mt-2 grid grid-cols-2 gap-2 text-xs">
            <div className="border border-border bg-background/70 px-2 py-1.5">
              <div className="text-3xs text-muted-foreground">当前在途</div>
              <div className="font-mono mt-0.5 text-sm font-semibold text-foreground">
                {current} 件
              </div>
            </div>
            <div className="border border-border bg-background/70 px-2 py-1.5">
              <div className="text-3xs text-muted-foreground">总容量</div>
              <div className="font-mono mt-0.5 text-sm font-semibold text-foreground">
                {capacity} 件
              </div>
            </div>
          </div>
          <p className="mt-1.5 text-2xs text-muted-foreground">
            本段共 {capacity} 格，每格最多容纳 1 件物品。
          </p>
        </section>

        <Section title="ITEMS // 在途物品">
          {items.length === 0 ? (
            <p className="text-2xs text-muted-foreground">当前没有在途物品。</p>
          ) : (
            <div className="flex flex-wrap gap-1">
              {items.map(([itemId, count]) => (
                <GameItemSlot key={itemId} itemId={itemId} count={count} />
              ))}
            </div>
          )}
        </Section>
      </div>
    </ScrollArea>
  );
}
