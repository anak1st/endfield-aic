/**
 * 物品横向合成树画布（纯无环、无数字、带节点配方选择弹层与子树折叠）。
 *
 * - 强制 `colorMode="light"` 与柔和浅白工程画布（`#f8f9fb`），避免系统深色模式触发黑底；
 * - 零外部图布局依赖：由 `layoutItemTree` 0ms 同步排出严格无交叉左→右树；
 * - 全卡固定 `244×94px`、`rounded-[2px]`，标签统一走 `<Badge>` 原语。
 */

import '@xyflow/react/dist/style.css';
import {
  Background,
  Controls,
  type Edge,
  Handle,
  MarkerType,
  type Node,
  type NodeProps,
  Position,
  ReactFlow,
  ReactFlowProvider,
  useReactFlow,
} from '@xyflow/react';
import { Check, ChevronDown, Maximize2, Minus, Plus } from 'lucide-react';
import { Popover } from 'radix-ui';
import { useEffect, useMemo, useState } from 'react';
import { itemIconUrl } from '@/domain/catalog';
import { BUILDING_MAP, ITEM_MAP } from '@/domain/catalogData';
import {
  type ItemTreeNode,
  TREE_NODE_HEIGHT,
  TREE_NODE_WIDTH,
  buildItemTree,
  layoutItemTree,
} from '@/domain/itemTree';
import { environmentKindLabel, recipeKindLabel } from '@/domain/recipes';
import { pushEntity } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';

interface TreeNodePayload extends Record<string, unknown> {
  tree: ItemTreeNode;
  dimmed: boolean;
  highlighted: boolean;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleCollapse: (nodeId: string) => void;
}

type SynthesisFlowNode = Node<TreeNodePayload, 'synthesis'>;

