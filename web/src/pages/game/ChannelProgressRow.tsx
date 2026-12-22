/**
 * 单条运行通道进度行、配方输入输出行与环境满足状态条。
 */

import { useLayoutEffect, useRef, type ReactNode } from 'react';
import { ITEM_MAP, RECIPE_INDEX } from '@/domain/catalog/data';
import type {
  ChannelHaltReason,
  ChannelProgressFrame,
  DeviceEnvironmentFrame,
} from '@/domain/model/game';
import { amountPerMin, environmentKindLabel } from '@/domain/production/recipes';
import { formatTicks } from '@/domain/view/deviceRuntime';
import { isSimFrameFresh, sampleSimElapsedTicks } from '@/engine/simBuffer';
import { ItemChip } from '@/features/recipe/ItemChip';
import { RecipeOutcomeList } from '@/features/recipe/RecipeOutcomeList';
import { openEntity } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Badge } from '@/ui/Badge';

function openItem(itemId: string): void {
  openEntity({ kind: 'item', id: itemId });
}

/** 配方输入/产出的一行。 */
export function RecipeIoRow({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  return (
    <div className="grid grid-cols-[2.25rem_minmax(0,1fr)] items-start gap-1.5">
      <span className="flex h-6 items-center text-3xs text-muted-foreground">
        {label}
      </span>
      <div className="flex min-w-0 flex-wrap items-center gap-1">
        {children}
      </div>
    </div>
  );
}

function EmptyRecipeValue() {
  return (
    <span className="inline-flex h-6 items-center text-3xs text-muted-foreground/70">
      —
    </span>
  );
}

/** 停滞原因对应的中文状态标签、底栏说明与配色。 */
const HALT_META: Record<
  ChannelHaltReason,
  { label: string; detail: string; textClass: string; barClass: string }
> = {
  disabled: {
    label: '已关闭',
    detail: '设备已手动关闭',
    textClass: 'text-muted-foreground',
    barClass: 'bg-muted-foreground/30',
  },
  unpowered: {
    label: '未供电',
    detail: '缺少供电，等待恢复',
    textClass: 'text-destructive',
    barClass: 'bg-destructive/50',
  },
  output_blocked: {
    label: '输出阻塞',
    detail: '加工完成，等待输出',
    textClass: 'text-amber-700',
    barClass: 'bg-amber-500',
  },
  missing_activation: {
    label: '未激活',
    detail: '等待激活供料',
    textClass: 'text-amber-700',
    barClass: 'bg-amber-500/60',
  },
  missing_environment: {
    label: '环境未满足',
    detail: '所需环境未生效',
    textClass: 'text-violet-700',
    barClass: 'bg-violet-500/55',
  },
  missing_inputs: {
    label: '原材料缺失',
    detail: '等待原材料补足',
    textClass: 'text-destructive',
    barClass: 'bg-destructive/45',
  },
};

/** 设备可受环境影响的类别与当前是否满足，通栏内嵌在运行通道上方。 */
export function EnvironmentStatusRow({
  environments,
}: {
  environments: DeviceEnvironmentFrame[];
}) {
  return (
    <div className="flex w-full gap-1.5">
      {environments.map((environment) => (
        <Badge
          key={environment.kind}
          variant={environment.active ? 'environment' : 'outline'}
          title={
            environment.active ? '当前满足该环境条件' : '当前未满足该环境条件'
          }
          className={`min-w-0 flex-1 justify-between gap-1.5 px-2 text-3xs ${
            environment.active ? '' : 'border-dashed text-muted-foreground'
          }`}
        >
          <span className="flex min-w-0 items-center gap-1.5">
            <span
              className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                environment.active
                  ? 'bg-violet-600'
                  : 'bg-muted-foreground/35'
              }`}
            />
            <span className="truncate">
              {environmentKindLabel(environment.kind)}
            </span>
          </span>
          <span className="shrink-0 font-normal opacity-75">
            {environment.active ? '满足' : '未满足'}
          </span>
        </Badge>
      ))}
    </div>
  );
}

/** 单条运行通道：配方输入产出、可插值进度条、精确停滞诊断与缺料高亮。 */
export function ChannelProgressRow({
  channel,
  interpolate,
}: {
  channel: ChannelProgressFrame;
  interpolate: boolean;
}) {
  const wsStatus = useGameStore((s) => s.wsStatus);
  const paused = useGameStore((s) => s.paused);
  const recipe = RECIPE_INDEX.byId.get(channel.recipe);
  const maintenanceEnv =
    recipe &&
    typeof recipe.kind === 'object' &&
    'environment_maintenance' in recipe.kind
      ? recipe.kind.environment_maintenance.environment
      : null;
  const isFormationMaintenance = recipe?.kind === 'formation_maintenance';
  const emission = maintenanceEnv
    ? environmentKindLabel(maintenanceEnv)
    : isFormationMaintenance
      ? '明晦阵列'
      : null;
  const emissionRowLabel = isFormationMaintenance ? '阵列' : '环境';
  const halt = channel.halt ?? null;
  const haltMeta = halt ? HALT_META[halt] : null;
  const missingInputs = new Set(channel.missing_inputs ?? []);
  const total = Math.max(1, channel.total_ticks);
  const syncBroken = wsStatus !== 'connected';
  const frameFreshNow = isSimFrameFresh(performance.now());
  const live =
    interpolate && !paused && !syncBroken && frameFreshNow && halt === null;
  const initialRemaining = live
    ? Math.max(
        0,
        channel.remaining_ticks - sampleSimElapsedTicks(performance.now()),
      )
    : Math.max(0, Math.min(total, channel.remaining_ticks));
  const initialProgress =
    halt === 'output_blocked' || (halt === null && initialRemaining === 0)
      ? 1
      : Math.min(1, Math.max(0, (total - initialRemaining) / total));
  const percent = Math.round(initialProgress * 100);
  const barRef = useRef<HTMLDivElement>(null);
  const percentHostRef = useRef<HTMLSpanElement>(null);
  const remainingHostRef = useRef<HTMLSpanElement>(null);

  // 百分比与剩余时间由 rAF 高频更新：仅在已连接且帧未陈旧时插值，断线或超时即冻结。
  useLayoutEffect(() => {
    const percentHost = percentHostRef.current;
    const remainingHost = remainingHostRef.current;
    if (!percentHost || !remainingHost) return;
    const staleText = '同步中断 · 数据陈旧';
    const initialRemainingText =
      syncBroken || (!paused && !frameFreshNow)
        ? staleText
        : haltMeta
          ? haltMeta.detail
          : `剩余 ${formatTicks(initialRemaining)}`;
    const percentNode = document.createTextNode(`${percent}%`);
    const remainingNode = document.createTextNode(initialRemainingText);
    percentHost.replaceChildren(percentNode);
    remainingHost.replaceChildren(remainingNode);
    if (!live) {
      return () => {
        percentNode.remove();
        remainingNode.remove();
      };
    }

    let frame = 0;
    const update = () => {
      const now = performance.now();
      if (!isSimFrameFresh(now)) {
        remainingNode.data = staleText;
        return;
      }
      const elapsed = sampleSimElapsedTicks(now);
      const remaining = Math.max(0, channel.remaining_ticks - elapsed);
      const progress = Math.min(1, Math.max(0, (total - remaining) / total));
      if (barRef.current) {
        barRef.current.style.width = `${progress * 100}%`;
      }
      percentNode.data = `${Math.round(progress * 100)}%`;
      remainingNode.data = `剩余 ${formatTicks(remaining)}`;
      frame = requestAnimationFrame(update);
    };
    frame = requestAnimationFrame(update);
    return () => {
      cancelAnimationFrame(frame);
      percentNode.remove();
      remainingNode.remove();
    };
  }, [
    channel,
    frameFreshNow,
    haltMeta,
    initialRemaining,
    live,
    paused,
    percent,
    syncBroken,
    total,
  ]);

  return (
    <div className="border border-border bg-background/60 px-2 py-2">
      <div className="flex min-h-6 items-center justify-between gap-2">
        {recipe ? (
          <button
            type="button"
            title="查看配方"
            onClick={(event) => {
              event.stopPropagation();
              openEntity({ kind: 'recipe', id: recipe.id });
            }}
            className="min-w-0 truncate text-left text-xs font-medium text-foreground underline-offset-2 hover:underline cursor-pointer"
          >
            {recipe.name}
          </button>
        ) : (
          <span className="min-w-0 truncate text-xs font-medium text-foreground">
            {channel.recipe}
          </span>
        )}
        <span
          ref={percentHostRef}
          className={
            haltMeta
              ? `shrink-0 text-3xs font-medium leading-none ${haltMeta.textClass}`
              : 'font-mono shrink-0 text-3xs leading-none text-muted-foreground'
          }
        />
      </div>
      {recipe && (
        <div className="mt-1.5 space-y-1 border-t border-border/60 pt-1.5">
          {emission ? (
            <>
              <RecipeIoRow label="激活">
                {recipe.inputs.length > 0 ? (
                  recipe.inputs.map((input) => (
                    <ItemChip
                      key={`act-${input.item}`}
                      itemId={input.item}
                      item={ITEM_MAP.get(input.item)}
                      amount={input.amount}
                      perMin={amountPerMin(recipe, input.amount)}
                      trailing="rate"
                      tone={
                        missingInputs.has(input.item) ? 'missing' : 'activation'
                      }
                      onPick={openItem}
                    />
                  ))
                ) : (
                  <EmptyRecipeValue />
                )}
              </RecipeIoRow>
              <RecipeIoRow label={emissionRowLabel}>
                <Badge
                  variant={isFormationMaintenance ? 'formation' : 'environment'}
                  className="px-1.5 py-0 text-3xs"
                >
                  {emission}
                </Badge>
              </RecipeIoRow>
            </>
          ) : (
            <>
              <RecipeIoRow label="输入">
                {recipe.inputs.length > 0 ||
                recipe.activation_inputs.length > 0 ? (
                  <>
                    {recipe.inputs.map((input) => (
                      <ItemChip
                        key={`in-${input.item}`}
                        itemId={input.item}
                        item={ITEM_MAP.get(input.item)}
                        amount={input.amount}
                        perMin={amountPerMin(recipe, input.amount)}
                        tone={
                          missingInputs.has(input.item) ? 'missing' : 'input'
                        }
                        onPick={openItem}
                      />
                    ))}
                    {recipe.activation_inputs.map((input) => (
                      <ItemChip
                        key={`act-${input.item}`}
                        itemId={input.item}
                        item={ITEM_MAP.get(input.item)}
                        perMin={input.per_min}
                        trailing="rate"
                        tone={
                          halt === 'missing_activation'
                            ? 'missing'
                            : 'activation'
                        }
                        prefix="激活"
                        onPick={openItem}
                      />
                    ))}
                  </>
                ) : (
                  <EmptyRecipeValue />
                )}
              </RecipeIoRow>
              <RecipeIoRow label="产出">
                {recipe.outputs.length > 0 ? (
                  <RecipeOutcomeList
                    recipe={recipe}
                    itemMap={ITEM_MAP}
                    onPickItem={openItem}
                  />
                ) : (
                  <EmptyRecipeValue />
                )}
              </RecipeIoRow>
            </>
          )}
        </div>
      )}
      <div className="mt-1.5 h-1.5 overflow-hidden rounded-[1px] bg-muted">
        <div
          ref={barRef}
          className={`h-full ${haltMeta ? haltMeta.barClass : 'bg-signal'}`}
          style={{ width: `${percent}%` }}
        />
      </div>
      <div className="mt-1 flex items-center justify-between gap-2 font-mono text-3xs text-muted-foreground">
        <span ref={remainingHostRef} />
        <span>总时长 {formatTicks(channel.total_ticks)}</span>
      </div>
    </div>
  );
}
