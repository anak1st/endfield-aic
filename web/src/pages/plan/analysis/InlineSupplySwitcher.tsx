/**
 * 表内工艺与「已有库存」供给方式切换器。
 */

import { Check, ChevronDown, Package } from 'lucide-react';
import { Popover } from 'radix-ui';
import { useMemo, useState } from 'react';
import { BUILDING_MAP, ITEM_MAP } from '@/domain/catalogData';
import { candidateRecipesForItem } from '@/domain/itemTree';
import { environmentKindLabel, recipeKindLabel } from '@/domain/recipes';
import { openEntity } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Z_LAYER } from '@/ui/layers';

/**
 * 表内统一供给方式与工艺选择器（固定 h-6、rounded-[2px]）：
 * - 上方列出全部候选合成配方，选中任意配方自动退出「已有库存」状态；
 * - 底部提供「已有库存（不展开上游）」开关，随时可切换或取消。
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

  if (!interactive) {
    return currentRecipeId && currentRecipeName ? (
      <button
        type="button"
        title={currentRecipeName}
        onClick={() => openEntity({ kind: 'recipe', id: currentRecipeId })}
        className="block max-w-full truncate text-left text-xs text-muted-foreground hover:text-foreground hover:underline cursor-pointer"
      >
        {currentRecipeName}
      </button>
    ) : (
      <span className="block truncate text-xs text-muted-foreground">
        {currentRecipeName ?? '—'}
      </span>
    );
  }

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button
          type="button"
          title={isExternal ? '已有库存（点击切换供给方式）' : (currentRecipeName ?? '选择工艺')}
          className={`inline-flex h-6 max-w-full items-center gap-1 rounded-[2px] border px-2 text-2xs transition-colors cursor-pointer ${
            isExternal
              ? 'border-amber-700/35 bg-amber-50 font-medium text-amber-900 hover:bg-amber-100/80'
              : 'border-border bg-card text-foreground hover:border-foreground/45 hover:bg-accent'
          }`}
        >
          {isExternal && <Package className="h-3 w-3 shrink-0 text-amber-700" />}
          <span className="min-w-0 truncate">
            {isExternal ? '已有库存' : (currentRecipeName ?? '选择工艺')}
          </span>
          <ChevronDown className="h-3 w-3 shrink-0 opacity-65" />
        </button>
      </Popover.Trigger>

      <Popover.Portal>
        <Popover.Content
          side="bottom"
          align="start"
          sideOffset={4}
          className={`${Z_LAYER.POPOVER} aic-popover-in w-80 rounded-[2px] border border-foreground/25 bg-card p-1.5 shadow-lg outline-none`}
        >
          <div className="mb-1 border-b border-border px-1.5 pb-1 text-3xs font-medium text-foreground">
            {ITEM_MAP.get(itemId)?.name ?? itemId} · 供给方式
          </div>

          {candidates.length > 0 && (
            <div className="max-h-56 space-y-1 overflow-y-auto">
              {candidates.map((alt) => {
                const active = !isExternal && alt.id === currentRecipeId;
                const bldId = alt.buildings[0];
                const bld = bldId ? BUILDING_MAP.get(bldId) : undefined;
                return (
                  <button
                    key={alt.id}
                    type="button"
                    onClick={() => {
                      onSelectRecipe(itemId, alt.id);
                      setOpen(false);
                    }}
                    className={`flex w-full items-center gap-2 rounded-[2px] border px-2 py-1.5 text-left transition-colors cursor-pointer ${
                      active
                        ? 'border-foreground/45 bg-accent'
                        : 'border-transparent hover:border-border hover:bg-secondary/45'
                    }`}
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
                );
              })}
            </div>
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
