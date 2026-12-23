/**
 * 设备内部缓存段（输入 / 共享 / 输出）与槽位手动存取浮层：
 *
 * - 维持原 `h-12 w-12` 方格排布与页面骨架不变；
 * - 点击已有物品槽弹出存取浮层：固态支持快捷取回仓库（输入/共享槽同时支持快捷补料），液/气态支持清空，并保留打开物品图鉴入口；
 * - 点击可塞料的空槽弹出塞料浮层：固定搜索框筛选共享总仓内该设备可接收的固态物品，并用快捷按钮塞入。
 */

import { Popover } from 'radix-ui';
import {
  ArrowDownToLine,
  ArrowUpFromLine,
  BookOpen,
  PackageOpen,
  Plus,
  Search,
  Trash2,
} from 'lucide-react';
import { useMemo, useState } from 'react';
import { ITEM_MAP, ITEMS, RECIPE_INDEX } from '@/domain/catalog/data';
import type { ResolvedBuilding } from '@/domain/layout/geometry';
import type {
  DeviceBufferPool,
  DeviceItemTransferOp,
  SlotItemFrame,
} from '@/domain/model/game';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import {
  type DepositCandidate,
  type DeviceDepositSpec,
  buildDepositCandidates,
  computeDepositRoom,
  countInteractableEmptySlots,
  getDeviceDepositSpec,
  listFixedAcceptedItems,
} from '@/domain/view/deviceBuffer';
import { openEntity } from '@/store/entityNavStore';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';
import { EmptySlot } from './ItemSlot';

