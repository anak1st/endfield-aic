/**
 * 物品横向合成树（纯无环、无数字、带配方选择）的领域构建与同步 LR Tidy Tree 布局。
 *
 * 约定：
 * - 严格展开为纯树（不跨分支合并共享原料，消除跨层交叉连线）；
 * - 遇到祖先回环或自返料（如种植↔采种、衡阵列返料）时在叶节点截断并标注 `cycleStop`；
 * - 同步 O(N) 计算精确坐标（根节点居最右列，原料逐层向左，父节点垂直严格居中于子节点），
 *   零外部图布局依赖。
 */

import { ITEM_MAP, RECIPE_INDEX } from '@/domain/catalogData';
import type { RecipeDef } from '@/domain/types';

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

/** 获取指定物品全部合法的正向产出配方（过滤废料处理、发电、环境维持及净产非正逆向配方）。 */
export function candidateRecipesForItem(itemId: string): RecipeDef[] {
  const raw = RECIPE_INDEX.producing.get(itemId) ?? [];
  return raw.filter((r) => {
    if (r.kind === 'disposal') return false;
    if (
      typeof r.kind === 'object' &&
      ('power_generation' in r.kind || 'environment_maintenance' in r.kind)
    ) {
      return false;
    }
    const outAmt = r.outputs
      .filter((o) => o.item === itemId)
      .reduce((s, o) => s + o.amount, 0);
    const inAmt = r.inputs
      .filter((i) => i.item === itemId)
      .reduce((s, i) => s + i.amount, 0);
    if (r.kind === 'crafting' && outAmt <= inAmt) return false;
    return true;
  });
}

/** 选取默认主路线（优先采矿/抽液/集气，其次前向主线，排除逆向液气转化与冷门碳源）。 */
function pickDefaultRecipe(
  candidates: RecipeDef[],
  overrideRecipeId?: string,
): RecipeDef | null {
  if (candidates.length === 0) return null;
  if (overrideRecipeId) {
    const hit = candidates.find((r) => r.id === overrideRecipeId);
    if (hit) return hit;
  }
  const extraction = candidates.find((r) => r.kind === 'extraction');
  if (extraction) return extraction;
  const forward = candidates.find(
    (r) =>
      !r.buildings.includes('transmuting_unit_fluid_gas') &&
      !r.id.startsWith('refine_carbon_from_buckflower') &&
      !r.id.startsWith('refine_carbon_from_citrome') &&
      !r.id.startsWith('refine_carbon_from_yazhen'),
  );
  return forward ?? candidates[0] ?? null;
}

function matterShortLabel(itemId: string): '固' | '液' | '气' {
  const form = ITEM_MAP.get(itemId)?.form;
  if (form === 'liquid') return '液';
  if (form === 'gas') return '气';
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
    const chosen =
      cycleStop || depth >= 12
        ? null
        : pickDefaultRecipe(alternatives, recipeOverrides[itemId]);
    const isExtractionNoInput =
      chosen?.kind === 'extraction' &&
      chosen.inputs.length === 0 &&
      chosen.activation_inputs.length === 0;
    const isSource = !cycleStop && (!chosen || isExtractionNoInput);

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
      isRoot: depth === 0,
      isSource,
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

/** 同步计算左→右（上游原料在左，目标成品在右）Tidy Tree 精确坐标。 */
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
    const x = (maxDepth - node.depth) * colStep;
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

  place(root);

  return {
    nodes: positionedNodes,
    edges: positionedEdges,
    maxDepth,
    totalNodes: positionedNodes.length,
  };
}