function SynthesisTreeNodeCard({ data }: NodeProps<SynthesisFlowNode>) {
  const { tree, dimmed, highlighted, onSelectRecipe, onToggleCollapse } = data;
  const [pickerOpen, setPickerOpen] = useState(false);

  const buildingId = tree.recipe?.buildings[0];
  const building = buildingId ? BUILDING_MAP.get(buildingId) : undefined;
  const env = tree.recipe?.environment;
  const altCount = tree.alternatives.length;
  const canToggleUpstream = tree.children.length > 0 || tree.collapsed;

  return (
    <div
      style={{ width: TREE_NODE_WIDTH, height: TREE_NODE_HEIGHT }}
      className={`relative flex flex-col justify-between rounded-[2px] border bg-card transition-opacity select-none ${
        tree.isRoot
          ? 'border-foreground/55 shadow-[0_2px_8px_rgba(20,22,25,0.08)]'
          : highlighted
            ? 'border-foreground/65 shadow-[0_1px_3px_rgba(20,22,25,0.06)]'
            : 'border-border shadow-[0_1px_2px_rgba(20,22,25,0.03)] hover:border-foreground/45'
      } ${dimmed ? 'opacity-30' : 'opacity-100'}`}
    >
      {canToggleUpstream && (
        <Handle
          type="target"
          position={Position.Left}
          className="!h-2 !w-2 !rounded-[2px] !border !border-foreground/45 !bg-card"
        />
      )}
      {!tree.isRoot && (
        <Handle
          type="source"
          position={Position.Right}
          className="!h-2 !w-2 !rounded-[2px] !border !border-foreground/45 !bg-card"
        />
      )}

      {/* 左侧子树折叠/展开控件 */}
      {canToggleUpstream && (
        <button
          type="button"
          title={
            tree.collapsed
              ? `展开上游（已折叠 ${tree.hiddenDescendants} 项）`
              : '收起上游'
          }
          onClick={(e) => {
            e.stopPropagation();
            onToggleCollapse(tree.nodeId);
          }}
          className={`nodrag nopan absolute -left-3 top-1/2 z-10 inline-flex h-5 -translate-y-1/2 items-center justify-center gap-0.5 rounded-[2px] border px-1 font-mono text-3xs leading-none transition-colors cursor-pointer ${
            tree.collapsed
              ? 'border-foreground bg-foreground text-card font-semibold'
              : 'border-border bg-card text-muted-foreground hover:border-foreground/55 hover:text-foreground'
          }`}
        >
          {tree.collapsed ? (
            <>
              <Plus className="h-2.5 w-2.5" />
              <span>{tree.hiddenDescendants}</span>
            </>
          ) : (
            <Minus className="h-2.5 w-2.5" />
          )}
        </button>
      )}

      {/* 上半区：物品图标 + 名称 + 状态标签 */}
      <button
        type="button"
        onClick={() => pushEntity({ kind: 'item', id: tree.itemId })}
        className="nodrag flex min-h-0 flex-1 items-center gap-2.5 px-2.5 pt-2 pb-1.5 text-left cursor-pointer"
      >
        <div className="grid h-10 w-10 shrink-0 place-items-center rounded-[2px] border border-border/80 bg-[#f8f9fb]">
          <img
            src={itemIconUrl(tree.itemId)}
            alt={tree.itemName}
            className="h-7 w-7 object-contain"
            draggable={false}
          />
        </div>
        <div className="min-w-0 flex-1">
          <div className="truncate text-xs font-semibold text-foreground">
            {tree.itemName}
          </div>
          <div className="mt-1 flex flex-wrap items-center gap-1">
            <Badge variant="secondary">{tree.matterLabel}</Badge>
            {tree.isRoot && <Badge variant="default">成品</Badge>}
            {tree.isSource && !tree.isRoot && (
              <Badge variant="success">源头</Badge>
            )}
            {tree.cycleStop && <Badge variant="warning">↻ 循环</Badge>}
            {tree.isActivation && <Badge variant="warning">激活</Badge>}
            {env && (
              <Badge variant="environment">
                {environmentKindLabel(env.kind)}
              </Badge>
            )}
          </div>
        </div>
      </button>

      {/* 下半区：固定高度 h-7 工艺条 */}
      <div className="flex h-7 shrink-0 items-center border-t border-border/80 bg-[#f5f6f8] px-2">
        {altCount > 1 && !tree.cycleStop ? (
          <Popover.Root open={pickerOpen} onOpenChange={setPickerOpen}>
            <Popover.Trigger asChild>
              <button
                type="button"
                onClick={(e) => e.stopPropagation()}
                title={`切换配方（共 ${altCount} 种）`}
                className="group/picker nodrag nopan flex h-full w-full items-center gap-1.5 text-left text-3xs text-foreground cursor-pointer"
              >
                {building && (
                  <BuildingIcon
                    buildingId={building.id}
                    alt={building.name}
                    className="h-3.5 w-3.5 shrink-0 object-contain"
                  />
                )}
                <span className="min-w-0 flex-1 truncate font-medium">
                  {tree.recipe?.name ?? '选择配方'}
                </span>
                <span className="inline-flex h-5 shrink-0 items-center gap-0.5 rounded-[2px] border border-border bg-card px-1.5 text-3xs font-medium text-muted-foreground transition-colors group-hover/picker:border-foreground/45 group-hover/picker:text-foreground">
                  <span>切换</span>
                  <ChevronDown className="h-3 w-3" />
                </span>
              </button>
            </Popover.Trigger>

            <Popover.Portal>
              <Popover.Content
                side="bottom"
                align="start"
                sideOffset={6}
                onClick={(e) => e.stopPropagation()}
                onEscapeKeyDown={(event) => {
                  event.stopPropagation();
                }}
                className={`${Z_LAYER.DIALOG_POPOVER} aic-popover-in w-80 rounded-[2px] border border-foreground/25 bg-card p-1.5 shadow-lg outline-none`}
              >
                <div className="mb-1 border-b border-border px-1.5 pb-1 text-3xs font-medium text-foreground">
                  选择「{tree.itemName}」配方
                </div>
                <div className="max-h-64 space-y-1 overflow-y-auto">
                  {tree.alternatives.map((alt) => {
                    const selected = alt.id === tree.recipe?.id;
                    const altBldId = alt.buildings[0];
                    const altBld = altBldId
                      ? BUILDING_MAP.get(altBldId)
                      : undefined;
                    return (
                      <button
                        key={alt.id}
                        type="button"
                        onClick={() => {
                          onSelectRecipe(tree.itemId, alt.id);
                          setPickerOpen(false);
                        }}
                        className={`flex w-full flex-col gap-1.5 rounded-[2px] border px-2 py-1.5 text-left transition-colors cursor-pointer ${
                          selected
                            ? 'border-foreground/45 bg-accent'
                            : 'border-transparent hover:border-border hover:bg-secondary/45'
                        }`}
                      >
                        <div className="flex items-center gap-1.5">
                          {altBld && (
                            <BuildingIcon
                              buildingId={altBld.id}
                              alt={altBld.name}
                              className="h-4 w-4 shrink-0 object-contain"
                            />
                          )}
                          <span className="min-w-0 flex-1 truncate text-2xs font-medium text-foreground">
                            {alt.name}
                          </span>
                          <Badge variant="secondary">
                            {recipeKindLabel(alt.kind)}
                          </Badge>
                          {selected && (
                            <Check className="h-3.5 w-3.5 shrink-0 text-foreground" />
                          )}
                        </div>
                        <div className="flex flex-wrap items-center gap-1 text-3xs text-muted-foreground">
                          {alt.inputs.length > 0 ? (
                            alt.inputs.map((inp) => {
                              const inpItem = ITEM_MAP.get(inp.item);
                              return (
                                <span
                                  key={inp.item}
                                  className="inline-flex h-5 items-center gap-1 rounded-[2px] border border-border bg-card px-1.5 text-foreground"
                                >
                                  <img
                                    src={itemIconUrl(inp.item)}
                                    alt=""
                                    className="h-3 w-3 shrink-0 object-contain"
                                  />
                                  <span className="max-w-20 truncate">
                                    {inpItem?.name ?? inp.item}
                                  </span>
                                </span>
                              );
                            })
                          ) : (
                            <Badge variant="success">直接采集</Badge>
                          )}
                          {alt.activation_inputs.map((act) => (
                            <Badge key={act.item} variant="warning">
                              激活·{ITEM_MAP.get(act.item)?.name ?? act.item}
                            </Badge>
                          ))}
                          {alt.environment && (
                            <Badge variant="environment">
                              {environmentKindLabel(alt.environment.kind)}
                            </Badge>
                          )}
                        </div>
                      </button>
                    );
                  })}
                </div>
              </Popover.Content>
            </Popover.Portal>
          </Popover.Root>
        ) : tree.recipe && !tree.cycleStop ? (
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              pushEntity({ kind: 'recipe', id: tree.recipe!.id });
            }}
            title={`查看配方：${tree.recipe.name}`}
            className="nodrag nopan flex h-full w-full items-center gap-1.5 text-left text-3xs text-muted-foreground transition-colors hover:text-foreground cursor-pointer"
          >
            {building && (
              <BuildingIcon
                buildingId={building.id}
                alt={building.name}
                className="h-3.5 w-3.5 shrink-0 object-contain"
              />
            )}
            <span className="truncate">{tree.recipe.name}</span>
          </button>
        ) : (
          <div className="flex w-full items-center gap-1.5 text-3xs text-muted-foreground">
            {building && (
              <BuildingIcon
                buildingId={building.id}
                alt={building.name}
                className="h-3.5 w-3.5 shrink-0 object-contain"
              />
            )}
            <span className="truncate">
              {tree.cycleStop ? '循环依赖' : '基础源头材料'}
            </span>
          </div>
        )}
      </div>
    </div>
  );
}