/** 已有物品槽的操作浮层：支持快捷取回仓库、输入槽快捷补料、液/气清空与查看图鉴。 */
function OccupiedSlotPopoverContent({
  slot,
  pool,
  depositSpec,
  currentInputs,
  warehouse,
  warehouseCap,
  busy,
  onTransfer,
  onClose,
}: {
  slot: SlotItemFrame;
  pool: DeviceBufferPool;
  depositSpec: DeviceDepositSpec;
  currentInputs: readonly SlotItemFrame[];
  warehouse: Readonly<Record<string, number>>;
  warehouseCap: number;
  busy: boolean;
  onTransfer: (op: DeviceItemTransferOp) => Promise<boolean>;
  onClose: () => void;
}) {
  const itemDef = ITEM_MAP.get(slot.item);
  const name = itemDef?.name ?? slot.item;
  const isSolid = itemDef?.matter === 'solid';
  const warehouseCount = warehouse[slot.item] ?? 0;
  const warehouseRoom = Math.max(0, warehouseCap - warehouseCount);
  const maxWithdraw = Math.min(slot.count, warehouseRoom);

  const depositRoom =
    pool === 'input' && isSolid
      ? computeDepositRoom(depositSpec, currentInputs, slot.item, ITEM_MAP)
      : 0;
  const maxDeposit =
    depositRoom === null
      ? warehouseCount
      : Math.min(warehouseCount, Math.max(0, depositRoom));
  const showDepositControls =
    pool === 'input' && isSolid && depositSpec.supported && maxDeposit > 0;

  const runTransfer = async (op: DeviceItemTransferOp, closeOnOk = false) => {
    const ok = await onTransfer(op);
    if (ok && closeOnOk) {
      onClose();
    }
  };

  return (
    <div className="space-y-3">
      {/* 顶部物品信息 + 查看图鉴 */}
      <div className="flex items-center justify-between gap-2 border-b border-border pb-2">
        <div className="flex min-w-0 items-center gap-2">
          <img
            src={itemIconUrl(slot.item)}
            alt=""
            draggable={false}
            className="h-7 w-7 shrink-0 object-contain"
          />
          <div className="min-w-0">
            <div className="truncate text-xs font-semibold text-foreground">
              {name}
            </div>
          </div>
        </div>
        <Button
          type="button"
          variant="ghost"
          size="sm"
          aria-label={`查看「${name}」图鉴`}
          onClick={() => {
            onClose();
            openEntity({ kind: 'item', id: slot.item });
          }}
          className="h-7 shrink-0 gap-1 px-2 text-2xs text-muted-foreground hover:text-foreground"
        >
          <BookOpen className="h-3.5 w-3.5" />
          图鉴
        </Button>
      </div>

      {isSolid ? (
        <>
          {/* 取回至总仓 */}
          <div className="space-y-2">
            <div className="flex items-center justify-between gap-2 text-2xs">
              <span className="inline-flex items-center gap-1 font-medium text-foreground">
                <ArrowUpFromLine className="h-3 w-3 text-muted-foreground" />
                取回总仓
              </span>
              <span className="font-mono tabular-nums text-muted-foreground">
                总仓 {warehouseCount.toLocaleString('zh-CN')} /{' '}
                {warehouseCap.toLocaleString('zh-CN')}
              </span>
            </div>

            {warehouseRoom > 0 ? (
              <div className="grid grid-cols-3 gap-1.5">
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={busy || maxWithdraw < 1}
                  onClick={() => {
                    void runTransfer(
                      { action: 'withdraw', item: slot.item, count: 1 },
                      slot.count <= 1,
                    );
                  }}
                  className="font-mono h-7 px-1 text-2xs"
                >
                  -1
                </Button>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={busy || maxWithdraw < 1}
                  onClick={() => {
                    const take = Math.min(10, maxWithdraw);
                    void runTransfer(
                      { action: 'withdraw', item: slot.item, count: take },
                      take >= slot.count,
                    );
                  }}
                  className="font-mono h-7 px-1 text-2xs"
                >
                  -{Math.min(10, maxWithdraw)}
                </Button>
                <Button
                  type="button"
                  variant="default"
                  size="sm"
                  disabled={busy || maxWithdraw < 1}
                  onClick={() => {
                    void runTransfer(
                      {
                        action: 'withdraw',
                        item: slot.item,
                        count: maxWithdraw,
                      },
                      maxWithdraw >= slot.count,
                    );
                  }}
                  className="h-7 px-1 text-2xs"
                >
                  {maxWithdraw < slot.count ? `取满 (${maxWithdraw})` : '全部取回'}
                </Button>
              </div>
            ) : (
              <div className="space-y-2 rounded-[2px] border border-border/80 bg-background/60 p-2">
                <p className="text-2xs text-muted-foreground">
                  总仓中该物品已达上限，无法继续取回。
                </p>
                <Button
                  type="button"
                  variant="destructive"
                  size="sm"
                  disabled={busy}
                  onClick={() => {
                    void runTransfer({ action: 'clear', item: slot.item }, true);
                  }}
                  className="h-7 w-full gap-1.5 text-2xs"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                  清空槽位（溢出丢弃）
                </Button>
              </div>
            )}
          </div>

          {/* 输入/共享槽快捷继续补料 */}
          {showDepositControls && (
            <div className="space-y-2 border-t border-border pt-2.5">
              <div className="flex items-center justify-between gap-2 text-2xs">
                <span className="inline-flex items-center gap-1 font-medium text-foreground">
                  <ArrowDownToLine className="h-3 w-3 text-muted-foreground" />
                  继续塞入
                </span>
                <span className="font-mono tabular-nums text-muted-foreground">
                  可塞 {maxDeposit.toLocaleString('zh-CN')}
                </span>
              </div>
              <div className="grid grid-cols-3 gap-1.5">
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={busy}
                  onClick={() => {
                    void runTransfer({
                      action: 'deposit',
                      item: slot.item,
                      count: 1,
                    });
                  }}
                  className="font-mono h-7 px-1 text-2xs"
                >
                  +1
                </Button>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={busy}
                  onClick={() => {
                    void runTransfer({
                      action: 'deposit',
                      item: slot.item,
                      count: Math.min(10, maxDeposit),
                    });
                  }}
                  className="font-mono h-7 px-1 text-2xs"
                >
                  +{Math.min(10, maxDeposit)}
                </Button>
                <Button
                  type="button"
                  variant="default"
                  size="sm"
                  disabled={busy}
                  onClick={() => {
                    void runTransfer({
                      action: 'deposit',
                      item: slot.item,
                      count: maxDeposit,
                    });
                  }}
                  className="h-7 px-1 text-2xs"
                >
                  填满
                </Button>
              </div>
            </div>
          )}
        </>
      ) : (
        <div className="space-y-2">
          <p className="text-2xs text-muted-foreground">
            液态与气态物品无法存回总仓，可直接清空当前槽位。
          </p>
          <Button
            type="button"
            variant="destructive"
            size="sm"
            disabled={busy}
            onClick={() => {
              void runTransfer({ action: 'clear', item: slot.item }, true);
            }}
            className="h-7 w-full gap-1.5 text-2xs"
          >
            <Trash2 className="h-3.5 w-3.5" />
            清空槽位
          </Button>
        </div>
      )}
    </div>
  );
}

