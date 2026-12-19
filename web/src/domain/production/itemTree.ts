/**
 * 物品横向合成树（纯无环、无数字、带配方选择）的领域构建与同步 LR Tidy Tree 布局。
 *
 * 约定：
 * - 严格展开为纯树（不跨分支合并共享原料，消除跨层交叉连线）；
 * - 遇到祖先回环或自返料（如种植↔采种、衡阵列返料）时在叶节点截断并标注 `cycleStop`；
 * - 同步 O(N) 计算精确坐标（根节点居最右列，原料逐层向左，父节点垂直严格居中于子节点），
 *   零外部图布局依赖。
 */

import {
  DEFAULT_PRIORITY_MAP,
  ITEM_MAP,
  RECIPE_INDEX,
} from '@/domain/catalog/data';
import {
  recipeExpectedOutputAmount,
  recipeHasPrimaryOutput,
} from '@/domain/production/recipes';
import type { RecipeDef } from '@/domain/model/catalog';

export const TREE_NODE_WIDTH = 244;
export const TREE_NODE_HEIGHT = 94;
const COL_GAP = 64;
const ROW_GAP = 16;

export interface ItemTreeNode {
  /** 树内唯一结构路径 ID（如 `root`、`root.0`、`root.0.1`）。 */
  nodeId: string;
  itemId: string;
  itemName: string;
  matterLabel: '固' | '液' | '气';
  depth: number;
  isRoot: boolean;
  isSource: boolean;
  /** 纯副产来源叶节点（如污水，无独立主产线，未手动覆写时不反向展开无关主线）。 */
  isByproductSource: boolean;
  cycleStop: boolean;
  isActivation: boolean;
  recipe: RecipeDef | null;
  alternatives: RecipeDef[];
  collapsed: boolean;
  /** 折叠时被收起的上游后代节点总数（展开态为 0）。 */
  hiddenDescendants: number;
  children: ItemTreeNode[];
}

export interface PositionedTreeNode {
  node: ItemTreeNode;
  x: number;
  y: number;
}

export interface PositionedTreeEdge {
  id: string;
  /** 上游原料节点 ID（左侧 source）。 */
  source: string;
  /** 下游产物节点 ID（右侧 target）。 */
  target: string;
  isActivation: boolean;
}

export interface ItemTreeLayoutResult {
  nodes: PositionedTreeNode[];
  edges: PositionedTreeEdge[];
  maxDepth: number;
  totalNodes: number;
}

export interface TreeViewport {
  x: number;
  y: number;
  zoom: number;
}

/** 100% 默认视口距画布边缘的安全留白（px）。 */
const DEFAULT_VIEWPORT_EDGE_PADDING = 36;

/**
 * 计算合成树默认 100% 缩放时的初始视口：
 * - 树宽不超过视口时水平居中，超过时将右侧重点产物紧贴右边缘留白对齐；
 * - 树高不超过视口时垂直居中，超过时以重点产物垂直居中。
 */
export function computeDefaultTreeViewport(
  layout: ItemTreeLayoutResult,
  viewportWidth: number,
  viewportHeight: number,
  edgePadding = DEFAULT_VIEWPORT_EDGE_PADDING,
): TreeViewport {
  if (layout.nodes.length === 0 || viewportWidth <= 0 || viewportHeight <= 0) {
    return { x: edgePadding, y: edgePadding, zoom: 1 };
  }

  let minX = Number.POSITIVE_INFINITY;
  let maxX = Number.NEGATIVE_INFINITY;
  let minY = Number.POSITIVE_INFINITY;
  let maxY = Number.NEGATIVE_INFINITY;
  let rootNode = layout.nodes[layout.nodes.length - 1]!;

  for (const item of layout.nodes) {
    if (item.x < minX) minX = item.x;
    if (item.x + TREE_NODE_WIDTH > maxX) maxX = item.x + TREE_NODE_WIDTH;
    if (item.y < minY) minY = item.y;
    if (item.y + TREE_NODE_HEIGHT > maxY) maxY = item.y + TREE_NODE_HEIGHT;
    if (item.node.isRoot) rootNode = item;
  }

  const treeWidth = maxX - minX;
  const treeHeight = maxY - minY;

  const x =
    treeWidth + edgePadding * 2 <= viewportWidth
      ? (viewportWidth - treeWidth) / 2 - minX
      : viewportWidth - edgePadding - (rootNode.x + TREE_NODE_WIDTH);

  const y =
    treeHeight + edgePadding * 2 <= viewportHeight
      ? (viewportHeight - treeHeight) / 2 - minY
      : viewportHeight / 2 - (rootNode.y + TREE_NODE_HEIGHT / 2);

  return { x, y, zoom: 1 };
}

