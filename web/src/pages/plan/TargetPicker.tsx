/**
 * 配方分析目标产物选择器：基于 Radix Popover 的搜索式物品选择面板。
 */

import { Check, Plus, Search, X } from 'lucide-react';
import { Popover } from 'radix-ui';
import { useMemo, useState } from 'react';
import {
  ITEM_CATEGORY_LABELS,
  ITEM_CATEGORY_ORDER,
  itemIconUrl,
} from '@/domain/view/catalogDisplay';
import { ITEMS, RECIPE_INDEX } from '@/domain/catalog/data';
import type { ItemCategory } from '@/domain/model/catalog';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { Z_LAYER } from '@/ui/layers';

interface TargetPickerProps {
  existingItemIds: ReadonlySet<string>;
  onAdd: (itemId: string) => void;
}

export function TargetPicker({ existingItemIds, onAdd }: TargetPickerProps) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<'all' | ItemCategory>('all');

  const craftableItems = useMemo(
    () =>
      ITEMS.filter(
        (it) => (RECIPE_INDEX.producing.get(it.id)?.length ?? 0) > 0,
      ),
    [],
  );

  const availableCategories = useMemo(() => {
    const present = new Set(craftableItems.map((it) => it.category));
    return ITEM_CATEGORY_ORDER.filter((c) => present.has(c));
  }, [craftableItems]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return craftableItems.filter((it) => {
      if (category !== 'all' && it.category !== category) return false;
      if (!q) return true;
      return (
        it.name.toLowerCase().includes(q) || it.id.toLowerCase().includes(q)
      );
    });
  }, [craftableItems, category, query]);

  const handleOpenChange = (next: boolean) => {
    setOpen(next);
    if (!next) {
      setQuery('');
      setCategory('all');
    }
  };

  return (
    <Popover.Root open={open} onOpenChange={handleOpenChange}>
      <Popover.Trigger asChild>
        <Button size="default" variant="outline" className="w-full">
          <Plus className="h-3.5 w-3.5" />
          <span>添加目标产物</span>
        </Button>
      </Popover.Trigger>

      <Popover.Portal>
        <Popover.Content
          side="right"
          align="start"
          sideOffset={8}
          onEscapeKeyDown={(event) => {
            event.stopPropagation();
          }}
          className={`${Z_LAYER.POPOVER} aic-popover-in flex w-80 flex-col rounded-[2px] border border-foreground/20 bg-card shadow-lg outline-none`}
        >
          {/* 搜索输入框 */}
          <div className="relative flex items-center border-b border-border px-2.5 py-2">
            <Search className="pointer-events-none h-3.5 w-3.5 shrink-0 text-muted-foreground" />
            <input
              type="text"
              autoFocus
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="搜索物品名称或 ID..."
              aria-label="搜索目标产物"
              className="ml-2 h-6 min-w-0 flex-1 bg-transparent text-xs text-foreground outline-none placeholder:text-muted-foreground"
            />
            {query && (
              <button
                type="button"
                aria-label="清空搜索"
                onClick={() => setQuery('')}
                className="text-muted-foreground hover:text-foreground cursor-pointer"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            )}
          </div>

          {/* 分类快捷切换 */}
          <div className="flex flex-wrap items-center gap-1 border-b border-border bg-secondary/25 px-2 py-1.5">
            <button
              type="button"
              aria-pressed={category === 'all'}
              onClick={() => setCategory('all')}
              className={`inline-flex h-5 items-center rounded-[2px] border px-1.5 text-3xs transition-colors cursor-pointer ${
                category === 'all'
                  ? 'border-foreground/45 bg-card font-medium text-foreground'
                  : 'border-transparent text-muted-foreground hover:bg-card hover:text-foreground'
              }`}
            >
              全部
            </button>
            {availableCategories.map((cat) => (
              <button
                key={cat}
                type="button"
                aria-pressed={category === cat}
                onClick={() => setCategory(cat)}
                className={`inline-flex h-5 items-center rounded-[2px] border px-1.5 text-3xs transition-colors cursor-pointer ${
                  category === cat
                    ? 'border-foreground/45 bg-card font-medium text-foreground'
                    : 'border-transparent text-muted-foreground hover:bg-card hover:text-foreground'
                }`}
              >
                {ITEM_CATEGORY_LABELS[cat]}
              </button>
            ))}
          </div>

          {/* 物品结果列表 */}
          <ScrollArea viewportClassName="max-h-72 [&>div]:!block">
            <div className="p-1">
              {filtered.length === 0 ? (
                <div className="py-8 text-center text-xs text-muted-foreground">
                  未找到匹配的物品
                </div>
              ) : (
                filtered.map((it) => {
                  const exists = existingItemIds.has(it.id);
                  return (
                    <button
                      key={it.id}
                      type="button"
                      disabled={exists}
                      onClick={() => {
                        onAdd(it.id);
                        handleOpenChange(false);
                      }}
                      className={`flex w-full items-center gap-2 rounded-[2px] px-2 py-1.5 text-left text-xs transition-colors ${
                        exists
                          ? 'opacity-45 cursor-default'
                          : 'hover:bg-accent cursor-pointer'
                      }`}
                    >
                      <img
                        src={itemIconUrl(it.id)}
                        alt=""
                        className="h-5 w-5 shrink-0 object-contain"
                      />
                      <span className="min-w-0 flex-1 truncate font-medium text-foreground">
                        {it.name}
                      </span>
                      <span className="shrink-0 text-3xs text-muted-foreground">
                        {ITEM_CATEGORY_LABELS[it.category]}
                      </span>
                      {exists && (
                        <Check className="h-3.5 w-3.5 shrink-0 text-foreground" />
                      )}
                    </button>
                  );
                })
              )}
            </div>
          </ScrollArea>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
