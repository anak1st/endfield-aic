/**
 * 重建供应端口定时清除倒计时视图：
 *
 * 重建供应端口并非加工生产设备，而是每 10 秒按 5 : 5 : 10 比例成套扣除共享缓存物品的定时器。
 * 倒计时严格随仿真时钟持续运行（仅在游戏暂停时冻结），不受库存增减影响重置或闪烁。
 */

import { useLayoutEffect, useMemo, useRef } from 'react';
import { ITEM_MAP, RECIPE_INDEX } from '@/domain/catalog/data';
import type { ChannelProgressFrame, SlotItemFrame } from '@/domain/model/game';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import { formatTicks } from '@/domain/view/deviceRuntime';
import { sampleSimElapsedTicks } from '@/engine/simBuffer';
import { openEntity } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Badge } from '@/ui/Badge';
import { Section } from '@/ui/Section';

interface RebuildingCountdownSectionProps {
  channel: ChannelProgressFrame | undefined;
  /** 共享任务缓存中当前各物品数量。 */
  inputs: SlotItemFrame[];
}

/** 重建供应端口「定时清除」倒计时与配额核对段。 */
export function RebuildingCountdownSection({
  channel,
  inputs,
}: RebuildingCountdownSectionProps) {
  const paused = useGameStore((s) => s.paused);
  const wsStatus = useGameStore((s) => s.wsStatus);
  const recipe = channel ? RECIPE_INDEX.byId.get(channel.recipe) : undefined;
  const stockByItem = useMemo(
    () => new Map(inputs.map((slot) => [slot.item, slot.count])),
    [inputs],
  );

  const quotas = useMemo(
    () =>
      (recipe?.inputs ?? []).map((input) => {
        const stored = stockByItem.get(input.item) ?? 0;
        const required = input.amount;
        return {
          itemId: input.item,
          name: ITEM_MAP.get(input.item)?.name ?? input.item,
          stored,
          required,
          ready: stored >= required,
        };
      }),
    [recipe, stockByItem],
  );

  const allReady = quotas.length > 0 && quotas.every((quota) => quota.ready);
  const live = Boolean(channel) && !paused && wsStatus === 'connected';
  const totalTicks = Math.max(1, channel?.total_ticks ?? 20);
  const initialRemaining = channel
    ? live
      ? Math.max(
          0,
          channel.remaining_ticks - sampleSimElapsedTicks(performance.now()),
        )
      : Math.max(0, Math.min(totalTicks, channel.remaining_ticks))
    : totalTicks;

  const countdownHostRef = useRef<HTMLSpanElement>(null);

  // 倒计时文本由 rAF 高频改写；React 仅持有空的宿主 span，避免卸载时子节点冲突。
  useLayoutEffect(() => {
    const host = countdownHostRef.current;
    if (!host) return;
    const node = document.createTextNode(formatTicks(initialRemaining));
    host.replaceChildren(node);
    if (!live || !channel) {
      return () => {
        node.remove();
      };
    }

    let frame = 0;
    const update = () => {
      const elapsed = sampleSimElapsedTicks(performance.now());
      const remaining = Math.max(0, channel.remaining_ticks - elapsed);
      node.data = formatTicks(remaining);
      frame = requestAnimationFrame(update);
    };
    frame = requestAnimationFrame(update);
    return () => {
      cancelAnimationFrame(frame);
      node.remove();
    };
  }, [channel, initialRemaining, live]);

  return (
    <Section
      title="DELIVERY // 定时交付"
      trailing={
        <Badge
          variant={allReady ? 'success' : 'outline'}
          className="px-1.5 py-0 text-3xs"
        >
          {allReady ? '本轮待扣除' : '等待补足'}
        </Badge>
      }
    >
      <div className="space-y-2.5 border border-border bg-background/60 px-2.5 py-2.5">
        <div className="flex items-baseline justify-between gap-2 border-b border-border/60 pb-2">
          <div className="min-w-0">
            <div className="text-xs font-medium text-foreground">
              下次清除倒计时
            </div>
            <div className="mt-0.5 text-3xs text-muted-foreground">
              每 {formatTicks(totalTicks)} 成套扣除缓存物品
            </div>
          </div>
          <span
            ref={countdownHostRef}
            className="shrink-0 font-mono text-base font-semibold tabular-nums text-foreground"
          />
        </div>

        {quotas.length > 0 && (
          <div className="space-y-1.5">
            {quotas.map((quota) => (
              <div
                key={quota.itemId}
                className="flex items-center justify-between gap-2 text-2xs"
              >
                <button
                  type="button"
                  onClick={() => openEntity({ kind: 'item', id: quota.itemId })}
                  className="flex min-w-0 items-center gap-1.5 text-left text-foreground underline-offset-2 hover:underline cursor-pointer"
                >
                  <img
                    src={itemIconUrl(quota.itemId)}
                    alt=""
                    className="h-4 w-4 shrink-0 object-contain"
                  />
                  <span className="truncate">{quota.name}</span>
                </button>
                <span className="shrink-0 font-mono text-3xs tabular-nums">
                  <span
                    className={
                      quota.ready
                        ? 'font-medium text-foreground'
                        : 'font-semibold text-destructive'
                    }
                  >
                    {quota.stored}
                  </span>
                  <span className="text-muted-foreground">
                    {' '}
                    / {quota.required}
                  </span>
                </span>
              </div>
            ))}
          </div>
        )}

        <p className="border-t border-border/60 pt-2 text-3xs leading-relaxed text-muted-foreground">
          {allReady
            ? '三项缓存均已达标，倒计时归零时自动成套扣除。'
            : '任意一项不足时本轮跳过扣除，已达标物品留在缓存中。'}
        </p>
      </div>
    </Section>
  );
}