/**
 * 获取指定物品全部合法的正向产出配方（过滤废料处理、发电、环境维持及净产非正返料配方）。
 *
 * 排序与后端 `DEFAULT_PRIORITIES` 保持一致：声明在默认优先级中的配方按优先级排在前列，
 * 其余非常规/逆向备选配方紧随其后。
 */
export function candidateRecipesForItem(itemId: string): RecipeDef[] {
  const raw = RECIPE_INDEX.producing.get(itemId) ?? [];
  const filtered = raw.filter((r) => {
    if (r.kind === 'disposal' || r.kind === 'formation_maintenance') return false;
    if (
      typeof r.kind === 'object' &&
      ('power_generation' in r.kind || 'environment_maintenance' in r.kind)
    ) {
      return false;
    }
    const outAmt = recipeExpectedOutputAmount(r, itemId);
    const inAmt = r.inputs
      .filter((i) => i.item === itemId)
      .reduce((s, i) => s + i.amount, 0);
    if (outAmt <= inAmt) return false;
    return true;
  });

  const priorityOrder = DEFAULT_PRIORITY_MAP.get(itemId);
  if (!priorityOrder || filtered.length <= 1) {
    return filtered;
  }

  const rank = new Map(priorityOrder.map((rid, idx) => [rid, idx]));
  return [...filtered].sort((a, b) => {
    const ra = rank.get(a.id);
    const rb = rank.get(b.id);
    if (ra !== undefined && rb !== undefined) return ra - rb;
    if (ra !== undefined) return -1;
    if (rb !== undefined) return 1;
    return 0;
  });
}

/**
 * 判断物品是否为纯副产物：未声明在默认优先级中，且所有产出配方均仅将其作为次级副产输出。
 */
function isByproductOnlyItem(itemId: string): boolean {
  if (DEFAULT_PRIORITY_MAP.has(itemId)) return false;
  const candidates = candidateRecipesForItem(itemId);
  if (candidates.length === 0) return false;
  return candidates.every((r) => !recipeHasPrimaryOutput(r, itemId));
}

/**
 * 判断某条配方是否属于单树视角下的“自副产回收”配方：
 * 其输入消耗了一个纯副产物，而该纯副产物的所有来源配方本身都会产出当前目标物品。
 */
function isSelfByproductRecycleRecipe(
  itemId: string,
  recipe: RecipeDef,
): boolean {
  return recipe.inputs.some((inp) => {
    if (!isByproductOnlyItem(inp.item)) return false;
    const producers = candidateRecipesForItem(inp.item);
    return (
      producers.length > 0 &&
      producers.every((p) => recipeExpectedOutputAmount(p, itemId) > 0)
    );
  });
}

/**
 * 选取合成树节点的默认配方：
 * 1. 有用户手动覆写时直接命中；
 * 2. 非根节点的纯副产物（如污水）默认保持叶节点，不倒推无关主产线；
 * 3. 按 `DEFAULT_PRIORITIES` 顺序选取，跳过单树下会造成倒挂的自副产回收配方；
 * 4. 未在优先级表中声明的常规物品按候选首位选取。
 */
function pickDefaultRecipe(
  itemId: string,
  candidates: RecipeDef[],
  isRoot: boolean,
  overrideRecipeId?: string,
): RecipeDef | null {
  if (candidates.length === 0) return null;
  if (overrideRecipeId) {
    const hit = candidates.find((r) => r.id === overrideRecipeId);
    if (hit) return hit;
  }
  if (!isRoot && isByproductOnlyItem(itemId)) {
    return null;
  }
  const priorityOrder = DEFAULT_PRIORITY_MAP.get(itemId);
  if (priorityOrder) {
    for (const rid of priorityOrder) {
      const hit = candidates.find((r) => r.id === rid);
      if (hit && !isSelfByproductRecycleRecipe(itemId, hit)) {
        return hit;
      }
    }
    for (const rid of priorityOrder) {
      const hit = candidates.find((r) => r.id === rid);
      if (hit) return hit;
    }
  }
  return candidates[0] ?? null;
}

function matterShortLabel(itemId: string): '固' | '液' | '气' {
  const matter = ITEM_MAP.get(itemId)?.matter;
  if (matter === 'liquid') return '液';
  if (matter === 'gas') return '气';
  return '固';
}

function countAllDescendants(node: ItemTreeNode): number {
  let sum = 0;
  for (const child of node.children) {
    sum += 1 + countAllDescendants(child);
  }
  return sum;
}

