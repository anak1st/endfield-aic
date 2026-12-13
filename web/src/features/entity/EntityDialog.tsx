/**
 * 全局实体弹窗：物品 / 配方 / 设备三种视图共用一套导航栈。
 *
 * - 新实体入栈、面包屑可回跳、返回逐层出栈；
 * - 只有一个宿主，不在弹窗里再开弹窗；
 * - `Esc` 与 `Alt+←` 由 App 统一处理，避免多处监听冲突。
 */

import { useMemo } from 'react';
import { ChevronLeft, X } from 'lucide-react';
import { createPortal } from 'react-dom';
import { entityKey } from '@/domain/entity';
import { Button } from '@/ui/Button';
import { useCatalogStore } from '@/store/catalogStore';
import { useEntityNavStore } from '@/store/entityNavStore';
import { type EntityView, resolveEntityView } from './resolveView';
import { BuildingView } from './BuildingView';
import { ItemView } from './ItemView';
import { RecipeView } from './RecipeView';

export function EntityDialog() {
  const stack = useEntityNavStore((state) => state.stack);
  const pop = useEntityNavStore((state) => state.pop);
  const jumpTo = useEntityNavStore((state) => state.jumpTo);
  const close = useEntityNavStore((state) => state.close);
  const itemMap = useCatalogStore((state) => state.itemMap);
  const buildingMap = useCatalogStore((state) => state.buildingMap);
  const recipeIndex = useCatalogStore((state) => state.recipeIndex);

  const views = useMemo(
    () =>
      stack.map((ref) =>
        resolveEntityView(ref, { itemMap, buildingMap, recipeIndex }),
      ),
    [stack, itemMap, buildingMap, recipeIndex],
  );

  if (views.length === 0) return null;
  const current = views[views.length - 1];

  // 层级过深时只保留首两层与末两层，中间折叠为省略号。
  const crumbs: ({ kind: 'view'; view: EntityView; index: number } | { kind: 'ellipsis'; hidden: number })[] =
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

  return createPortal(
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-foreground/55 p-4"
      onClick={close}
      role="presentation"
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label={`${current.label} · 实体详情`}
        className="flex h-[var(--overlay-height)] max-h-[calc(100vh-2rem)] w-[var(--overlay-width)] max-w-[calc(100vw-2rem)] flex-col border border-border bg-card shadow-xl"
        onClick={(event) => event.stopPropagation()}
      >
        <div className="flex h-10 items-center gap-2 border-b border-border px-3">
          <Button
            size="icon-sm"
            variant="ghost"
            className="shrink-0"
            title={views.length > 1 ? '返回上一层' : '关闭'}
            onClick={views.length > 1 ? pop : close}
          >
            <ChevronLeft className="h-3.5 w-3.5" />
          </Button>

          <div className="flex min-w-0 flex-1 items-center gap-1 overflow-hidden whitespace-nowrap">
            {crumbs.map((crumb, position) => (
              <span key={position} className="flex min-w-0 items-center gap-1">
                {position > 0 && (
                  <span className="text-sm leading-none text-muted-foreground">›</span>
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
                      crumb.index === views.length - 1
                        ? 'font-semibold text-foreground'
                        : 'text-muted-foreground'
                    }`}
                    title={crumb.view.detail}
                    aria-current={
                      crumb.index === views.length - 1 ? 'page' : undefined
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
            onClick={close}
          >
            <X className="h-3.5 w-3.5" />
          </Button>
        </div>

        <div key={entityKey(current.ref)} className="min-h-0 flex-1 overflow-y-auto p-4">
          {current.ref.kind === 'item' && <ItemView itemId={current.ref.id} />}
          {current.ref.kind === 'recipe' && <RecipeView recipeId={current.ref.id} />}
          {current.ref.kind === 'building' && (
            <BuildingView buildingId={current.ref.id} instance={current.ref.instance} />
          )}
        </div>
      </div>
    </div>,
    document.body,
  );
}
