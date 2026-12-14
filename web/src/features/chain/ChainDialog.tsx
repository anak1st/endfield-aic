/**
 * 物品横向合成树宽幅弹窗：
 *
 * - 挂在 `Shell` 中，纯白外框与纯白画布，支持在任意物品详情或图鉴物品侧栏打开；
 * - 顶栏与全站 `PageHeader` 保持统一高度（`h-12`），所有操作按钮严格对齐 `h-7`；
 * - 允许在树内直接点击节点弹出 `EntityDialog`（`EntityDialog` 层级高于本弹窗，按 `Esc` 逐层返回）；
 * - 支持一键将当前物品与已选配方路线带入 `/plan` 配方分析工作台。
 */

import { ArrowRight, RotateCcw, X } from 'lucide-react';
import { Dialog } from 'radix-ui';
import { Suspense, lazy, useCallback, useState } from 'react';
import { useNavigate } from 'react-router';
import { itemIconUrl } from '@/domain/catalog';
import { ITEM_MAP } from '@/domain/catalogData';
import { PLAN_PATH } from '@/shell/routes';
import { useChainStore } from '@/store/chainStore';
import { useEntityNavStore } from '@/store/entityNavStore';
import { usePlanStore } from '@/store/planStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';

const LazyItemTreeView = lazy(() =>
  import('./ItemTreeView').then((m) => ({ default: m.ItemTreeView })),
);

export function ChainDialog() {
  const navigate = useNavigate();
  const itemId = useChainStore((s) => s.itemId);
  const recipeOverrides = useChainStore((s) => s.recipeOverrides);
  const setRecipeOverride = useChainStore((s) => s.setRecipeOverride);
  const resetOverrides = useChainStore((s) => s.resetOverrides);
  const closeChain = useChainStore((s) => s.closeChain);

  const entityOpen = useEntityNavStore((s) => s.stack.length > 0);
  const closeEntity = useEntityNavStore((s) => s.close);
  const seedForItem = usePlanStore((s) => s.seedForItem);

  const [metrics, setMetrics] = useState<{ totalNodes: number; layers: number }>(
    { totalNodes: 0, layers: 0 },
  );

  const handleMetricsChange = useCallback(
    (next: { totalNodes: number; layers: number }) => {
      setMetrics((prev) =>
        prev.totalNodes === next.totalNodes && prev.layers === next.layers
          ? prev
          : next,
      );
    },
    [],
  );

  const open = itemId !== null;
  const item = itemId ? ITEM_MAP.get(itemId) : undefined;
  const overrideCount = Object.keys(recipeOverrides).length;

  const handleEnterAnalysis = () => {
    if (!itemId) return;
    seedForItem(itemId, recipeOverrides);
    closeEntity();
    closeChain();
    navigate(PLAN_PATH);
  };

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next && !entityOpen) closeChain();
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.CHAIN_DIALOG} aic-backdrop-in bg-foreground/25 backdrop-blur-[1px]`}
        />
        {itemId && (
          <Dialog.Content
            aria-describedby={undefined}
            onEscapeKeyDown={(event) => {
              if (entityOpen) {
                event.preventDefault();
                return;
              }
              event.preventDefault();
              closeChain();
            }}
            onInteractOutside={(event) => {
              if (entityOpen) event.preventDefault();
            }}
            className={`fixed left-1/2 top-1/2 ${Z_LAYER.CHAIN_DIALOG} aic-dialog-in flex h-[min(86vh,820px)] w-[min(92vw,1360px)] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-[2px] border border-border bg-card shadow-xl focus-visible:outline-none`}
          >
            <Dialog.Title className="sr-only">
              {item?.name ?? itemId} · 横向合成树
            </Dialog.Title>

            {/* 统一 h-12 顶栏，全部按钮严格 h-7 对齐 */}
            <header className="flex h-12 shrink-0 items-center justify-between gap-3 border-b border-border bg-card px-4">
              <div className="flex min-w-0 items-center gap-2.5">
                <div className="grid h-7 w-7 shrink-0 place-items-center rounded-[2px] border border-border bg-background">
                  <img
                    src={itemIconUrl(itemId)}
                    alt=""
                    className="h-5 w-5 object-contain"
                  />
                </div>
                <h2 className="truncate text-sm font-semibold text-foreground">
                  {item?.name ?? itemId}
                </h2>
                <Badge variant="secondary">横向合成树</Badge>
                {metrics.totalNodes > 0 && (
                  <span className="font-mono text-3xs text-muted-foreground">
                    {metrics.totalNodes} 节点 · {metrics.layers} 层
                  </span>
                )}
              </div>

              <div className="flex shrink-0 items-center gap-2">
                {overrideCount > 0 && (
                  <Button
                    size="default"
                    variant="outline"
                    onClick={resetOverrides}
                  >
                    <RotateCcw className="h-3.5 w-3.5" />
                    <span>重置路线 ({overrideCount})</span>
                  </Button>
                )}
                <Button
                  size="default"
                  variant="signal"
                  onClick={handleEnterAnalysis}
                >
                  <span>进入配方分析</span>
                  <ArrowRight className="h-3.5 w-3.5" />
                </Button>
                <Button
                  size="icon"
                  variant="ghost"
                  title="关闭 (ESC)"
                  aria-label="关闭合成树"
                  onClick={closeChain}
                >
                  <X className="h-4 w-4" />
                </Button>
              </div>
            </header>

            <div className="min-h-0 flex-1 bg-card">
              <Suspense
                fallback={
                  <div className="flex h-full items-center justify-center bg-card font-mono text-xs text-muted-foreground">
                    LOADING TREE...
                  </div>
                }
              >
                <LazyItemTreeView
                  rootItemId={itemId}
                  recipeOverrides={recipeOverrides}
                  onSelectRecipe={setRecipeOverride}
                  onMetricsChange={handleMetricsChange}
                />
              </Suspense>
            </div>
          </Dialog.Content>
        )}
      </Dialog.Portal>
    </Dialog.Root>
  );
}