/** 空槽塞料浮层：常驻搜索框，从共享总仓挑选可接收的固态物品并快捷塞入。 */
function DepositPopoverContent({
  candidates,
  fixedAccepted,
  busy,
  onDeposit,
  onOpenWarehouse,
  onClose,
}: {
  candidates: readonly DepositCandidate[];
  fixedAccepted: readonly { id: string; name: string }[];
  busy: boolean;
  onDeposit: (itemId: string, count: number) => Promise<boolean>;
  onOpenWarehouse: () => void;
  onClose: () => void;
}) {
  const [query, setQuery] = useState('');
  const [pickedId, setPickedId] = useState<string | null>(
    candidates.length === 1 ? candidates[0].item.id : null,
  );

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return candidates;
    return candidates.filter(
      (entry) =>
        entry.item.name.toLowerCase().includes(q) ||
        entry.item.id.toLowerCase().includes(q),
    );
  }, [candidates, query]);

  const selected = useMemo(() => {
    if (pickedId) {
      const hit = filtered.find((entry) => entry.item.id === pickedId);
      if (hit) return hit;
    }
    return filtered.length === 1 ? filtered[0] : null;
  }, [filtered, pickedId]);

  const commitDeposit = async (itemId: string, count: number) => {
    const ok = await onDeposit(itemId, count);
    if (ok) {
      onClose();
    }
  };

  return (
    <div className="space-y-2.5">
      <div className="flex items-center justify-between gap-2 border-b border-border pb-2">
        <span className="text-xs font-semibold text-foreground">
          从共享总仓塞入
        </span>
        <span className="font-mono text-3xs text-muted-foreground">
          可用 {candidates.length} 种
        </span>
      </div>

      <div className="relative">
        <Search className="pointer-events-none absolute left-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
        <input
          type="text"
          value={query}
          disabled={candidates.length === 0}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="搜索总仓物品…"
          aria-label="搜索可塞入物品"
          className="h-7 w-full rounded-[2px] border border-border bg-background pl-7 pr-2 text-xs text-foreground placeholder:text-muted-foreground/70 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:opacity-50"
        />
      </div>

      {candidates.length === 0 ? (
        <div className="space-y-2.5 py-1">
          <p className="text-2xs leading-relaxed text-muted-foreground">
            总仓中暂无该设备当前可接收的固态物品。
          </p>
          {fixedAccepted.length > 0 && fixedAccepted.length <= 8 && (
            <p className="text-3xs leading-relaxed text-muted-foreground/85">
              可接收：{fixedAccepted.map((item) => item.name).join('、')}
            </p>
          )}
          <Button
            type="button"
            variant="default"
            size="sm"
            onClick={() => {
              onClose();
              onOpenWarehouse();
            }}
            className="h-7 w-full gap-1.5 text-2xs"
          >
            <PackageOpen className="h-3.5 w-3.5" />
            打开仓库添加物品
          </Button>
        </div>
      ) : (
        <>
          <ScrollArea viewportClassName="max-h-44 [&>div]:!block">
            <div className="space-y-1 pr-2">
              {filtered.length === 0 ? (
                <p className="py-3 text-center text-2xs text-muted-foreground">
                  未匹配到物品
                </p>
              ) : (
                filtered.map((entry) => {
                  const active = selected?.item.id === entry.item.id;
                  return (
                    <button
                      key={entry.item.id}
                      type="button"
                      onClick={() => setPickedId(entry.item.id)}
                      className={cn(
                        'flex w-full items-center justify-between gap-2 rounded-[2px] border px-2 py-1.5 text-left transition-colors cursor-pointer',
                        active
                          ? 'border-foreground bg-accent text-foreground'
                          : 'border-border/70 bg-background/60 text-foreground hover:border-foreground/50 hover:bg-accent/60',
                      )}
                    >
                      <span className="flex min-w-0 items-center gap-2">
                        <img
                          src={itemIconUrl(entry.item.id)}
                          alt=""
                          draggable={false}
                          className="h-5 w-5 shrink-0 object-contain"
                        />
                        <span className="truncate text-xs">
                          {entry.item.name}
                        </span>
                      </span>
                      <span className="font-mono shrink-0 text-3xs tabular-nums text-muted-foreground">
                        存 {entry.warehouseCount.toLocaleString('zh-CN')}
                      </span>
                    </button>
                  );
                })
              )}
            </div>
          </ScrollArea>

          {selected && (
            <div className="space-y-2 border-t border-border pt-2.5">
              <div className="flex items-center justify-between gap-2 text-2xs">
                <span className="truncate font-medium text-foreground">
                  {selected.item.name}
                </span>
                <span className="font-mono shrink-0 tabular-nums text-muted-foreground">
                  可塞 {selected.maxDeposit.toLocaleString('zh-CN')}
                </span>
              </div>
              <div className="grid grid-cols-3 gap-1.5">
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={busy}
                  onClick={() => {
                    void commitDeposit(selected.item.id, 1);
                  }}
                  className="font-mono h-7 px-1 text-2xs"
                >
                  +1
                </Button>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={busy}
                  onClick={() => {
                    void commitDeposit(
                      selected.item.id,
                      Math.min(10, selected.maxDeposit),
                    );
                  }}
                  className="font-mono h-7 px-1 text-2xs"
                >
                  +{Math.min(10, selected.maxDeposit)}
                </Button>
                <Button
                  type="button"
                  variant="default"
                  size="sm"
                  disabled={busy}
                  onClick={() => {
                    void commitDeposit(selected.item.id, selected.maxDeposit);
                  }}
                  className="h-7 px-1 text-2xs"
                >
                  填满
                </Button>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}

interface DeviceBufferSectionProps {
  title: string;
  pool: DeviceBufferPool;
  building: ResolvedBuilding;
  items: SlotItemFrame[];
  slotCount: number;
  warehouse: Readonly<Record<string, number>>;
  warehouseCap: number;
  busy: boolean;
  onTransfer: (
    pool: DeviceBufferPool,
    op: DeviceItemTransferOp,
  ) => Promise<boolean>;
  onOpenWarehouse: () => void;
}

/** 支持手动塞料、取料与清空的设备缓存段。 */
export function DeviceBufferSection({
  title,
  pool,
  building,
  items,
  slotCount,
  warehouse,
  warehouseCap,
  busy,
  onTransfer,
  onOpenWarehouse,
}: DeviceBufferSectionProps) {
  const [openKey, setOpenKey] = useState<string | null>(null);

  const depositSpec = useMemo(
    () =>
      pool === 'input'
        ? getDeviceDepositSpec(building, RECIPE_INDEX, ITEMS, ITEM_MAP)
        : {
            supported: false,
            mode: 'per_item' as const,
            slotCap: null,
            solidSlotLimit: null,
            sharedAllMatter: false,
            acceptedItems: new Set<string>(),
          },
    [building, pool],
  );

  const emptyCount = Math.max(0, slotCount - items.length);
  const depositSlotCount = useMemo(
    () =>
      pool === 'input'
        ? countInteractableEmptySlots(depositSpec, items, emptyCount, ITEM_MAP)
        : 0,
    [depositSpec, emptyCount, items, pool],
  );
  const depositCandidates = useMemo(
    () =>
      pool === 'input' && depositSpec.supported
        ? buildDepositCandidates(depositSpec, items, warehouse, ITEMS, ITEM_MAP)
        : [],
    [depositSpec, items, pool, warehouse],
  );
  const fixedAccepted = useMemo(
    () => listFixedAcceptedItems(depositSpec, ITEMS),
    [depositSpec],
  );

  const closePopover = () => setOpenKey(null);

  return (
    <Section title={title}>
      <div className="flex flex-wrap gap-1.5">
        {items.map((slot) => {
          const key = `item:${slot.item}`;
          const name = ITEM_MAP.get(slot.item)?.name ?? slot.item;
          const isOpen = openKey === key;
          return (
            <Popover.Root
              key={slot.item}
              open={isOpen}
              onOpenChange={(next) => setOpenKey(next ? key : null)}
            >
              <Popover.Trigger asChild>
                <button
                  type="button"
                  title={`${name} · ${slot.count} 件 · 点击存取或查看图鉴`}
                  aria-label={`${name} ×${slot.count}，点击操作缓存`}
                  className={cn(
                    'relative flex h-12 w-12 shrink-0 items-center justify-center rounded-[2px] border bg-background/70 transition-colors cursor-pointer',
                    isOpen
                      ? 'border-foreground bg-accent'
                      : 'border-border hover:border-foreground/60 hover:bg-accent',
                  )}
                >
                  <img
                    src={itemIconUrl(slot.item)}
                    alt=""
                    draggable={false}
                    className="h-9 w-9 object-contain"
                  />
                  <span className="font-mono absolute bottom-0.5 right-0.5 rounded-[1px] bg-card/90 px-0.5 text-3xs font-semibold leading-[1.1] text-foreground">
                    ×{slot.count}
                  </span>
                </button>
              </Popover.Trigger>
              <Popover.Portal>
                <Popover.Content
                  side="left"
                  align="start"
                  sideOffset={8}
                  collisionPadding={12}
                  className={`${Z_LAYER.DIALOG_POPOVER} aic-popover-in w-64 rounded-[2px] border border-border bg-card p-3 shadow-xl focus-visible:outline-none`}
                >
                  <OccupiedSlotPopoverContent
                    slot={slot}
                    pool={pool}
                    depositSpec={depositSpec}
                    currentInputs={items}
                    warehouse={warehouse}
                    warehouseCap={warehouseCap}
                    busy={busy}
                    onTransfer={(op) => onTransfer(pool, op)}
                    onClose={closePopover}
                  />
                </Popover.Content>
              </Popover.Portal>
            </Popover.Root>
          );
        })}

        {Array.from({ length: emptyCount }, (_, index) => {
          const canDepositHere = index < depositSlotCount;
          if (!canDepositHere) {
            return <EmptySlot key={`empty-${index}`} />;
          }
          const key = `empty:${index}`;
          const isOpen = openKey === key;
          return (
            <Popover.Root
              key={key}
              open={isOpen}
              onOpenChange={(next) => setOpenKey(next ? key : null)}
            >
              <Popover.Trigger asChild>
                <button
                  type="button"
                  title="点击从共享总仓塞入物品"
                  aria-label="空缓存槽，点击从共享总仓塞入物品"
                  className={cn(
                    'flex h-12 w-12 shrink-0 items-center justify-center rounded-[2px] border border-dashed transition-colors cursor-pointer',
                    isOpen
                      ? 'border-foreground bg-accent text-foreground'
                      : 'border-border/80 bg-background/40 text-muted-foreground/55 hover:border-foreground/60 hover:bg-accent hover:text-foreground',
                  )}
                >
                  <Plus className="h-3.5 w-3.5" />
                </button>
              </Popover.Trigger>
              <Popover.Portal>
                <Popover.Content
                  side="left"
                  align="start"
                  sideOffset={8}
                  collisionPadding={12}
                  className={`${Z_LAYER.DIALOG_POPOVER} aic-popover-in w-72 rounded-[2px] border border-border bg-card p-3 shadow-xl focus-visible:outline-none`}
                >
                  <DepositPopoverContent
                    candidates={depositCandidates}
                    fixedAccepted={fixedAccepted}
                    busy={busy}
                    onDeposit={(itemId, count) =>
                      onTransfer('input', {
                        action: 'deposit',
                        item: itemId,
                        count,
                      })
                    }
                    onOpenWarehouse={onOpenWarehouse}
                    onClose={closePopover}
                  />
                </Popover.Content>
              </Popover.Portal>
            </Popover.Root>
          );
        })}
      </div>
    </Section>
  );
}
