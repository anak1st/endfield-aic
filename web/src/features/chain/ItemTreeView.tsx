/**
 * 物品横向合成树画布：展示上游合成关系，支持折叠分支与切换节点配方。
 *
 * 画布固定浅色背景以免受系统深色模式影响；节点坐标由 `layoutItemTree` 同步计算，
 * 从左到右展开，目标成品位于最右侧。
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
import {
  ArrowUpRight,
  Check,
  ChevronDown,
  Maximize2,
  Minus,
  Plus,
} from 'lucide-react';
import { Popover } from 'radix-ui';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import { BUILDING_MAP, ITEM_MAP } from '@/domain/catalog/data';
import {
  type ItemTreeNode,
  TREE_NODE_HEIGHT,
  TREE_NODE_WIDTH,
  buildItemTree,
  computeDefaultTreeViewport,
  layoutItemTree,
} from '@/domain/production/itemTree';
import { environmentKindLabel, recipeKindLabel } from '@/domain/production/recipes';
import { ASSET_STAGE_STYLE } from '@/ui/AssetImage';
import { pushEntity } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { ScrollArea } from '@/ui/ScrollArea';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';

interface TreeNodePayload extends Record<string, unknown> {
  tree: ItemTreeNode;
  dimmed: boolean;
  highlighted: boolean;
  pickerOpen: boolean;
  portalContainer: HTMLElement | null;
  onPickerOpenChange: (open: boolean) => void;
  onOpenItem: (itemId: string) => void;
  onOpenRecipe: (recipeId: string) => void;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleCollapse: (nodeId: string) => void;
}

type SynthesisFlowNode = Node<TreeNodePayload, 'synthesis'>;

function SynthesisTreeNodeCard({ data }: NodeProps<SynthesisFlowNode>) {
  const {
    tree,
    dimmed,
    highlighted,
    pickerOpen,
    portalContainer,
    onPickerOpenChange,
    onOpenItem,
    onOpenRecipe,
    onSelectRecipe,
    onToggleCollapse,
  } = data;

  const buildingId = tree.recipe?.buildings[0];
  const building = buildingId ? BUILDING_MAP.get(buildingId) : undefined;
  const env = tree.recipe?.environment;
  const altCount = tree.alternatives.length;
  const canToggleUpstream = tree.children.length > 0 || tree.collapsed;
  const hasRecipe = Boolean(tree.recipe && !tree.cycleStop);

  return (
    <div
      style={{ width: TREE_NODE_WIDTH, height: TREE_NODE_HEIGHT }}
      className={`relative flex flex-col justify-between rounded-[2px] border bg-card transition-opacity select-none ${
        tree.isRoot
          ? 'border-foreground/55 shadow-[0_2px_8px_rgba(20,22,25,0.08)]'
          : highlighted || pickerOpen
            ? 'border-foreground/65 shadow-[0_1px_3px_rgba(20,22,25,0.06)]'
            : 'border-border shadow-[0_1px_2px_rgba(20,22,25,0.03)] hover:border-foreground/45'
      } ${dimmed && !pickerOpen ? 'opacity-30' : 'opacity-100'}`}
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

      {/* 上半区：仅图标与物品名称为点击热区，点击打开物品详情；空白与徽章区域留给画布拖拽 */}
      <div className="flex min-h-0 flex-1 items-center gap-2.5 px-2.5 pt-2 pb-1.5">
        <button
          type="button"
          title={`查看物品：${tree.itemName}`}
          onClick={(e) => {
            e.stopPropagation();
            onOpenItem(tree.itemId);
          }}
          style={ASSET_STAGE_STYLE}
          className="nodrag nopan grid h-10 w-10 shrink-0 place-items-center rounded-[2px] border border-transparent transition-colors hover:border-foreground/35 cursor-pointer"
        >
          <img
            src={itemIconUrl(tree.itemId)}
            alt={tree.itemName}
            className="h-7 w-7 object-contain"
            draggable={false}
          />
        </button>
        <div className="min-w-0 flex-1">
          <button
            type="button"
            title={`查看物品：${tree.itemName}`}
            onClick={(e) => {
              e.stopPropagation();
              onOpenItem(tree.itemId);
            }}
            className="nodrag nopan block max-w-full truncate text-left text-xs font-semibold text-foreground hover:underline cursor-pointer"
          >
            {tree.itemName}
          </button>
          <div className="mt-1 flex flex-wrap items-center gap-1">
            <Badge variant="secondary">{tree.matterLabel}</Badge>
            {tree.isRoot && <Badge variant="default">成品</Badge>}
            {tree.isSource && !tree.isRoot && (
              <Badge variant="success">源头</Badge>
            )}
            {tree.isByproductSource && <Badge variant="secondary">副产</Badge>}
            {tree.cycleStop && <Badge variant="warning">↻ 循环</Badge>}
            {tree.isActivation && <Badge variant="warning">激活</Badge>}
            {env && (
              <Badge variant="environment">
                {environmentKindLabel(env.kind)}
              </Badge>
            )}
          </div>
        </div>
      </div>

      {/* 下半区：左侧点击配方名查看配方详情，多配方时右侧独立按钮负责切换 */}
      <div className="flex h-7 shrink-0 items-center gap-1.5 border-t border-border/80 bg-[#f5f6f8] px-2">
        {hasRecipe && tree.recipe ? (
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onOpenRecipe(tree.recipe!.id);
            }}
            title={`查看配方：${tree.recipe.name}`}
            className="nodrag nopan inline-flex h-full min-w-0 max-w-full items-center gap-1.5 text-left text-3xs text-foreground hover:underline cursor-pointer"
          >
            {building && (
              <BuildingIcon
                buildingId={building.id}
                alt={building.name}
                className="h-3.5 w-3.5 shrink-0 object-contain"
              />
            )}
            <span className="truncate font-medium">{tree.recipe.name}</span>
          </button>
        ) : (
          <div className="flex min-w-0 flex-1 items-center gap-1.5 text-3xs text-muted-foreground">
            {building && (
              <BuildingIcon
                buildingId={building.id}
                alt={building.name}
                className="h-3.5 w-3.5 shrink-0 object-contain"
              />
            )}
            <span className="truncate">
              {tree.cycleStop
                ? '循环依赖'
                : tree.isByproductSource
                  ? '副产来源'
                  : '基础源头材料'}
            </span>
          </div>
        )}

        {!tree.cycleStop &&
          (altCount > 1 || (tree.isByproductSource && altCount > 0)) && (
            <Popover.Root
              modal={false}
              open={pickerOpen}
              onOpenChange={onPickerOpenChange}
            >
              <Popover.Trigger asChild>
                <button
                  type="button"
                  onClick={(e) => e.stopPropagation()}
                  title={`切换配方（共 ${altCount} 种）`}
                  className={`nodrag nopan ml-auto inline-flex h-5 shrink-0 items-center gap-0.5 rounded-[2px] border px-1.5 text-3xs font-medium text-foreground transition-colors cursor-pointer ${
                    pickerOpen
                      ? 'border-foreground/55 bg-accent'
                      : 'border-border bg-card hover:border-foreground/45 hover:bg-accent'
                  }`}
                >
                  <span>切换</span>
                  <ChevronDown className="h-3 w-3" />
                </button>
              </Popover.Trigger>

              <Popover.Portal container={portalContainer ?? undefined}>
                <Popover.Content
                  side="bottom"
                  align="end"
                  sideOffset={6}
                  onClick={(e) => e.stopPropagation()}
                  onOpenAutoFocus={(event) => event.preventDefault()}
                  onCloseAutoFocus={(event) => event.preventDefault()}
                  onEscapeKeyDown={(event) => {
                    event.stopPropagation();
                    onPickerOpenChange(false);
                  }}
                  className={`${Z_LAYER.DIALOG_POPOVER} aic-popover-in w-80 rounded-[2px] border border-foreground/25 bg-card p-1.5 shadow-lg outline-none`}
                >
                  <div className="mb-1 border-b border-border px-1.5 pb-1 text-3xs font-medium text-foreground">
                    选择「{tree.itemName}」配方
                  </div>
                  <ScrollArea viewportClassName="max-h-64 [&>div]:!block">
                    <div className="space-y-1">
                    {tree.alternatives.map((alt) => {
                      const selected = alt.id === tree.recipe?.id;
                      const altBldId = alt.buildings[0];
                      const altBld = altBldId
                        ? BUILDING_MAP.get(altBldId)
                        : undefined;
                      return (
                        <div
                          key={alt.id}
                          className={`flex items-start gap-1 rounded-[2px] border transition-colors ${
                            selected
                              ? 'border-foreground/45 bg-accent'
                              : 'border-transparent hover:border-border hover:bg-secondary/45'
                          }`}
                        >
                          <button
                            type="button"
                            onClick={() => {
                              onSelectRecipe(tree.itemId, alt.id);
                              onPickerOpenChange(false);
                            }}
                            className="flex min-w-0 flex-1 flex-col gap-1.5 px-2 py-1.5 text-left cursor-pointer"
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
                          <button
                            type="button"
                            title={`查看配方详情：${alt.name}`}
                            aria-label={`查看配方详情：${alt.name}`}
                            onClick={() => onOpenRecipe(alt.id)}
                            className="mr-1 mt-1 inline-flex h-6 w-6 shrink-0 items-center justify-center rounded-[2px] text-muted-foreground transition-colors hover:bg-card hover:text-foreground cursor-pointer"
                          >
                            <ArrowUpRight className="h-3.5 w-3.5" />
                          </button>
                        </div>
                      );
                    })}
                    </div>
                  </ScrollArea>
                </Popover.Content>
              </Popover.Portal>
            </Popover.Root>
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
  const { setViewport } = useReactFlow();
  const containerRef = useRef<HTMLDivElement | null>(null);
  const initializedRootRef = useRef<string | null>(null);
  const [portalContainer, setPortalContainer] = useState<HTMLElement | null>(
    null,
  );
  const [collapsedIds, setCollapsedIds] = useState<Set<string>>(
    () => new Set(),
  );
  const [hoveredId, setHoveredId] = useState<string | null>(null);
  const [openPickerNodeId, setOpenPickerNodeId] = useState<string | null>(null);

  useEffect(() => {
    setPortalContainer(containerRef.current);
  }, []);

  const layout = useMemo(() => {
    const root = buildItemTree(rootItemId, recipeOverrides, collapsedIds);
    return layoutItemTree(root);
  }, [rootItemId, recipeOverrides, collapsedIds]);

  // 首次打开或切换目标物品时固定以 100% 显示，长树将重点产物对齐右侧边缘
  useEffect(() => {
    if (initializedRootRef.current === rootItemId) return;
    const raf = requestAnimationFrame(() => {
      const container = containerRef.current;
      if (!container) return;
      const viewport = computeDefaultTreeViewport(
        layout,
        container.clientWidth,
        container.clientHeight,
      );
      void setViewport(viewport, { duration: 0 });
      initializedRootRef.current = rootItemId;
    });
    return () => cancelAnimationFrame(raf);
  }, [rootItemId, layout, setViewport]);

  const handleOpenItem = useCallback((itemId: string) => {
    setOpenPickerNodeId(null);
    pushEntity({ kind: 'item', id: itemId });
  }, []);

  const handleOpenRecipe = useCallback((recipeId: string) => {
    setOpenPickerNodeId(null);
    pushEntity({ kind: 'recipe', id: recipeId });
  }, []);

  const handleSelectRecipe = useCallback(
    (itemId: string, recipeId: string) => {
      setOpenPickerNodeId(null);
      setHoveredId(null);
      onSelectRecipe(itemId, recipeId);
    },
    [onSelectRecipe],
  );

  const highlightSet = useMemo(() => {
    // 切换弹层展开期间暂停链条置灰，避免其他节点看起来不可点击
    if (!hoveredId || openPickerNodeId) return null;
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
  }, [hoveredId, openPickerNodeId, layout.edges]);

  const handleToggleCollapse = useCallback((nodeId: string) => {
    setOpenPickerNodeId(null);
    setCollapsedIds((prev) => {
      const next = new Set(prev);
      if (next.has(nodeId)) next.delete(nodeId);
      else next.add(nodeId);
      return next;
    });
  }, []);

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
          pickerOpen: openPickerNodeId === node.nodeId,
          portalContainer,
          onPickerOpenChange: (nextOpen) => {
            setOpenPickerNodeId(nextOpen ? node.nodeId : null);
          },
          onOpenItem: handleOpenItem,
          onOpenRecipe: handleOpenRecipe,
          onSelectRecipe: handleSelectRecipe,
          onToggleCollapse: handleToggleCollapse,
        },
      })),
    [
      layout.nodes,
      highlightSet,
      openPickerNodeId,
      portalContainer,
      handleOpenItem,
      handleOpenRecipe,
      handleSelectRecipe,
      handleToggleCollapse,
    ],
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
    <div ref={containerRef} className="relative h-full w-full bg-[#f8f9fb]">
      <ReactFlow
        nodes={rfNodes}
        edges={rfEdges}
        nodeTypes={NODE_TYPES}
        onNodeMouseEnter={(_, n) => setHoveredId(n.id)}
        onNodeMouseLeave={() => setHoveredId(null)}
        onPaneClick={() => setOpenPickerNodeId(null)}
        onMoveStart={() => setOpenPickerNodeId(null)}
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
