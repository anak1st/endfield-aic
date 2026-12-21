import { ChevronDown, ChevronRight, GitFork, Undo2 } from 'lucide-react';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import { ITEM_MAP } from '@/domain/catalog/data';
import type {
  TreeFoldTag,
  TreeNode,
  TreeNodeKind,
} from '@/domain/model/plan';
import { openEntity, openItemChain } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { InlineSupplySwitcher } from './InlineSupplySwitcher';
import { formatLogisticsLines, formatQuantity, workloadExact } from './format';
import { SectionBandLabel } from './tablePrimitives';
import {
  SECTION_BAND_CLASS,
  TABLE_CLASS,
  TABLE_HEAD_CLASS,
  TH_CELL_CLASS,
} from './tableStyles';

/**
 * 依赖树表：按目标产线、共享中间产物与环境维持分组，保持树线贯通。
 */

function resolveTreeKindBadge(
  kind: TreeNodeKind,
  isExternal: boolean,
): {
  text: string;
  variant: 'warning' | 'environment' | 'success' | 'destructive';
} | null {
  if (isExternal) {
    return { text: '已有库存', variant: 'warning' };
  }
  switch (kind) {
    case 'activation_input':
      return { text: '激活', variant: 'warning' };
    case 'environment_emitter':
      return { text: '环境', variant: 'environment' };
    case 'formation_emitter':
      return { text: '阵列', variant: 'environment' };
    case 'byproduct_credit':
      return { text: '副产抵扣', variant: 'success' };
    case 'external_or_unmet':
      return { text: '缺口', variant: 'destructive' };
    default:
      return null;
  }
}

function resolveTreeFoldBadge(
  tag: TreeFoldTag,
): { text: string; variant: 'secondary' | 'warning' | 'destructive' } | null {
  switch (tag) {
    case 'shared_ref':
      return { text: '共享', variant: 'secondary' };
    case 'cycle_ref':
      return { text: '闭环', variant: 'warning' };
    case 'capped':
      return { text: '触顶', variant: 'destructive' };
    case 'unmet':
      return { text: '不足', variant: 'destructive' };
    default:
      return null;
  }
}

interface FlatTreeRow {
  pathKey: string;
  depth: number;
  ancestorHasNext: boolean[];
  isLast: boolean;
  node: TreeNode;
  hasChildren: boolean;
  anchorId?: string;
  isFlashed?: boolean;
}

/** 为同一父节点下的子列表生成稳定语义折叠键，避免树结构变化时按数组下标错位折叠。 */
export function buildSemanticTreeKeys(
  nodes: TreeNode[],
  parentKey = '',
): string[] {
  const counts = new Map<string, number>();
  return nodes.map((node) => {
    const base = `${node.kind}:${node.item ?? node.label}:${node.recipe ?? node.building ?? ''}`;
    const seen = counts.get(base) ?? 0;
    counts.set(base, seen + 1);
    const segment = seen === 0 ? base : `${base}#${seen}`;
    return parentKey ? `${parentKey}/${segment}` : segment;
  });
}

