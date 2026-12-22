/**
 * 重建供应端口定时清除倒计时视图：
 *
 * 重建供应端口按 10 秒周期以 5 : 5 : 10 成套扣除共享缓存物品。
 * 倒计时严格随仿真时钟运行（仅在暂停或断线时冻结），不受库存增减影响重置或闪烁。
 */

import { useLayoutEffect, useMemo, useRef } from 'react';
import { ITEM_MAP, RECIPE_INDEX } from '@/domain/catalog/data';
import type { ChannelProgressFrame, SlotItemFrame } from '@/domain/model/game';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import { formatTicks } from '@/domain/view/deviceRuntime';
import { isSimFrameFresh, sampleSimElapsedTicks } from '@/engine/simBuffer';
import { openEntity } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Section } from '@/ui/Section';

interface RebuildingCountdownSectionProps {
  channel: ChannelProgressFrame | undefined;
  /** 共享任务缓存中当前各物品数量。 */
  inputs: SlotItemFrame[];
}

/** 重建供应端口「定时交付」倒计时与本轮扣除配额段。 */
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
          filled: Math.min(stored, required),
          required,
          ready: stored >= required,
        };
      }),
    [recipe, stockByItem],
  );

  const syncBroken = wsStatus !== 'connected';
  const frameFreshNow = isSimFrameFresh(performance.now());
  const live = Boolean(channel) && !paused && !syncBroken && frameFreshNow;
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

  // 倒计时文本由 rAF 高频改写；断线或帧陈旧时立即冻结并提示同步中断。
  useLayoutEffect(() => {
    const host = countdownHostRef.current;
    if (!host) return;
    const frozenText = `${formatTicks(initialRemaining)} · 同步中断`;
    const node = document.createTextNode(
      syncBroken || (!paused && !frameFreshNow)
        ? frozenText
        : formatTicks(initialRemaining),
    );
    host.replaceChildren(node);
    if (!live || !channel) {
      return () => {
        node.remove();
      };
    }

    let frame = 0;
    const update = () => {
      const now = performance.now();
      if (!isSimFrameFresh(now)) {
        node.data = `${node.data} · 同步中断`;
        return;
      }
      const elapsed = sampleSimElapsedTicks(now);
      const remaining = Math.max(0, channel.remaining_ticks - elapsed);
      node.data = formatTicks(remaining);
      frame = requestAnimationFrame(update);
    };
    frame = requestAnimationFrame(update);
    return () => {
      cancelAnimationFrame(frame);
      node.remove();
    };
  }, [channel, frameFreshNow, initialRemaining, live, paused, syncBroken]);

  return (
    <Section title="DELIVERY // 定时交付">
      <div className="space-y-2 border border-border bg-background/60 px-2.5 py-2">
        <div className="flex min-h-6 items-center justify-between gap-2 border-b border-border/60 pb-1.5">
          <span className="truncate text-xs font-medium text-foreground">
            下次清除倒计时
          </span>
          <span
            ref={countdownHostRef}
            className="shrink-0 font-mono text-xs font-medium tabular-nums text-foreground"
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
                    {quota.filled}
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
      </div>
    </Section>
  );
}
