/**
 * 地区共享总仓抽屉（已合并背包概念）：
 *
 * - 展示当前查看地区的独立共享总仓库存与单品容量上限；
 * - 支持按官方分类与关键词筛选、切换「仅看有库存」；
 * - 支持玩家随时手动向当前地区仓库投入、增减或清零任意启动材料（经 WS `adjust_warehouse` 即时同步）；
 * - 点击物品名称可直接呼出全局实体弹窗查看配方与横向合成树。
 */

import { Package, Plus, RotateCcw, Search, X } from 'lucide-react';
import { useMemo, useState } from 'react';
import {
  ITEM_CATEGORY_LABELS,
  ITEM_CATEGORY_ORDER,
  itemIconUrl,
} from '@/domain/catalog';
import { ITEMS, REGION_MAP } from '@/domain/catalogData';
import type { ItemCategory } from '@/domain/types';
import { openEntity } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

export function WarehouseDrawer() {
  const viewRegion = useGameStore((s) => s.viewRegion);
  const warehouse = useGameStore((s) => s.warehouse);
  const warehouseCap = useGameStore((s) => s.warehouseCap);
  const adjustWarehouse = useGameStore((s) => s.adjustWarehouse);
  const setDrawer = useGameStore((s) => s.setDrawer);

  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<'all' | ItemCategory>('all');
  const [nonZeroOnly, setNonZeroOnly] = useState(false);
  const [editingItem, setEditingItem] = useState<string | null>(null);
  const [draftValue, setDraftValue] = useState('');

  const regionDef = viewRegion ? REGION_MAP.get(viewRegion) : null;
  const nonZeroCount = useMemo(
    () => Object.values(warehouse).filter((v) => v > 0).length,
    [warehouse],
  );

  // 共享总仓存放固态物品；支持全部固态物品手动放入作为启动料
  const filteredItems = useMemo(() => {
    const q = query.trim().toLowerCase();
    return ITEMS.filter((item) => {
      if (typeof item.form === 'string') return false;
      if (category !== 'all' && item.category !== category) return false;
      const count = warehouse[item.id] ?? 0;
      if (nonZeroOnly && count <= 0) return false;
      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.id.toLowerCase().includes(q)
      );
    }).sort((a, b) => {
      const ca = warehouse[a.id] ?? 0;
      const cb = warehouse[b.id] ?? 0;
      if (ca > 0 && cb === 0) return -1;
      if (ca === 0 && cb > 0) return 1;
      return 0;
    });
  }, [category, nonZeroOnly, query, warehouse]);

  const commitDraft = (itemId: string) => {
    const parsed = Number.parseInt(draftValue.trim(), 10);
    setEditingItem(null);
    if (!Number.isFinite(parsed) || parsed < 0) return;
    void adjustWarehouse(itemId, { set: parsed });
  };

  return (
    <aside
      className={cn(
        `fixed bottom-4 right-24 top-12 ${Z_LAYER.POPOVER}`,
        'aic-popover-in flex w-[380px] flex-col rounded-[2px] border border-border bg-card/98 shadow-lg backdrop-blur-xs',
      )}
    >
      {/* 头部 */}
      <div className="flex items-center justify-between border-b border-border px-3.5 py-2.5">
        <div className="min-w-0">
          <div className="flex items-center gap-1.5">
            <Package className="h-3.5 w-3.5 text-muted-foreground" />
            <span className="text-xs font-semibold text-foreground">
              {regionDef?.name ?? '当前地区'} · 共享总仓
            </span>
          </div>
          <div className="mt-0.5 font-mono text-3xs text-muted-foreground">
            在库 {nonZeroCount} 种 · 单项上限{' '}
            {warehouseCap.toLocaleString('zh-CN')}
          </div>
        </div>
        <Button
          size="icon"
          variant="ghost"
          aria-label="关闭仓库面板"
          onClick={() => setDrawer(null)}
        >
          <X className="h-3.5 w-3.5" />
        </Button>
      </div>

      {/* 搜索与分类筛选 */}
      <div className="space-y-2 border-b border-border px-3.5 py-2.5">
        <div className="flex items-center gap-2">
          <div className="relative flex-1">
            <Search className="pointer-events-none absolute left-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="搜索物品名或 ID，手动投入启动料..."
              className="h-7 w-full rounded-[2px] border border-border bg-background pl-7 pr-2 text-xs text-foreground placeholder:text-muted-foreground/70 focus:border-foreground/50 focus:outline-none"
            />
          </div>
          <button
            type="button"
            onClick={() => setNonZeroOnly((v) => !v)}
            className={cn(
              'h-7 shrink-0 rounded-[2px] border px-2 text-2xs font-medium transition-colors cursor-pointer',
              nonZeroOnly
                ? 'border-foreground/40 bg-primary text-primary-foreground'
                : 'border-border bg-background text-muted-foreground hover:text-foreground',
            )}
          >
            仅有库存
          </button>
        </div>

        <div className="flex flex-wrap gap-1">
          <button
            type="button"
            onClick={() => setCategory('all')}
            className={cn(
              'rounded-[2px] px-2 py-0.5 text-2xs font-medium transition-colors cursor-pointer',
              category === 'all'
                ? 'bg-accent text-foreground'
                : 'text-muted-foreground hover:bg-muted/70 hover:text-foreground',
            )}
          >
            全部
          </button>
          {ITEM_CATEGORY_ORDER.map((cat) => (
            <button
              key={cat}
              type="button"
              onClick={() => setCategory(cat)}
              className={cn(
                'rounded-[2px] px-2 py-0.5 text-2xs font-medium transition-colors cursor-pointer',
                category === cat
                  ? 'bg-accent text-foreground'
                  : 'text-muted-foreground hover:bg-muted/70 hover:text-foreground',
              )}
            >
              {ITEM_CATEGORY_LABELS[cat]}
            </button>
          ))}
        </div>
      </div>

      {/* 物品库存与快捷补料列表 */}
      <ScrollArea className="min-h-0 flex-1">
        {filteredItems.length === 0 ? (
          <div className="px-4 py-10 text-center text-xs text-muted-foreground">
            没有匹配的固态物品
          </div>
        ) : (
          <div className="divide-y divide-border/60">
            {filteredItems.map((item) => {
              const count = warehouse[item.id] ?? 0;
              const ratio =
                warehouseCap > 0 ? Math.min(100, (count / warehouseCap) * 100) : 0;
              const isEditing = editingItem === item.id;

              return (
                <div
                  key={item.id}
                  className="px-3.5 py-2 transition-colors hover:bg-muted/40"
                >
                  <div className="flex items-center justify-between gap-2">
                    <button
                      type="button"
                      onClick={() => openEntity({ kind: 'item', id: item.id })}
                      className="flex min-w-0 items-center gap-2 text-left cursor-pointer group"
                      title="查看物品详情与合成树"
                    >
                      <img
                        src={itemIconUrl(item.id)}
                        alt={item.name}
                        className="h-6 w-6 shrink-0 rounded-[2px] border border-border/60 bg-background object-contain p-0.5"
                      />
                      <span className="truncate text-xs font-medium text-foreground group-hover:underline">
                        {item.name}
                      </span>
                    </button>

                    <div className="flex shrink-0 items-center gap-1">
                      {isEditing ? (
                        <input
                          type="number"
                          min={0}
                          max={warehouseCap}
                          autoFocus
                          value={draftValue}
                          onChange={(e) => setDraftValue(e.target.value)}
                          onBlur={() => commitDraft(item.id)}
                          onKeyDown={(e) => {
                            if (e.key === 'Enter') commitDraft(item.id);
                            if (e.key === 'Escape') setEditingItem(null);
                          }}
                          className="h-6 w-20 rounded-[2px] border border-foreground/50 bg-background px-1.5 text-right font-mono text-xs text-foreground focus:outline-none"
                        />
                      ) : (
                        <button
                          type="button"
                          onClick={() => {
                            setEditingItem(item.id);
                            setDraftValue(String(count));
                          }}
                          title="点击直接输入精确库存"
                          className={cn(
                            'min-w-[54px] rounded-[2px] px-1.5 py-0.5 text-right font-mono text-xs transition-colors hover:bg-muted cursor-pointer',
                            count > 0
                              ? 'font-semibold text-foreground'
                              : 'text-muted-foreground',
                          )}
                        >
                          {count.toLocaleString('zh-CN')}
                        </button>
                      )}

                      <button
                        type="button"
                        onClick={() =>
                          void adjustWarehouse(item.id, { delta: 50 })
                        }
                        title="放入 +50"
                        className="flex h-5 items-center rounded-[2px] border border-border bg-background px-1 font-mono text-3xs text-muted-foreground hover:border-foreground/50 hover:text-foreground cursor-pointer"
                      >
                        <Plus className="h-2.5 w-2.5" />
                        50
                      </button>
                      <button
                        type="button"
                        onClick={() =>
                          void adjustWarehouse(item.id, { delta: 500 })
                        }
                        title="放入 +500"
                        className="flex h-5 items-center rounded-[2px] border border-border bg-background px-1 font-mono text-3xs text-muted-foreground hover:border-foreground/50 hover:text-foreground cursor-pointer"
                      >
                        +500
                      </button>
                      {count > 0 && (
                        <button
                          type="button"
                          onClick={() =>
                            void adjustWarehouse(item.id, { set: 0 })
                          }
                          title="清空该项库存"
                          className="flex h-5 w-5 items-center justify-center rounded-[2px] border border-border bg-background text-muted-foreground hover:border-destructive/60 hover:text-destructive cursor-pointer"
                        >
                          <RotateCcw className="h-2.5 w-2.5" />
                        </button>
                      )}
                    </div>
                  </div>

                  {count > 0 && (
                    <div className="mt-1.5 h-[2px] w-full overflow-hidden bg-muted">
                      <div
                        className="h-full bg-foreground/60 transition-all"
                        style={{ width: `${ratio}%` }}
                      />
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </ScrollArea>
    </aside>
  );
}
