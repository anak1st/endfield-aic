/**
 * 局内生产报表大弹窗：一张不拆栏的大表格，一行对应一个物品。
 *
 * 列从左到右为收藏星标、物品、历史曲线、现状、理论。历史曲线把生产和消耗叠在同一坐标系中：
 * 蓝为生产、黄为消耗、消耗大于生产的不足区域为橙。现状和理论只给数字；阵列在理论列
 * 显示共享转化容量的单项上限，同一阵列区的多个可转化物品不可相加。
 */

import { Dialog } from 'radix-ui';
import { ChartLine, RefreshCw, Star, X } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { ITEM_MAP, REGION_MAP } from '@/domain/catalog/data';
import {
  PRODUCTION_REPORT_RANGES,
  formatRatePerMin,
  productionRangeDef,
  productionSeriesFor,
  type ProductionRangeKey,
} from '@/domain/game/productionReport';
import type { ItemCategory } from '@/domain/model/catalog';
import type {
  ProductionRate,
  ProductionReport,
} from '@/domain/model/game';
import {
  ITEM_CATEGORY_LABELS,
  ITEM_CATEGORY_ORDER,
} from '@/domain/view/catalogDisplay';
import { PRODUCTION_FLOW_COLORS } from '@/domain/view/palette';
import { fetchProductionReport } from '@/services/http/session';
import { useEntityNavStore } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { SearchInput } from '@/ui/SearchInput';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';
import { ProductionHistorySparkline } from './ProductionHistorySparkline';

/** 生产报表的轮询间隔（毫秒）。 */
const REPORT_POLL_MS = 1000;

/** 物品种类筛选值。 */
type CategoryFilter = ItemCategory | 'all';

const CATEGORY_FILTERS: ReadonlyArray<{ key: CategoryFilter; label: string }> = [
  { key: 'all', label: '全部' },
  ...ITEM_CATEGORY_ORDER.map((category) => ({
    key: category,
    label: ITEM_CATEGORY_LABELS[category],
  })),
];

interface ProductionReportDialogProps {
  /** 是否显示生产报表。 */
  open: boolean;
  /** 打开或关闭生产报表。 */
  onOpenChange: (open: boolean) => void;
}

/** 现状/理论单元格：只显示生产与消耗数值，用颜色对应两条历史曲线。 */
function RateNumbers({ rate }: { rate: ProductionRate }) {
  const consumptionColor =
    rate.consumed_per_min > rate.produced_per_min
      ? PRODUCTION_FLOW_COLORS.deficitText
      : PRODUCTION_FLOW_COLORS.consumptionText;
  return (
    <div className="font-mono flex flex-col items-start gap-0.5 text-sm font-semibold tabular-nums">
      <span
        className="leading-[1.2]"
        style={{ color: PRODUCTION_FLOW_COLORS.productionText }}
        title="生产"
      >
        {formatRatePerMin(rate.produced_per_min)}
      </span>
      <span
        className="leading-[1.2]"
        style={{ color: consumptionColor }}
        title="消耗"
      >
        {formatRatePerMin(rate.consumed_per_min)}
      </span>
    </div>
  );
}

/** 读取报表的加载/失败态，替换表格主体槽位且保持弹窗高度。 */
function ReportState({
  loading,
  error,
  onRetry,
}: {
  loading: boolean;
  error: string | null;
  onRetry: () => void;
}) {
  if (loading) {
    return (
      <div
        role="status"
        className="flex h-full flex-1 items-center justify-center px-6 text-xs text-muted-foreground"
      >
        正在汇总历史曲线与现状、理论…
      </div>
    );
  }
  return (
    <div
      role="alert"
      className="flex h-full flex-1 flex-col items-center justify-center gap-2.5 px-6 text-center"
    >
      <p className="text-xs font-medium text-destructive">生产报表读取失败</p>
      <p className="max-w-md text-xs leading-relaxed text-muted-foreground">
        {error || '无法读取当前会话的生产报表'}
      </p>
      <Button variant="outline" size="sm" onClick={onRetry}>
        <RefreshCw className="h-3 w-3" />
        重新读取
      </Button>
    </div>
  );
}

