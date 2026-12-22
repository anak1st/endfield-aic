/**
 * 地区共享仓库大弹窗（已合并背包概念）：
 *
 * - 居中宽屏弹窗展示当前地区的独立共享仓库，多列网格排布，无进度条；
 * - 支持按官方分类、关键词筛选及「仅有库存」切换；
 * - 支持点击库存数字直接输入精确值，或一键 +50 / +500 / 清零；
 * - 点击物品图标或名称可呼出顶层实体弹窗查看配方与合成树。
 */

import { Dialog } from 'radix-ui';
import { AlertTriangle, Plus, RotateCcw, Search, X } from 'lucide-react';
import { useMemo, useRef, useState } from 'react';
import {
  ITEM_CATEGORY_LABELS,
  ITEM_CATEGORY_ORDER,
  itemIconUrl,
} from '@/domain/view/catalogDisplay';
import { ITEMS, REGION_MAP } from '@/domain/catalog/data';
import type { ItemCategory } from '@/domain/model/catalog';
import { openEntity, useEntityNavStore } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

export function WarehouseDialog() {
  const open = useGameStore((s) => s.warehouseOpen);
  const viewRegion = useGameStore((s) => s.viewRegion);
  const warehouse = useGameStore((s) => s.warehouse);
  const warehouseCap = useGameStore((s) => s.warehouseCap);
  const warehouseError = useGameStore((s) => s.warehouseError);
  const warehouseBusy = useGameStore((s) => s.warehouseBusy);
  const adjustWarehouse = useGameStore((s) => s.adjustWarehouse);
  const setWarehouseOpen = useGameStore((s) => s.setWarehouseOpen);
  const entityOpen = useEntityNavStore((s) => s.stack.length > 0);

  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<'all' | ItemCategory>('all');
  const [nonZeroOnly, setNonZeroOnly] = useState(false);
  const [editingItem, setEditingItem] = useState<string | null>(null);
  const [draftValue, setDraftValue] = useState('');
  const skipCommitRef = useRef(false);

  const cancelEditing = () => {
    skipCommitRef.current = true;
    setEditingItem(null);
    setDraftValue('');
  };

  const closeWarehouse = () => {
    cancelEditing();
    setWarehouseOpen(false);
  };

  const regionDef = viewRegion ? REGION_MAP.get(viewRegion) : null;

  // 共享总仓存放固态物品；支持全部固态物品手动投入作为启动料
  const filteredItems = useMemo(() => {
    const q = query.trim().toLowerCase();
    return ITEMS.filter((item) => {
      if (item.matter !== 'solid') return false;
      if (category !== 'all' && item.category !== category) return false;
      const count = warehouse[item.id] ?? 0;
      if (nonZeroOnly && count <= 0) return false;
      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.id.toLowerCase().includes(q)
      );
    });
  }, [category, nonZeroOnly, query, warehouse]);

  const commitDraft = (itemId: string) => {
    if (skipCommitRef.current) {
      skipCommitRef.current = false;
      return;
    }
    if (warehouseBusy) return;
    const parsed = Number.parseInt(draftValue.trim(), 10);
    setEditingItem(null);
    setDraftValue('');
    if (!Number.isFinite(parsed) || parsed < 0) return;
    void adjustWarehouse(itemId, { set: parsed });
  };

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) {
          closeWarehouse();
        }
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.GAME_DIALOG} aic-backdrop-in bg-foreground/25 backdrop-blur-[1px]`}
        />
        <Dialog.Content
          aria-describedby={undefined}
          onEscapeKeyDown={(event) => {
            if (entityOpen) {
              event.preventDefault();
              return;
            }
            if (editingItem !== null) {
              event.preventDefault();
              cancelEditing();
            }
          }}
          className={`fixed left-1/2 top-1/2 ${Z_LAYER.GAME_DIALOG} aic-dialog-in flex h-[var(--overlay-height)] max-h-[calc(100vh-2rem)] w-[var(--overlay-width)] max-w-[calc(100vw-2rem)] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-[2px] border border-border bg-card shadow-xl focus-visible:outline-none`}
        >
          {/* 顶栏 */}
          <header className="flex h-12 shrink-0 items-center justify-between gap-4 border-b border-border bg-card px-5">
            <div className="flex min-w-0 items-center gap-2.5">
              <span
                aria-hidden
                className="h-3.5 w-1 shrink-0 bg-signal ring-1 ring-foreground/20"
              />
              <Dialog.Title className="truncate text-sm font-semibold text-foreground">
                {regionDef?.name ?? '当前地区'} · 仓库
              </Dialog.Title>
              <span className="font-mono shrink-0 text-3xs tracking-[0.14em] text-muted-foreground/75">
                WAREHOUSE
              </span>
            </div>

            <div className="flex shrink-0 items-center gap-3">
              {warehouseBusy && (
                <span className="font-mono text-2xs text-muted-foreground" role="status">
                  正在提交库存…
                </span>
              )}
              <span className="font-mono text-2xs text-muted-foreground">
                单项上限 {warehouseCap.toLocaleString('zh-CN')}
              </span>
              <Button
                size="icon"
                variant="ghost"
                aria-label="关闭仓库"
                onClick={closeWarehouse}
              >
                <X className="h-4 w-4" />
              </Button>
            </div>
          </header>

          {warehouseError && (
            <div
              role="alert"
              className="flex shrink-0 items-center gap-2 border-b border-destructive/30 bg-destructive/10 px-5 py-2 text-xs text-destructive"
            >
              <AlertTriangle className="h-3.5 w-3.5 shrink-0" />
              <span className="min-w-0 break-words">库存调整失败：{warehouseError}</span>
            </div>
          )}

          {/* 筛选与搜索栏 */}
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-border bg-background/50 px-5 py-2.5">
            <div className="flex flex-wrap items-center gap-1">
              <button
                type="button"
                aria-pressed={category === 'all'}
                onClick={() => setCategory('all')}
                className={cn(
                  'h-7 rounded-[2px] px-2.5 text-xs font-medium transition-colors cursor-pointer',
                  category === 'all'
                    ? 'bg-primary text-primary-foreground'
                    : 'text-muted-foreground hover:bg-muted hover:text-foreground',
                )}
              >
                全部
              </button>
              {ITEM_CATEGORY_ORDER.map((cat) => (
                <button
                  key={cat}
                  type="button"
                  aria-pressed={category === cat}
                  onClick={() => setCategory(cat)}
                  className={cn(
                    'h-7 rounded-[2px] px-2.5 text-xs font-medium transition-colors cursor-pointer',
                    category === cat
                      ? 'bg-primary text-primary-foreground'
                      : 'text-muted-foreground hover:bg-muted hover:text-foreground',
                  )}
                >
                  {ITEM_CATEGORY_LABELS[cat]}
                </button>
              ))}
            </div>

            <div className="flex items-center gap-2">
              <div className="relative w-56">
                <Search className="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
                <input
                  type="text"
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  placeholder="搜索物品…"
                  className="h-7 w-full rounded-[2px] border border-border bg-card pl-8 pr-2.5 text-xs text-foreground placeholder:text-muted-foreground/70 focus:border-foreground/50 focus:outline-none"
                />
              </div>
              <button
                type="button"
                aria-pressed={nonZeroOnly}
                onClick={() => setNonZeroOnly((v) => !v)}
                className={cn(
                  'h-7 shrink-0 rounded-[2px] border px-2.5 text-xs font-medium transition-colors cursor-pointer',
                  nonZeroOnly
                    ? 'border-foreground/40 bg-primary text-primary-foreground'
                    : 'border-border bg-card text-muted-foreground hover:text-foreground',
                )}
              >
                仅有库存
              </button>
            </div>
          </div>

          {/* 多列网格物品区（无进度条） */}
          <ScrollArea className="min-h-0 flex-1 bg-background/40">
            {filteredItems.length === 0 ? (
              <div className="flex h-64 items-center justify-center text-xs text-muted-foreground">
                没有匹配的物品
              </div>
            ) : (
              <div className="grid grid-cols-1 gap-3 p-5 sm:grid-cols-2 lg:grid-cols-3">
                {filteredItems.map((item) => {
                  const count = warehouse[item.id] ?? 0;
                  const isEditing = editingItem === item.id;

                  return (
                    <div
                      key={item.id}
                      className={cn(
                        'flex min-h-[82px] items-center justify-between gap-3 border bg-card px-4 py-3.5 transition-colors hover:border-foreground/40',
                        count > 0 ? 'border-border' : 'border-border/70',
                      )}
                    >
                      <button
                        type="button"
                        onClick={() =>
                          openEntity({ kind: 'item', id: item.id })
                        }
                        className="group flex min-w-0 flex-1 items-center gap-3 text-left cursor-pointer"
                        title="查看物品详情与合成树"
                      >
                        <img
                          src={itemIconUrl(item.id)}
                          alt={item.name}
                          className="h-11 w-11 shrink-0 rounded-[2px] border border-border/70 bg-background object-contain p-1.5"
                        />
                        <div className="min-w-0">
                          <div className="truncate text-sm font-semibold text-foreground group-hover:underline">
                            {item.name}
                          </div>
                          <div className="mt-1 text-2xs text-muted-foreground">
                            {ITEM_CATEGORY_LABELS[item.category]}
                          </div>
                        </div>
                      </button>

                      <div className="flex shrink-0 flex-col items-end gap-2">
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
                              if (e.key === 'Enter') {
                                skipCommitRef.current = false;
                                commitDraft(item.id);
                              }
                              if (e.key === 'Escape') {
                                e.stopPropagation();
                                cancelEditing();
                              }
                            }}
                            className="h-7 w-24 rounded-[2px] border border-foreground/50 bg-background px-2 text-left font-mono text-sm text-foreground focus:outline-none"
                          />
                        ) : (
                          <button
                            type="button"
                            onClick={() => {
                              skipCommitRef.current = false;
                              setEditingItem(item.id);
                              setDraftValue(String(count));
                            }}
                            disabled={warehouseBusy}
                            title="点击输入精确数量"
                            className={cn(
                              'flex h-7 w-24 items-center justify-start rounded-[2px] border border-transparent px-2 text-left font-mono text-sm transition-colors hover:border-border hover:bg-muted/70 cursor-pointer',
                              'disabled:cursor-not-allowed disabled:opacity-50',
                              count > 0
                                ? 'font-semibold text-foreground'
                                : 'text-muted-foreground',
                            )}
                          >
                            {count.toLocaleString('zh-CN')}
                          </button>
                        )}

                        <div className="flex items-center gap-1.5">
                          <button
                            type="button"
                            onClick={() =>
                              void adjustWarehouse(item.id, { delta: 50 })
                            }
                            disabled={warehouseBusy}
                            title="放入 +50"
                            className="flex h-6 items-center rounded-[2px] border border-border bg-background px-1.5 font-mono text-3xs text-muted-foreground hover:border-foreground/50 hover:text-foreground cursor-pointer disabled:cursor-not-allowed disabled:opacity-50"
                          >
                            <Plus className="h-2.5 w-2.5" />
                            50
                          </button>
                          <button
                            type="button"
                            onClick={() =>
                              void adjustWarehouse(item.id, { delta: 500 })
                            }
                            disabled={warehouseBusy}
                            title="放入 +500"
                            className="flex h-6 items-center rounded-[2px] border border-border bg-background px-1.5 font-mono text-3xs text-muted-foreground hover:border-foreground/50 hover:text-foreground cursor-pointer disabled:cursor-not-allowed disabled:opacity-50"
                          >
                            +500
                          </button>
                          {count > 0 && (
                            <button
                              type="button"
                              onClick={() =>
                                void adjustWarehouse(item.id, { set: 0 })
                              }
                              disabled={warehouseBusy}
                              title="清空该项库存"
                              className="flex h-6 w-6 items-center justify-center rounded-[2px] border border-border bg-background text-muted-foreground hover:border-destructive/60 hover:text-destructive cursor-pointer disabled:cursor-not-allowed disabled:opacity-50"
                            >
                              <RotateCcw className="h-3 w-3" />
                            </button>
                          )}
                        </div>
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </ScrollArea>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
