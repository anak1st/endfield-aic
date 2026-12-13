/**
 * 全局实体弹窗：物品 / 配方 / 设备三种视图共用一套导航栈。
 *
 * - 新实体入栈、面包屑可回跳、返回逐层出栈；
 * - 只有一个宿主，不在弹窗里再开弹窗；
 * - `Esc` 与 `Alt+←` 由 App 统一处理，避免多处监听冲突。
 */

import { ChevronLeft, X } from 'lucide-react';
import { createPortal } from 'react-dom';
import { entityKey } from '@/domain/entity';
import { Button } from '@/ui/Button';
import { useOverlayStore, type EntityView } from '@/shell/overlayStore';
import { BuildingView } from './BuildingView';
import { ItemView } from './ItemView';
import { RecipeView } from './RecipeView';

export function EntityDialog() {
  const stack = useOverlayStore((state) => state.stack);
  const pop = useOverlayStore((state) => state.pop);
  const jumpTo = useOverlayStore((state) => state.jumpTo);
  const close = useOverlayStore((state) => state.close);

  if (stack.length === 0) return null;
  const current = stack[stack.length - 1];

  // 层级过深时只保留首两层与末两层，中间折叠为省略号。
  const crumbs: ({ kind: 'view'; view: EntityView; index: number } | { kind: 'ellipsis'; hidden: number })[] =
    stack.length > 5
      ? [
          { kind: 'view', view: stack[0], index: 0 },
          { kind: 'view', view: stack[1], index: 1 },
          { kind: 'ellipsis', hidden: stack.length - 4 },
          {
            kind: 'view',
            view: stack[stack.length - 2],
            index: stack.length - 2,
          },
          {
            kind: 'view',
            view: stack[stack.length - 1],
            index: stack.length - 1,
          },
        ]
      : stack.map((view, index) => ({ kind: 'view' as const, view, index }));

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
            title={stack.length > 1 ? '返回上一层' : '关闭'}
            onClick={stack.length > 1 ? pop : close}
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
                      crumb.index === stack.length - 1
                        ? 'font-semibold text-foreground'
                        : 'text-muted-foreground'
                    }`}
                    title={crumb.view.detail}
                    aria-current={
                      crumb.index === stack.length - 1 ? 'page' : undefined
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