/** 生产报表弹窗主体。 */
export function ProductionReportDialog({
  open,
  onOpenChange,
}: ProductionReportDialogProps) {
  const region = useGameStore((state) => state.viewRegion);
  const sessionId = useGameStore((state) => state.session?.session_id ?? null);
  const favoriteItems = useGameStore((state) => state.favoriteItems);
  const setFavoriteItem = useGameStore((state) => state.setFavoriteItem);
  const entityOpen = useEntityNavStore((state) => state.stack.length > 0);
  const [report, setReport] = useState<ProductionReport | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [reloadKey, setReloadKey] = useState(0);
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<CategoryFilter>('all');
  const [rangeKey, setRangeKey] = useState<ProductionRangeKey>('60m');

  useEffect(() => {
    if (!open || !region || !sessionId) return;
    let disposed = false;
    let timer: number | undefined;
    const controller = new AbortController();
    setLoading(true);
    setError(null);

    const load = async () => {
      try {
        const next = await fetchProductionReport(region, controller.signal);
        if (disposed || next.session_id !== sessionId || next.region !== region) {
          return;
        }
        setReport(next);
        setError(null);
        setLoading(false);
      } catch (caught: unknown) {
        if (disposed) return;
        setError(
          caught instanceof Error ? caught.message : '生产报表读取失败',
        );
        setLoading(false);
      } finally {
        if (!disposed) {
          timer = window.setTimeout(() => {
            void load();
          }, REPORT_POLL_MS);
        }
      }
    };

    void load();
    return () => {
      disposed = true;
      if (timer !== undefined) window.clearTimeout(timer);
      controller.abort();
    };
  }, [open, region, sessionId, reloadKey]);

  const visibleReport =
    report && report.session_id === sessionId && report.region === region
      ? report
      : null;
  const rangeDef = productionRangeDef(rangeKey);
  const favoriteSet = useMemo(() => new Set(favoriteItems), [favoriteItems]);
  const filteredItems = useMemo(() => {
    if (!visibleReport) return [];
    const term = query.trim().toLowerCase();
    return visibleReport.items
      .filter((row) => {
        const item = ITEM_MAP.get(row.item);
        if (category !== 'all' && item?.category !== category) return false;
        if (!term) return true;
        return (
          (item?.name ?? '').toLowerCase().includes(term) ||
          row.item.toLowerCase().includes(term)
        );
      })
      .sort(
        (left, right) =>
          Number(favoriteSet.has(right.item)) -
          Number(favoriteSet.has(left.item)),
      );
  }, [category, favoriteSet, query, visibleReport]);
  const regionName =
    visibleReport?.region_name ??
    (region ? (REGION_MAP.get(region)?.name ?? region) : '');

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.GAME_DIALOG} aic-backdrop-in bg-foreground/25 backdrop-blur-[1px]`}
        />
        <Dialog.Content
          aria-describedby="production-report-description"
          onEscapeKeyDown={(event) => {
            if (entityOpen) event.preventDefault();
          }}
          className={`fixed left-1/2 top-1/2 ${Z_LAYER.GAME_DIALOG} aic-dialog-in flex h-[var(--overlay-height)] max-h-[calc(100vh-2rem)] w-[var(--overlay-width)] max-w-[calc(100vw-2rem)] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-[2px] border border-border bg-card shadow-xl focus-visible:outline-none`}
        >
          <Dialog.Description id="production-report-description" className="sr-only">
            每个物品占一行，依次展示历史曲线、最近完整 1 分钟的实际数值和理论满载数值。
          </Dialog.Description>

          <header className="flex h-12 shrink-0 items-center justify-between gap-4 border-b border-border bg-card px-5">
            <div className="flex min-w-0 items-center gap-2.5">
              <span
                aria-hidden
                className="h-3.5 w-1 shrink-0 bg-signal ring-1 ring-foreground/20"
              />
              <ChartLine className="h-4 w-4 shrink-0 text-muted-foreground" />
              <Dialog.Title className="truncate text-sm font-semibold text-foreground">
                生产报表
              </Dialog.Title>
              {regionName && (
                <span className="font-mono ml-1 truncate text-3xs text-muted-foreground">
                  / {regionName}
                </span>
              )}
            </div>

            <div className="flex shrink-0 items-center gap-3">
              {visibleReport && error && (
                <button
                  type="button"
                  onClick={() => setReloadKey((value) => value + 1)}
                  className="inline-flex items-center gap-1 text-3xs text-destructive hover:underline cursor-pointer"
                  title={error}
                >
                  <RefreshCw className="h-3 w-3" />
                  更新失败 · 重试
                </button>
              )}
              <Button
                size="icon"
                variant="ghost"
                aria-label="关闭生产报表"
                title="关闭生产报表"
                onClick={() => onOpenChange(false)}
              >
                <X className="h-4 w-4" />
              </Button>
            </div>
          </header>

          {!visibleReport ? (
            <ReportState
              loading={loading || !error}
              error={error}
              onRetry={() => setReloadKey((value) => value + 1)}
            />
          ) : visibleReport.items.length === 0 ? (
            <div
              role="status"
              className="flex min-h-0 flex-1 flex-col items-center justify-center gap-1.5 px-6 text-center"
            >
              <p className="text-xs text-muted-foreground">
                该地区还没有可显示的生产或消耗记录
              </p>
            </div>
          ) : (
            <>
              <div className="flex h-11 shrink-0 items-center gap-2.5 border-b border-border bg-background/35 px-4">
                <SearchInput
                  value={query}
                  onValueChange={setQuery}
                  placeholder="筛选物品名称或 ID"
                  ariaLabel="筛选生产报表物品"
                  className="w-[200px] shrink-0"
                  inputClassName="w-full lg:w-full"
                />
                <div
                  role="group"
                  aria-label="按物品种类筛选"
                  className="flex shrink-0 items-center rounded-[2px] border border-border bg-muted p-0.5"
                >
                  {CATEGORY_FILTERS.map((option) => {
                    const active = option.key === category;
                    return (
                      <button
                        key={option.key}
                        type="button"
                        aria-pressed={active}
                        onClick={() => setCategory(option.key)}
                        className={cn(
                          'h-6 rounded-[2px] px-2 text-3xs font-medium whitespace-nowrap transition-colors cursor-pointer',
                          active
                            ? 'bg-card text-foreground shadow-[inset_0_-2px_0_0_var(--signal)]'
                            : 'text-muted-foreground hover:text-foreground',
                        )}
                      >
                        {option.label}
                      </button>
                    );
                  })}
                </div>
                <div className="ml-auto flex shrink-0 items-center">
                  <div
                    role="group"
                    aria-label="历史曲线时间范围"
                    className="flex items-center rounded-[2px] border border-border bg-muted p-0.5"
                  >
                    {PRODUCTION_REPORT_RANGES.map((item) => {
                      const active = item.key === rangeKey;
                      return (
                        <button
                          key={item.key}
                          type="button"
                          aria-pressed={active}
                          onClick={() => setRangeKey(item.key)}
                          className={cn(
                            'h-6 rounded-[2px] px-2 text-3xs font-medium whitespace-nowrap transition-colors cursor-pointer',
                            active
                              ? 'bg-card text-foreground shadow-[inset_0_-2px_0_0_var(--signal)]'
                              : 'text-muted-foreground hover:text-foreground',
                          )}
                        >
                          {item.label}
                        </button>
                      );
                    })}
                  </div>
                </div>
              </div>

              <ScrollArea className="min-h-0 flex-1" orientation="both">
                <table className="w-full min-w-[900px] table-fixed border-collapse">
                  <colgroup>
                    <col className="w-[42px]" />
                    <col className="w-[220px]" />
                    <col />
                    <col className="w-[96px]" />
                    <col className="w-[96px]" />
                  </colgroup>
                  <thead className="sticky top-0 z-10 bg-card shadow-[inset_0_-1px_0_0_var(--border)]">
                    <tr>
                      <th scope="col" className="h-9 px-0 text-center align-middle">
                        <span className="sr-only">收藏</span>
                      </th>
                      <th className="h-9 px-4 text-left align-middle text-3xs font-semibold tracking-wide text-muted-foreground">
                        物品
                      </th>
                      <th className="h-9 px-3 text-left align-middle text-xs font-semibold text-foreground">
                        历史曲线
                      </th>
                      <th className="h-9 px-3 text-left align-middle">
                        <span className="text-xs font-semibold text-foreground">
                          现状
                        </span>
                        <span className="font-mono ml-1 text-3xs font-normal text-muted-foreground">
                          /min
                        </span>
                      </th>
                      <th
                        className="h-9 px-3 pr-4 text-left align-middle"
                        title="阵列转化为共享上限，不同物品不能相加"
                      >
                        <span className="text-xs font-semibold text-foreground">
                          理论
                        </span>
                        <span className="font-mono ml-1 text-3xs font-normal text-muted-foreground">
                          /min
                        </span>
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {filteredItems.length === 0 ? (
                      <tr>
                        <td
                          colSpan={5}
                          className="h-40 text-center text-xs text-muted-foreground"
                        >
                          没有匹配的物品
                        </td>
                      </tr>
                    ) : (
                      filteredItems.map((row) => {
                        const name = ITEM_MAP.get(row.item)?.name ?? row.item;
                        const series = productionSeriesFor(row, rangeKey);
                        const favorite = favoriteSet.has(row.item);
                        return (
                          <tr
                            key={row.item}
                            className="h-[62px] border-b border-border/60 transition-colors hover:bg-accent/30"
                          >
                            <td className="py-2 pl-3 pr-0">
                              <button
                                type="button"
                                aria-pressed={favorite}
                                aria-label={`${name}：${favorite ? '取消收藏' : '收藏'}`}
                                title={favorite ? '取消收藏' : '收藏'}
                                onClick={() =>
                                  void setFavoriteItem(row.item, !favorite)
                                }
                                className="flex h-7 w-7 items-center justify-center rounded-[2px] text-muted-foreground transition-colors hover:bg-muted hover:text-foreground cursor-pointer"
                              >
                                <Star
                                  className={cn(
                                    'h-4 w-4',
                                    favorite &&
                                      'fill-amber-400 text-amber-500',
                                  )}
                                />
                              </button>
                            </td>
                            <td className="px-4 py-2">
                              <div className="flex min-w-0 items-center gap-2.5">
                                <img
                                  src={`/assets/icons/items/${row.item}.webp`}
                                  alt=""
                                  draggable={false}
                                  className="h-8 w-8 shrink-0 object-contain"
                                />
                                <div className="min-w-0">
                                  <div
                                    className="truncate text-xs font-medium text-foreground"
                                    title={name}
                                  >
                                    {name}
                                  </div>
                                  <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                                    {row.item}
                                  </div>
                                </div>
                              </div>
                            </td>
                            <td className="px-3 py-2">
                              <ProductionHistorySparkline
                                series={series}
                                range={rangeDef}
                                itemName={name}
                              />
                            </td>
                            <td className="px-3 py-2">
                              <RateNumbers rate={row.actual} />
                            </td>
                            <td className="px-3 py-2 pr-4">
                              <RateNumbers rate={row.theoretical} />
                            </td>
                          </tr>
                        );
                      })
                    )}
                  </tbody>
                </table>
              </ScrollArea>
            </>
          )}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
