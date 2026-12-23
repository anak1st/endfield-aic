/**
 * 全局统一实体弹窗：物品 / 配方 / 设备 / 横向合成树共享同一外框尺寸与导航栈。
 *
 * 顶栏严格保持纯粹的窗口导航栏（返回 + 面包屑 + 关闭），所有业务操作统一由各视图自身承载。
 */

import { ChevronLeft, X } from 'lucide-react';
import { Dialog } from 'radix-ui';
import { useMemo } from 'react';
import { BUILDING_MAP, ITEM_MAP, RECIPE_INDEX } from '@/domain/catalog/data';
import { entityKey } from '@/domain/model/entity';
import { useEntityNavStore } from '@/store/entityNavStore';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { Z_LAYER } from '@/ui/layers';
import { BuildingView } from './BuildingView';
import { ChainView } from './ChainView';
import { ItemView } from './ItemView';
import { RecipeView } from './RecipeView';
import { type EntityView, resolveEntityView } from './resolveView';

export function EntityDialog() {
  const stack = useEntityNavStore((state) => state.stack);
  const pop = useEntityNavStore((state) => state.pop);
  const jumpTo = useEntityNavStore((state) => state.jumpTo);
  const close = useEntityNavStore((state) => state.close);

  const views = useMemo(
    () =>
      stack.map((ref, idx) =>
        resolveEntityView(
          ref,
          {
            itemMap: ITEM_MAP,
            buildingMap: BUILDING_MAP,
            recipeIndex: RECIPE_INDEX,
          },
          idx > 0 ? stack[idx - 1] : undefined,
        ),
      ),
    [stack],
  );

  const open = views.length > 0;
  const currentIndex = views.length - 1;
  const current = open ? views[currentIndex] : null;
  const isChain = current?.ref.kind === 'chain';

  // 层级过深时只保留首两层与末两层，中间折叠为省略号
  const crumbs: (
    | { kind: 'view'; view: EntityView; index: number }
    | { kind: 'ellipsis'; hidden: number }
  )[] =
    views.length > 5
      ? [
          { kind: 'view', view: views[0], index: 0 },
          { kind: 'view', view: views[1], index: 1 },
          { kind: 'ellipsis', hidden: views.length - 4 },
          {
            kind: 'view',
            view: views[views.length - 2],
            index: views.length - 2,
          },
          {
            kind: 'view',
            view: views[views.length - 1],
            index: views.length - 1,
          },
        ]
      : views.map((view, index) => ({ kind: 'view' as const, view, index }));

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) close();
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.ENTITY_DIALOG} aic-backdrop-in bg-foreground/25 backdrop-blur-[1px]`}
        />
        {current && (
          <Dialog.Content
            aria-describedby={undefined}
            onEscapeKeyDown={(event) => {
              event.preventDefault();
              pop();
            }}
            className={`fixed left-1/2 top-1/2 ${Z_LAYER.ENTITY_DIALOG} aic-dialog-in flex h-[var(--overlay-height)] max-h-[calc(100vh-2rem)] w-[var(--overlay-width)] max-w-[calc(100vw-2rem)] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-[2px] border border-border bg-card shadow-xl focus-visible:outline-none`}
          >
            <Dialog.Title className="sr-only">
              {current.label} · 详情
            </Dialog.Title>

            {/* 纯窗口导航顶栏：返回 + 面包屑 + 关闭，所有视图完全一致 */}
            <header className="flex h-11 shrink-0 items-center gap-2 border-b border-border bg-card px-3">
              <Button
                size="icon-sm"
                variant="ghost"
                className="shrink-0"
                title={views.length > 1 ? '返回上一层 (ESC)' : '关闭 (ESC)'}
                aria-label={views.length > 1 ? '返回上一层' : '关闭'}
                onClick={views.length > 1 ? pop : close}
              >
                <ChevronLeft className="h-3.5 w-3.5" />
              </Button>

              <div className="flex min-w-0 flex-1 items-center gap-1.5 overflow-hidden whitespace-nowrap">
                {crumbs.map((crumb, position) => (
                  <span
                    key={position}
                    className="flex min-w-0 items-center gap-1.5"
                  >
                    {position > 0 && (
                      <span className="text-sm leading-none text-muted-foreground">
                        ›
                      </span>
                    )}
                    {crumb.kind === 'ellipsis' ? (
                      <span
                        className="shrink-0 text-sm leading-none text-muted-foreground"
                        title={`中间 ${crumb.hidden} 层已折叠`}
                      >
                        …
                      </span>
                    ) : (
                      <button
                        type="button"
                        onClick={() => jumpTo(crumb.index)}
                        className={`max-w-[220px] truncate text-sm leading-none cursor-pointer hover:text-foreground ${
                          crumb.index === currentIndex
                            ? 'font-semibold text-foreground'
                            : 'text-muted-foreground'
                        }`}
                        title={crumb.view.detail}
                        aria-current={
                          crumb.index === currentIndex ? 'page' : undefined
                        }
                      >
                        {crumb.view.label}
                      </button>
                    )}
                  </span>
                ))}
              </div>

              <Button
                size="icon-sm"
                variant="ghost"
                className="shrink-0"
                title="关闭"
                aria-label="关闭弹窗"
                onClick={close}
              >
                <X className="h-3.5 w-3.5" />
              </Button>
            </header>

            {isChain && current.ref.kind === 'chain' ? (
              <div
                key={`${currentIndex}:${entityKey(current.ref)}`}
                className="aic-fade-swap min-h-0 flex-1 overflow-hidden"
              >
                <ChainView
                  itemId={current.ref.id}
                  overrides={current.ref.overrides}
                />
              </div>
            ) : (
              <ScrollArea
                key={`${currentIndex}:${entityKey(current.ref)}`}
                className="aic-fade-swap min-h-0 flex-1"
              >
                <div className="p-4">
                  {current.ref.kind === 'item' && (
                    <ItemView itemId={current.ref.id} />
                  )}
                  {current.ref.kind === 'recipe' && (
                    <RecipeView recipeId={current.ref.id} />
                  )}
                  {current.ref.kind === 'building' && (
                    <BuildingView
                      buildingId={current.ref.id}
                      instance={current.ref.instance}
                    />
                  )}
                </div>
              </ScrollArea>
            )}
          </Dialog.Content>
        )}
      </Dialog.Portal>
    </Dialog.Root>
  );
}
