/**
 * 表内工艺与「已有库存」供给方式切换器。
 *
 * 非库存态下拆分职责：点击工艺名直达配方详情，点击右侧切换按钮打开工艺与库存选择弹层。
 */

import { ArrowUpRight, Check, ChevronDown, Package } from 'lucide-react';
import { Popover } from 'radix-ui';
import { useMemo, useState } from 'react';
import { BUILDING_MAP, ITEM_MAP } from '@/domain/catalog/data';
import { candidateRecipesForItem } from '@/domain/production/itemTree';
import { environmentKindLabel, recipeKindLabel } from '@/domain/production/recipes';
import { openEntity } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { ScrollArea } from '@/ui/ScrollArea';
import { Z_LAYER } from '@/ui/layers';

/**
 * 表内统一供给方式与工艺选择器：
 * - 非库存态：左侧工艺名负责打开当前配方详情，右侧独立小按钮负责打开切换弹层；
 * - 已有库存态：无当前配方，整块按钮打开弹层以便恢复合成或选用指定配方；
 * - 弹层内每条候选配方支持直接选用，或点击右侧图标预览配方详情。
 */
export function InlineSupplySwitcher({
  itemId,
  currentRecipeId,
  currentRecipeName,
  isExternal,
  canToggleExternal,
  onSelectRecipe,
  onToggleExternal,
}: {
  itemId: string;
  currentRecipeId: string | null;
  currentRecipeName: string | null;
  isExternal: boolean;
  canToggleExternal: boolean;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const candidates = useMemo(() => candidateRecipesForItem(itemId), [itemId]);
  const interactive = candidates.length > 1 || canToggleExternal || isExternal;

  const recipeLink =
    currentRecipeId && currentRecipeName ? (
      <button
        type="button"
        title={`查看配方：${currentRecipeName}`}
        onClick={() => openEntity({ kind: 'recipe', id: currentRecipeId })}
        className="min-w-0 truncate text-left text-foreground hover:underline cursor-pointer"
      >
        {currentRecipeName}
      </button>
    ) : (
      <span className="min-w-0 truncate text-muted-foreground">
        {currentRecipeName ?? '—'}
      </span>
    );

  if (!interactive) {
    return <div className="flex max-w-full items-center">{recipeLink}</div>;
  }

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      {isExternal ? (
        <Popover.Trigger asChild>
          <button
            type="button"
            title="已有库存（点击切换供给方式）"
            className="inline-flex h-6 max-w-full items-center gap-1 rounded-[2px] border border-amber-700/35 bg-amber-50 px-2 text-2xs font-medium text-amber-900 transition-colors hover:bg-amber-100/80 cursor-pointer"
          >
            <Package className="h-3 w-3 shrink-0 text-amber-700" />
            <span className="min-w-0 truncate">已有库存</span>
            <ChevronDown className="h-3 w-3 shrink-0 opacity-65" />
          </button>
        </Popover.Trigger>
      ) : (
        <div className="inline-flex max-w-full items-center gap-1.5">
          {recipeLink}
          <Popover.Trigger asChild>
            <button
              type="button"
              title={
                candidates.length > 1
                  ? `切换工艺或供给方式（共 ${candidates.length} 种配方）`
                  : '切换供给方式'
              }
              aria-label="切换工艺或供给方式"
              className={`inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-[2px] border transition-colors cursor-pointer ${
                open
                  ? 'border-foreground/50 bg-accent text-foreground'
                  : 'border-border bg-card text-muted-foreground hover:border-foreground/45 hover:bg-accent hover:text-foreground'
              }`}
            >
              <ChevronDown className="h-3 w-3" />
            </button>
          </Popover.Trigger>
        </div>
      )}

      <Popover.Portal>
        <Popover.Content
          side="bottom"
          align="end"
          sideOffset={4}
          onCloseAutoFocus={(event) => event.preventDefault()}
          className={`${Z_LAYER.POPOVER} aic-popover-in w-80 rounded-[2px] border border-foreground/25 bg-card p-1.5 shadow-lg outline-none`}
        >
          <div className="mb-1 border-b border-border px-1.5 pb-1 text-3xs font-medium text-foreground">
            {ITEM_MAP.get(itemId)?.name ?? itemId} · 供给方式
          </div>

          {candidates.length > 0 && (
            <ScrollArea viewportClassName="max-h-56 [&>div]:!block">
              <div className="space-y-1">
              {candidates.map((alt) => {
                const active = !isExternal && alt.id === currentRecipeId;
                const bldId = alt.buildings[0];
                const bld = bldId ? BUILDING_MAP.get(bldId) : undefined;
                return (
                  <div
                    key={alt.id}
                    className={`flex items-center gap-1 rounded-[2px] border transition-colors ${
                      active
                        ? 'border-foreground/45 bg-accent'
                        : 'border-transparent hover:border-border hover:bg-secondary/45'
                    }`}
                  >
                    <button
                      type="button"
                      onClick={() => {
                        onSelectRecipe(itemId, alt.id);
                        setOpen(false);
                      }}
                      className="flex min-w-0 flex-1 items-center gap-2 px-2 py-1.5 text-left cursor-pointer"
                    >
                      {bld && (
                        <BuildingIcon
                          buildingId={bld.id}
                          alt={bld.name}
                          className="h-4 w-4 shrink-0 object-contain"
                        />
                      )}
                      <div className="min-w-0 flex-1">
                        <div className="truncate text-2xs font-medium text-foreground">
                          {alt.name}
                        </div>
                        <div className="mt-1 flex flex-wrap items-center gap-1">
                          <Badge variant="secondary">
                            {recipeKindLabel(alt.kind)}
                          </Badge>
                          {alt.environment && (
                            <Badge variant="environment">
                              {environmentKindLabel(alt.environment.kind)}
                            </Badge>
                          )}
                          {alt.activation_inputs.length > 0 && (
                            <Badge variant="warning">需激活</Badge>
                          )}
                        </div>
                      </div>
                      {active && (
                        <Check className="h-3.5 w-3.5 shrink-0 text-foreground" />
                      )}
                    </button>
                    <button
                      type="button"
                      title={`查看配方详情：${alt.name}`}
                      aria-label={`查看配方详情：${alt.name}`}
                      onClick={() => {
                        setOpen(false);
                        openEntity({ kind: 'recipe', id: alt.id });
                      }}
                      className="mr-1 inline-flex h-6 w-6 shrink-0 items-center justify-center rounded-[2px] text-muted-foreground transition-colors hover:bg-card hover:text-foreground cursor-pointer"
                    >
                      <ArrowUpRight className="h-3.5 w-3.5" />
                    </button>
                  </div>
                );
              })}
              </div>
            </ScrollArea>
          )}

          {(canToggleExternal || isExternal) && (
            <div className="mt-1 border-t border-border pt-1">
              <button
                type="button"
                onClick={() => {
                  onToggleExternal(itemId);
                  setOpen(false);
                }}
                className={`flex w-full items-center gap-2 rounded-[2px] border px-2 py-1.5 text-left transition-colors cursor-pointer ${
                  isExternal
                    ? 'border-amber-700/35 bg-amber-50 text-amber-900'
                    : 'border-transparent text-foreground hover:border-border hover:bg-secondary/45'
                }`}
              >
                <Package className="h-4 w-4 shrink-0 text-amber-700" />
                <div className="min-w-0 flex-1">
                  <div className="text-2xs font-medium">
                    {isExternal ? '取消已有库存（恢复合成）' : '已有库存'}
                  </div>
                  <div className="text-3xs text-muted-foreground">
                    {isExternal
                      ? '重新按默认工艺展开上游产线'
                      : '视为现成供应，不再展开上游制造'}
                  </div>
                </div>
                {isExternal && (
                  <Check className="h-3.5 w-3.5 shrink-0 text-amber-800" />
                )}
              </button>
            </div>
          )}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
