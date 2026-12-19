/**
 * 物品横向合成树实体视图：
 *
 * 与 `ItemView` 保持一致的实体头部（物品图标 + 名称/ID/标签 + 右侧业务操作按钮），
 * 下方铺满横向合成树画布，保证 `EntityDialog` 顶栏只承载纯导航功能。
 */

import { RotateCcw, TableProperties } from 'lucide-react';
import { Suspense, lazy } from 'react';
import { useNavigate } from 'react-router';
import {
  ITEM_CATEGORY_LABELS,
  itemMatterZh,
  itemIconUrl,
} from '@/domain/view/catalogDisplay';
import { ITEM_MAP } from '@/domain/catalog/data';
import { PLAN_PATH } from '@/app/routes';
import { useEntityNavStore } from '@/store/entityNavStore';
import { usePlanStore } from '@/store/planStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';

const LazyItemTreeView = lazy(() =>
  import('@/features/chain/ItemTreeView').then((m) => ({
    default: m.ItemTreeView,
  })),
);

const EMPTY_OVERRIDES: Record<string, string> = {};

interface ChainViewProps {
  itemId: string;
  overrides?: Record<string, string>;
}

export function ChainView({ itemId, overrides }: ChainViewProps) {
  const navigate = useNavigate();
  const setTopChainOverride = useEntityNavStore((s) => s.setTopChainOverride);
  const resetTopChainOverrides = useEntityNavStore(
    (s) => s.resetTopChainOverrides,
  );
  const closeEntity = useEntityNavStore((s) => s.close);
  const seedForItem = usePlanStore((s) => s.seedForItem);

  const item = ITEM_MAP.get(itemId);
  const activeOverrides = overrides ?? EMPTY_OVERRIDES;
  const overrideCount = Object.keys(activeOverrides).length;

  if (!item) {
    return (
      <div className="p-4 text-xs text-muted-foreground">
        未找到物品：{itemId}
      </div>
    );
  }

  return (
    <div className="flex h-full min-h-0 flex-col">
      {/* 与 ItemView 对齐的统一实体头部 */}
      <header className="flex shrink-0 items-start gap-3 border-b border-border bg-card p-4 pb-3.5">
        <div className="flex h-14 w-14 shrink-0 items-center justify-center rounded-[2px] border border-border bg-card p-1.5">
          <img
            src={itemIconUrl(item.id)}
            alt={item.name}
            className="h-full w-full object-contain"
          />
        </div>
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-base font-semibold text-foreground">
            {item.name}
          </h2>
          <p className="font-mono text-3xs text-muted-foreground">{item.id}</p>
          <div className="mt-1.5 flex flex-wrap items-center gap-1">
            <Badge variant="secondary">
              {ITEM_CATEGORY_LABELS[item.category]}
            </Badge>
            <Badge variant="outline">{itemMatterZh(item.matter)}</Badge>
          </div>
        </div>
        <div className="flex shrink-0 items-center gap-2">
          {overrideCount > 0 && (
            <Button
              size="default"
              variant="outline"
              onClick={resetTopChainOverrides}
            >
              <RotateCcw className="h-3.5 w-3.5" />
              <span>重置配方 ({overrideCount})</span>
            </Button>
          )}
          <Button
            size="default"
            variant="signal"
            onClick={() => {
              seedForItem(item.id, activeOverrides);
              closeEntity();
              navigate(PLAN_PATH);
            }}
          >
            <TableProperties className="h-3.5 w-3.5" />
            <span>配方分析</span>
          </Button>
        </div>
      </header>

      <div className="min-h-0 flex-1 overflow-hidden bg-[#f8f9fb]">
        <Suspense
          fallback={
            <div className="flex h-full items-center justify-center bg-[#f8f9fb] font-mono text-xs text-muted-foreground">
              LOADING...
            </div>
          }
        >
          <LazyItemTreeView
            rootItemId={item.id}
            recipeOverrides={activeOverrides}
            onSelectRecipe={setTopChainOverride}
          />
        </Suspense>
      </div>
    </div>
  );
}