const NODE_TYPES = { synthesis: SynthesisTreeNodeCard };

interface ItemTreeViewProps {
  rootItemId: string;
  recipeOverrides: Record<string, string>;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
}

function ItemTreeInner({
  rootItemId,
  recipeOverrides,
  onSelectRecipe,
}: ItemTreeViewProps) {
  const { fitView } = useReactFlow();
  const [collapsedIds, setCollapsedIds] = useState<Set<string>>(
    () => new Set(),
  );
  const [hoveredId, setHoveredId] = useState<string | null>(null);

  const layout = useMemo(() => {
    const root = buildItemTree(rootItemId, recipeOverrides, collapsedIds);
    return layoutItemTree(root);
  }, [rootItemId, recipeOverrides, collapsedIds]);

  useEffect(() => {
    const raf = requestAnimationFrame(() => {
      void fitView({ padding: 0.14, duration: 180 });
    });
    return () => cancelAnimationFrame(raf);
  }, [rootItemId, layout.maxDepth, fitView]);

  const highlightSet = useMemo(() => {
    if (!hoveredId) return null;
    const nodeIds = new Set<string>([hoveredId]);
    const edgeIds = new Set<string>();
    const up = [hoveredId];
    while (up.length > 0) {
      const cur = up.shift()!;
      for (const e of layout.edges) {
        if (e.target === cur && !edgeIds.has(e.id)) {
          edgeIds.add(e.id);
          nodeIds.add(e.source);
          up.push(e.source);
        }
      }
    }
    const down = [hoveredId];
    while (down.length > 0) {
      const cur = down.shift()!;
      for (const e of layout.edges) {
        if (e.source === cur && !edgeIds.has(e.id)) {
          edgeIds.add(e.id);
          nodeIds.add(e.target);
          down.push(e.target);
        }
      }
    }
    return { nodeIds, edgeIds };
  }, [hoveredId, layout.edges]);

  const handleToggleCollapse = (nodeId: string) => {
    setCollapsedIds((prev) => {
      const next = new Set(prev);
      if (next.has(nodeId)) next.delete(nodeId);
      else next.add(nodeId);
      return next;
    });
  };

  const rfNodes = useMemo<SynthesisFlowNode[]>(
    () =>
      layout.nodes.map(({ node, x, y }) => ({
        id: node.nodeId,
        type: 'synthesis',
        position: { x, y },
        data: {
          tree: node,
          highlighted: highlightSet
            ? highlightSet.nodeIds.has(node.nodeId)
            : false,
          dimmed: highlightSet ? !highlightSet.nodeIds.has(node.nodeId) : false,
          onSelectRecipe,
          onToggleCollapse: handleToggleCollapse,
        },
      })),
    [layout.nodes, highlightSet, onSelectRecipe],
  );

  const rfEdges = useMemo<Edge[]>(
    () =>
      layout.edges.map((e) => {
        const active = highlightSet ? highlightSet.edgeIds.has(e.id) : false;
        const dimmed = highlightSet ? !active : false;
        const stroke = e.isActivation
          ? '#c26a1b'
          : active
            ? '#374151'
            : '#9aa3b2';
        return {
          id: e.id,
          source: e.source,
          target: e.target,
          type: 'smoothstep',
          animated: active,
          style: {
            stroke,
            strokeWidth: active ? 2 : 1.35,
            strokeDasharray: e.isActivation ? '5 3' : undefined,
            opacity: dimmed ? 0.2 : 0.9,
          },
          markerEnd: {
            type: MarkerType.ArrowClosed,
            color: stroke,
            width: 12,
            height: 12,
          },
        };
      }),
    [layout.edges, highlightSet],
  );

  return (
    <div className="relative h-full w-full bg-[#f8f9fb]">
      <ReactFlow
        nodes={rfNodes}
        edges={rfEdges}
        nodeTypes={NODE_TYPES}
        onNodeMouseEnter={(_, n) => setHoveredId(n.id)}
        onNodeMouseLeave={() => setHoveredId(null)}
        nodesDraggable={false}
        nodesConnectable={false}
        elementsSelectable={false}
        minZoom={0.25}
        maxZoom={1.75}
        style={{ backgroundColor: '#f8f9fb' }}
        proOptions={{ hideAttribution: true }}
      >
        <Background bgColor="#f8f9fb" gap={20} size={1} color="#d4d8e0" />
        <Controls
          showInteractive={false}
          className="!rounded-[2px] !border !border-border !bg-card !shadow-xs"
        />
      </ReactFlow>

      {collapsedIds.size > 0 && (
        <div className="absolute bottom-3 right-3">
          <Button
            size="default"
            variant="outline"
            onClick={() => setCollapsedIds(new Set())}
          >
            <Maximize2 className="h-3.5 w-3.5" />
            <span>展开全部</span>
          </Button>
        </div>
      )}
    </div>
  );
}

export function ItemTreeView(props: ItemTreeViewProps) {
  return (
    <ReactFlowProvider>
      <ItemTreeInner key={props.rootItemId} {...props} />
    </ReactFlowProvider>
  );
}
