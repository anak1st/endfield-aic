/**
 * 游戏路径侧栏「运行」页签：展示当前路径格上的在途物品。
 */

import type { ResolvedPath } from '@/domain/geometry';
import { simFrameBuffer } from '@/domain/simBuffer';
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
  const cellKeys = new Set(segment.cells.map((cell) => `${cell.x},${cell.y}`));
  const counts = new Map<string, number>();
  let total = 0;
  for (const item of simFrameBuffer.cellItems) {
    if (item.channel !== channel) continue;
    if (!cellKeys.has(`${item.x},${item.y}`)) continue;
    counts.set(item.item_id, (counts.get(item.item_id) ?? 0) + 1);
    total += 1;
  }
  const items = Array.from(counts.entries()).sort(
    (a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
  );

  return (
    <ScrollArea className="min-h-0 flex-1">
      <div className="space-y-4 p-3">
        <section className="border border-border bg-background/60 p-3">
          <div className="flex items-center justify-between gap-2">
            <span className="font-mono text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
              FLOW // 在途物品
            </span>
            <span className="font-mono text-2xs text-foreground">
              {total} 件
            </span>
          </div>
          <p className="mt-1.5 text-xs text-muted-foreground">
            本段共 {segment.cells.length} 格，当前有 {total} 件物品在途。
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