/** 递归构建无环物品合成树（支持按物品 ID 覆盖所选配方及按节点 ID 折叠子树）。 */
export function buildItemTree(
  rootItemId: string,
  recipeOverrides: Record<string, string> = {},
  collapsedNodeIds: ReadonlySet<string> = new Set(),
): ItemTreeNode {
  function buildNode(
    itemId: string,
    nodeId: string,
    depth: number,
    ancestors: Set<string>,
    isActivation: boolean,
  ): ItemTreeNode {
    const item = ITEM_MAP.get(itemId);
    const alternatives = candidateRecipesForItem(itemId);
    const cycleStop = ancestors.has(itemId);
    const isRoot = depth === 0;
    const chosen =
      cycleStop || depth >= 12
        ? null
        : pickDefaultRecipe(
            itemId,
            alternatives,
            isRoot,
            recipeOverrides[itemId],
          );
    const isByproductSource =
      !cycleStop && !chosen && !isRoot && isByproductOnlyItem(itemId);
    const isExtractionNoInput =
      chosen?.kind === 'extraction' &&
      chosen.inputs.length === 0 &&
      chosen.activation_inputs.length === 0;
    const isSource =
      !cycleStop && !isByproductSource && (!chosen || isExtractionNoInput);

    const children: ItemTreeNode[] = [];
    if (chosen && !isSource && !cycleStop) {
      const nextAncestors = new Set(ancestors);
      nextAncestors.add(itemId);

      const seenInput = new Set<string>();
      let childIdx = 0;
      for (const inp of chosen.inputs) {
        if (seenInput.has(inp.item)) continue;
        seenInput.add(inp.item);
        children.push(
          buildNode(
            inp.item,
            `${nodeId}.${childIdx++}`,
            depth + 1,
            nextAncestors,
            false,
          ),
        );
      }
      for (const act of chosen.activation_inputs) {
        if (seenInput.has(act.item)) continue;
        seenInput.add(act.item);
        children.push(
          buildNode(
            act.item,
            `${nodeId}.${childIdx++}`,
            depth + 1,
            nextAncestors,
            true,
          ),
        );
      }
    }

    const collapsed = children.length > 0 && collapsedNodeIds.has(nodeId);
    const hiddenDescendants = collapsed
      ? children.reduce((acc, c) => acc + 1 + countAllDescendants(c), 0)
      : 0;

    return {
      nodeId,
      itemId,
      itemName: item?.name ?? itemId,
      matterLabel: matterShortLabel(itemId),
      depth,
      isRoot,
      isSource,
      isByproductSource,
      cycleStop,
      isActivation,
      recipe: chosen,
      alternatives,
      collapsed,
      hiddenDescendants,
      children: collapsed ? [] : children,
    };
  }

  return buildNode(rootItemId, 'root', 0, new Set(), false);
}

/**
 * 同步计算左→右（上游原料在左，目标成品在右）Tidy Tree 精确坐标。
 *
 * 坐标原点 `(0, 0)` 固定锚定在最终产物（根节点）处：
 * - 任意节点的横坐标为 `-depth * colStep`，不随最大深度变化而漂移；
 * - 全部节点纵坐标按根节点居中归零，切换配方或折叠分支时最终产物保持原位不动。
 */
export function layoutItemTree(root: ItemTreeNode): ItemTreeLayoutResult {
  let maxDepth = 0;
  function measureDepth(node: ItemTreeNode): void {
    if (node.depth > maxDepth) maxDepth = node.depth;
    for (const child of node.children) {
      measureDepth(child);
    }
  }
  measureDepth(root);

  const colStep = TREE_NODE_WIDTH + COL_GAP;
  const rowStep = TREE_NODE_HEIGHT + ROW_GAP;
  const positionedNodes: PositionedTreeNode[] = [];
  const positionedEdges: PositionedTreeEdge[] = [];
  let nextLeafIndex = 0;

  function place(node: ItemTreeNode): number {
    const x = node.depth === 0 ? 0 : -node.depth * colStep;
    let y: number;

    if (node.children.length === 0) {
      y = nextLeafIndex * rowStep;
      nextLeafIndex += 1;
    } else {
      const childYs = node.children.map((child) => {
        const cy = place(child);
        positionedEdges.push({
          id: `${child.nodeId}->${node.nodeId}`,
          source: child.nodeId,
          target: node.nodeId,
          isActivation: child.isActivation,
        });
        return cy;
      });
      y = (childYs[0]! + childYs[childYs.length - 1]!) / 2;
    }

    positionedNodes.push({ node, x, y });
    return y;
  }

  const rootY = place(root);
  if (rootY !== 0) {
    for (const item of positionedNodes) {
      item.y -= rootY;
    }
  }

  return {
    nodes: positionedNodes,
    edges: positionedEdges,
    maxDepth,
    totalNodes: positionedNodes.length,
  };
}