export function DependencyTreeTable({
  sections,
  collapsed,
  flashSharedItem,
  targetItems,
  externalSet,
  recipeOverrides,
  showLogistics,
  onToggleCollapse,
  onJumpShared,
  onSelectRecipe,
  onToggleExternal,
}: {
  sections: {
    targets: { root: TreeNode; rootIdx: number }[];
    shared: { root: TreeNode; rootIdx: number }[];
    env: { root: TreeNode; rootIdx: number }[];
  };
  collapsed: Set<string>;
  flashSharedItem: string | null;
  targetItems: Set<string>;
  externalSet: Set<string>;
  recipeOverrides: Record<string, string>;
  showLogistics: boolean;
  onToggleCollapse: (key: string) => void;
  onJumpShared: (itemId: string) => void;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  const orderedRoots = [
    ...sections.targets,
    ...sections.shared,
    ...sections.env,
  ].sort((a, b) => a.rootIdx - b.rootIdx);
  const rootKeyByIdx = new Map<number, string>();
  const computedRootKeys = buildSemanticTreeKeys(
    orderedRoots.map((entry) => entry.root),
  );
  orderedRoots.forEach((entry, idx) => {
    rootKeyByIdx.set(entry.rootIdx, computedRootKeys[idx]);
  });

  const groups = [
    { key: 'targets', title: '目标产线', items: sections.targets },
    { key: 'shared', title: '共享中间产物', items: sections.shared },
    { key: 'env', title: '环境维持', items: sections.env },
  ].filter((g) => g.items.length > 0);

  const visibleColCount = 5 + (showLogistics ? 1 : 0);
  const minWidth = 280 + 84 + (showLogistics ? 76 : 0) + 172 + 196 + 68;
  const colGroup = (
    <colgroup>
      <col />
      <col className="w-[84px]" />
      {showLogistics && <col className="w-[76px]" />}
      <col className="w-[172px]" />
      <col className="w-[196px]" />
      <col className="w-[68px]" />
    </colgroup>
  );

  return (
    <ScrollArea orientation="both" className="min-h-0 flex-1 bg-card">
      <div style={{ minWidth }} className="w-full bg-card">
        <table className={TABLE_CLASS}>
          {colGroup}
          <thead className={TABLE_HEAD_CLASS}>
            <tr className="h-8">
                <th className={`${TH_CELL_CLASS} pl-4 pr-3`}>产物层级</th>
                <th className={`${TH_CELL_CLASS} px-3 text-right`}>
                  速率 (/m)
                </th>
                {showLogistics && (
                  <th className={`${TH_CELL_CLASS} px-3 text-right`}>
                    带 / 管
                  </th>
                )}
                <th className={`${TH_CELL_CLASS} px-3`}>工艺 / 供给</th>
                <th className={`${TH_CELL_CLASS} px-3`}>设备 / 阵列用量</th>
                <th
                  className={`${TH_CELL_CLASS} pl-3 pr-4 text-right`}
                  aria-label="操作"
                />
              </tr>
          </thead>
          <tbody>
        {groups.map((group) => {
          const rows: FlatTreeRow[] = [];

          for (const { root, rootIdx } of group.items) {
            const walk = (
              n: TreeNode,
              pathKey: string,
              depth: number,
              ancestorHasNext: boolean[],
              isLast: boolean,
            ) => {
              const hasChildren = n.children.length > 0;
              rows.push({
                pathKey,
                depth,
                ancestorHasNext,
                isLast,
                node: n,
                hasChildren,
                anchorId:
                  group.key === 'shared' && depth === 0 && n.item
                    ? `analysis-shared-${n.item}`
                    : undefined,
                isFlashed:
                  group.key === 'shared' &&
                  depth === 0 &&
                  n.item !== null &&
                  n.item === flashSharedItem,
              });
              if (hasChildren && !collapsed.has(pathKey)) {
                const nextAncestors =
                  depth === 0 ? [] : [...ancestorHasNext, !isLast];
                const childKeys = buildSemanticTreeKeys(n.children, pathKey);
                n.children.forEach((child, idx) =>
                  walk(
                    child,
                    childKeys[idx],
                    depth + 1,
                    nextAncestors,
                    idx === n.children.length - 1,
                  ),
                );
              }
            };
            walk(root, rootKeyByIdx.get(rootIdx) ?? String(rootIdx), 0, [], true);
          }

          return (
            <TreeGroupRows
              key={group.key}
              title={group.title}
              colSpan={visibleColCount}
              showLogistics={showLogistics}
              rows={rows}
              collapsed={collapsed}
              targetItems={targetItems}
              externalSet={externalSet}
              recipeOverrides={recipeOverrides}
              onToggleCollapse={onToggleCollapse}
              onJumpShared={onJumpShared}
              onSelectRecipe={onSelectRecipe}
              onToggleExternal={onToggleExternal}
            />
          );
        })}
          </tbody>
        </table>
      </div>
    </ScrollArea>
  );
}

function TreeGroupRows({
  title,
  colSpan,
  showLogistics,
  rows,
  collapsed,
  targetItems,
  externalSet,
  recipeOverrides,
  onToggleCollapse,
  onJumpShared,
  onSelectRecipe,
  onToggleExternal,
}: {
  title: string;
  colSpan: number;
  showLogistics: boolean;
  rows: FlatTreeRow[];
  collapsed: Set<string>;
  targetItems: Set<string>;
  externalSet: Set<string>;
  recipeOverrides: Record<string, string>;
  onToggleCollapse: (key: string) => void;
  onJumpShared: (itemId: string) => void;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  return (
    <>
      <tr className="h-8">
        <th
          colSpan={colSpan}
          className={`${SECTION_BAND_CLASS} px-4 py-0`}
        >
          <SectionBandLabel title={title} />
        </th>
      </tr>
      {rows.map(
        ({
          pathKey,
          depth,
          ancestorHasNext,
          isLast,
          node,
          hasChildren,
          anchorId,
          isFlashed,
        }) => {
          const isClosed = collapsed.has(pathKey);
          const isExternal = node.item ? externalSet.has(node.item) : false;
          const isTarget = node.item ? targetItems.has(node.item) : false;
          const kb = resolveTreeKindBadge(node.kind, isExternal);
          const fb = resolveTreeFoldBadge(node.tag);
          const logistics = formatLogisticsLines(node.rate_per_min, node.matter);
          const displayName = node.item
            ? (ITEM_MAP.get(node.item)?.name ?? node.label)
            : node.label;
          const canToggleExternal =
            Boolean(node.item) &&
            !isTarget &&
            node.kind !== 'environment_emitter' &&
            node.kind !== 'formation_emitter' &&
            node.kind !== 'byproduct_credit' &&
            (isExternal || node.children.length > 0 || node.tag === 'shared_ref');

          return (
            <tr
              key={pathKey}
              id={anchorId}
              className={`h-9 transition-colors hover:bg-[#f8f9fb] ${
                isFlashed
                  ? 'bg-signal/20'
                  : isExternal
                    ? 'bg-amber-50/35'
                    : depth === 0
                      ? 'bg-card font-medium'
                      : 'bg-card'
              }`}
            >
              <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                <div className="flex h-9 min-w-0 items-center">
                  {/* 祖先贯通竖线 */}
                  {ancestorHasNext.map((hasNext, level) => (
                    <span
                      key={level}
                      aria-hidden
                      className="relative h-9 w-5 shrink-0"
                    >
                      {hasNext && (
                        <span className="absolute -top-px -bottom-px left-2 w-px bg-border" />
                      )}
                    </span>
                  ))}

                  {/* 当前层级折线：├ 或 └ */}
                  {depth > 0 && (
                    <span
                      aria-hidden
                      className="relative h-9 w-5 shrink-0"
                    >
                      <span
                        className={`absolute left-2 -top-px w-px bg-border ${
                          isLast ? 'h-[19px]' : '-bottom-px'
                        }`}
                      />
                      <span className="absolute left-2 top-1/2 h-px w-3 -translate-y-1/2 bg-border" />
                    </span>
                  )}

                  {/* 仅对可折叠节点渲染紧凑展开框；展开态自底部向下引出树干连接子级 */}
                  {hasChildren && (
                    <span className="relative mr-1.5 inline-flex h-9 w-4 shrink-0 items-center justify-center">
                      {!isClosed && (
                        <span
                          aria-hidden
                          className="absolute -bottom-px left-2 top-1/2 w-px bg-border"
                        />
                      )}
                      <button
                        type="button"
                        onClick={() => onToggleCollapse(pathKey)}
                        aria-label={isClosed ? '展开子依赖' : '收起子依赖'}
                        className="relative z-[1] inline-flex h-4 w-4 items-center justify-center rounded-[2px] border border-border bg-card text-muted-foreground transition-colors hover:border-foreground/50 hover:text-foreground cursor-pointer"
                      >
                        {isClosed ? (
                          <ChevronRight className="h-3 w-3" />
                        ) : (
                          <ChevronDown className="h-3 w-3" />
                        )}
                      </button>
                    </span>
                  )}

                  {node.item ? (
                    <img
                      src={itemIconUrl(node.item)}
                      alt=""
                      className="mr-1.5 h-4.5 w-4.5 shrink-0 object-contain"
                    />
                  ) : node.building ? (
                    <BuildingIcon
                      buildingId={node.building}
                      alt={node.building_name ?? ''}
                      className="mr-1.5 h-4.5 w-4.5 shrink-0 object-contain"
                    />
                  ) : null}

                  <button
                    type="button"
                    title={displayName}
                    disabled={!node.item && !node.recipe}
                    onClick={() => {
                      if (node.item) {
                        openEntity({ kind: 'item', id: node.item });
                      } else if (node.recipe) {
                        openEntity({ kind: 'recipe', id: node.recipe });
                      }
                    }}
                    className={`min-w-0 truncate text-left ${
                      node.item || node.recipe
                        ? 'text-foreground hover:underline cursor-pointer'
                        : 'text-foreground'
                    }`}
                  >
                    {displayName}
                  </button>

                  {(kb || fb) && (
                    <div className="ml-1.5 flex shrink-0 items-center gap-1">
                      {kb && <Badge variant={kb.variant}>{kb.text}</Badge>}
                      {fb &&
                        (node.tag === 'shared_ref' && node.item ? (
                          <button
                            type="button"
                            onClick={() => onJumpShared(node.item!)}
                            title="定位到下方共享产线"
                            className="cursor-pointer"
                          >
                            <Badge
                              variant="secondary"
                              className="hover:border-foreground/50"
                            >
                              {fb.text} ↘
                            </Badge>
                          </button>
                        ) : (
                          <Badge variant={fb.variant}>{fb.text}</Badge>
                        ))}
                    </div>
                  )}
                </div>
              </td>

              <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-foreground">
                {node.rate_per_min !== null ? formatQuantity(node.rate_per_min) : '—'}
              </td>

              {showLogistics && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {logistics ?? '—'}
                </td>
              )}

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                {node.item && (node.recipe_name || isExternal) ? (
                  <InlineSupplySwitcher
                    itemId={node.item}
                    currentRecipeId={node.recipe}
                    currentRecipeName={node.recipe_name}
                    isExternal={isExternal}
                    canToggleExternal={canToggleExternal}
                    onSelectRecipe={onSelectRecipe}
                    onToggleExternal={onToggleExternal}
                  />
                ) : node.recipe && node.recipe_name ? (
                  <button
                    type="button"
                    title={node.recipe_name}
                    onClick={() =>
                      openEntity({ kind: 'recipe', id: node.recipe! })
                    }
                    className="block max-w-full truncate text-left text-foreground hover:underline cursor-pointer"
                  >
                    {node.recipe_name}
                  </button>
                ) : (
                  <span
                    title={node.recipe_name ?? undefined}
                    className="block truncate text-muted-foreground"
                  >
                    {node.recipe_name ?? '—'}
                  </span>
                )}
              </td>

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                {node.building && node.building_name ? (
                  <div className="flex min-w-0 items-center gap-1.5">
                    <BuildingIcon
                      buildingId={node.building}
                      alt={node.building_name}
                      className="h-4 w-4 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={node.building_name}
                      onClick={() =>
                        openEntity({ kind: 'building', id: node.building! })
                      }
                      className="min-w-0 flex-1 truncate text-left text-foreground hover:underline cursor-pointer"
                    >
                      {node.building_name}
                    </button>
                    {node.workload !== null && (
                      <span className="font-mono flex shrink-0 items-baseline gap-1 text-foreground">
                        <span>{formatQuantity(workloadExact(node.workload))}</span>
                        <span className="text-3xs text-muted-foreground">
                          {node.workload.kind === 'equipment'
                            ? `/${node.workload.actual_machines}台`
                            : `格 / ${node.workload.discrete_belts}带`}
                        </span>
                      </span>
                    )}
                  </div>
                ) : (
                  <span className="text-muted-foreground">—</span>
                )}
              </td>

              <td className="h-9 whitespace-nowrap py-0 pl-3 pr-4 text-right">
                {node.item && (
                  <div className="inline-flex items-center justify-end gap-0.5">
                    <Button
                      size="icon-sm"
                      variant="ghost"
                      title="查看合成树"
                      aria-label="查看合成树"
                      onClick={() => openItemChain(node.item!, recipeOverrides)}
                    >
                      <GitFork className="h-3.5 w-3.5" />
                    </Button>
                    {isExternal && (
                      <Button
                        size="icon-sm"
                        variant="ghost"
                        title="取消已有库存，恢复展开上游"
                        aria-label="取消已有库存"
                        onClick={() => onToggleExternal(node.item!)}
                      >
                        <Undo2 className="h-3.5 w-3.5" />
                      </Button>
                    )}
                  </div>
                )}
              </td>
            </tr>
          );
        },
      )}
    </>
  );
}
