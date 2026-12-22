/**
 * 2Hz 实时仿真的在途物品与离场尾段渲染层。
 *
 * 在途物品显示整体延后一个移动周期：冷却为整周期时位于上一格锚点，冷却为 0 时停在
 * 当前格锚点，沿路径中心线滑行并在转弯格沿圆角切线转向；首格从上游设备中心滑出，
 * 末格离开后走完离场尾段滑入下游设备中心。
 * 传送带物品按缩放 LOD 切换八边形色块与官方物品图标；管道在途物以介质色流点表示。
 */

import { Container, Graphics, Sprite } from 'pixi.js';
import {
  directionDelta,
  oppositeDirection,
  type ResolvedBaseLayout,
} from '@/domain/layout/geometry';
import {
  buildItemCellTrack,
  channelMovePeriodTicks,
  itemCellPhase,
  sampleDepartingCellPose,
  sampleLaggedCellPose,
  type ItemCellTrack,
} from '@/domain/layout/simMotion';
import type { LayerVisibility } from '@/domain/model/viewport';
import { itemCellFlows, itemExcludedCells } from '@/domain/view/itemDisplay';
import { sampleSimElapsedTicks, simFrameBuffer } from '@/engine/simBuffer';
import {
  acquireItemTexture,
  getItemSampleRevision,
  getItemTextureRevision,
  resolveCatalogItemDotColor,
  resolveItemTileColors,
} from './itemTextures';
import {
  BELT_CORNER_RADIUS,
  CELL_SIZE,
  PIPE_CORNER_RADIUS,
} from './primitives';

/** 切换到官方物品图标显示的最小相机缩放比例。 */
export const ICON_LOD_MIN_SCALE = 0.8;

/** 物品显示尺寸近远景一致：八边形外框 10px，小于传送带内带宽 10.6px；图标内嵌 8px。 */
const ITEM_SIZE = 10;
const ITEM_ICON_SIZE = 8;
const ITEM_BORDER_WIDTH = 0.8;
const ITEM_CORNER_CUT = 1.8;
/** 管道专注时传送带物品的透明度。 */
const BELT_ITEM_FOCUS_ALPHA = 0.14;
/** 管道在途流点的半径与描边宽度。 */
const PIPE_DOT_RADIUS = 3.4;
const PIPE_DOT_BORDER = 0.9;

/** 绘制切去四角的小八边形底托（外框尺寸在描边后严格等于 ITEM_SIZE）。 */
function drawItemTile(
  g: Graphics,
  cx: number,
  cy: number,
  fillColor: number,
  borderColor: number,
  alpha = 1,
): void {
  const half = ITEM_SIZE / 2 - ITEM_BORDER_WIDTH / 2;
  const inner = half - ITEM_CORNER_CUT;
  g.poly([
    cx - inner, cy - half,
    cx + inner, cy - half,
    cx + half, cy - inner,
    cx + half, cy + inner,
    cx + inner, cy + half,
    cx - inner, cy + half,
    cx - half, cy + inner,
    cx - half, cy - inner,
  ])
    .fill({ color: fillColor, alpha })
    .stroke({
      width: ITEM_BORDER_WIDTH,
      color: borderColor,
      alpha,
      join: 'miter',
    });
}

interface ItemAppearance {
  itemId: string;
  channel: 'belt' | 'pipe';
  alpha: number;
}

interface RenderItem extends ItemAppearance {
  cooldown: number;
  centerX: number;
  centerY: number;
  track: ItemCellTrack | null;
  previousTrack: ItemCellTrack | null;
  periodTicks: number;
}

interface DepartingItem extends ItemAppearance {
  track: ItemCellTrack;
  nextTrack: ItemCellTrack;
  periodTicks: number;
  startTick: number;
}

interface ItemNode {
  root: Container;
  tile: Graphics;
  icon: Sprite;
}

export interface SimItemsLayerHandle {
  /** 挂载到画布 `rotator` 的在途物品容器（位于传送带之上、地面设备之下）。 */
  container: Container;
  /** 每渲染帧调用；按帧版本、纹理版本、缩放与图层可见性增量重绘，并按冷却插值物品位置。 */
  sync: (
    enabled: boolean,
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
    cameraScale: number,
    rotatorRad: number,
    nowMs: number,
    animate: boolean,
  ) => void;
  /** 销毁图层与内部对象池（重复调用安全）。 */
  destroy: () => void;
}

/** 创建 2Hz 实时在途物品渲染层。 */
export function createSimItemsLayer(): SimItemsLayerHandle {
  const container = new Container();
  const itemContainer = new Container();
  container.addChild(itemContainer);

  const nodes: ItemNode[] = [];
  let renderItems: RenderItem[] = [];
  let departingItems: DepartingItem[] = [];

  let destroyed = false;
  let lastEnabled = false;
  let lastVersion = -1;
  let lastTexRev = -1;
  let lastSampleRev = -1;
  let lastUseIcons = false;
  let lastGround = true;
  let lastPipe = true;
  let lastPipeFocus = false;
  let lastRegion = '';
  let lastZone = '';
  let lastLayout: ResolvedBaseLayout | null = null;
  let lastRotatorRad = 0;
  let lastElapsedTicks = Number.NaN;
  let lastTick = 0;

  const createItemNode = (): ItemNode => {
    const root = new Container();
    const tile = new Graphics();
    const icon = new Sprite();
    icon.anchor.set(0.5);
    icon.width = ITEM_ICON_SIZE;
    icon.height = ITEM_ICON_SIZE;
    icon.visible = false;
    root.addChild(tile, icon);
    itemContainer.addChild(root);
    return { root, tile, icon };
  };

  const drawItemAppearance = (
    node: ItemNode,
    item: ItemAppearance,
    useIcons: boolean,
  ): void => {
    node.tile.clear();
    node.icon.visible = false;

    if (item.channel === 'pipe') {
      const dotColor = resolveCatalogItemDotColor(item.itemId);
      node.tile
        .circle(0, 0, PIPE_DOT_RADIUS)
        .fill({ color: dotColor, alpha: 0.9 })
        .stroke({ width: PIPE_DOT_BORDER, color: 0xffffff, alpha: 0.9 });
      return;
    }

    const tile = resolveItemTileColors(item.itemId);
    const texture = useIcons ? acquireItemTexture(item.itemId) : null;
    drawItemTile(
      node.tile,
      0,
      0,
      texture ? tile.nearFill : tile.farFill,
      tile.border,
      item.alpha,
    );
    if (texture) {
      node.icon.visible = true;
      node.icon.texture = texture;
      node.icon.width = ITEM_ICON_SIZE;
      node.icon.height = ITEM_ICON_SIZE;
      node.icon.alpha = item.alpha;
    }
  };

  const buildRenderItems = (
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
  ): RenderItem[] => {
    const excludedItemCells = itemExcludedCells(layout);
    const flows = itemCellFlows(layout);
    const alpha = layers.pipeFocus ? BELT_ITEM_FOCUS_ALPHA : 1;
    const items: RenderItem[] = [];

    for (const cellItem of simFrameBuffer.cellItems) {
      const isPipe = cellItem.channel === 'pipe';
      if (isPipe && !layers.pipe) continue;
      if (!isPipe && !layers.ground) continue;
      if (excludedItemCells.has(`${cellItem.x},${cellItem.y}`)) continue;

      const flow = flows.get(
        `${cellItem.channel}:${cellItem.x},${cellItem.y}`,
      );
      const channel = cellItem.channel;
      const periodTicks = channelMovePeriodTicks(channel);
      if (!flow) {
        items.push({
          itemId: cellItem.item,
          channel,
          alpha,
          cooldown: 0,
          centerX: (cellItem.x + 0.5) * CELL_SIZE,
          centerY: (cellItem.y + 0.5) * CELL_SIZE,
          track: null,
          previousTrack: null,
          periodTicks,
        });
        continue;
      }

      const radius = isPipe ? PIPE_CORNER_RADIUS : BELT_CORNER_RADIUS;
      const track = buildItemCellTrack(
        cellItem.x,
        cellItem.y,
        flow.dirIn,
        flow.dirOut,
        CELL_SIZE,
        radius,
      );
      const [inX, inY] = directionDelta(flow.dirIn);
      const previousFlow = flows.get(
        `${channel}:${cellItem.x + inX},${cellItem.y + inY}`,
      );
      // 上一格是同一通道路径段时沿用其轨迹；首格则补一个朝来料方向的虚拟直行格
      const previousTrack = previousFlow
        ? buildItemCellTrack(
            cellItem.x + inX,
            cellItem.y + inY,
            previousFlow.dirIn,
            previousFlow.dirOut,
            CELL_SIZE,
            radius,
          )
        : buildItemCellTrack(
            cellItem.x + inX,
            cellItem.y + inY,
            flow.dirIn,
            oppositeDirection(flow.dirIn),
            CELL_SIZE,
            radius,
          );
      items.push({
        itemId: cellItem.item,
        channel,
        alpha,
        cooldown: cellItem.cooldown,
        centerX: (cellItem.x + 0.5) * CELL_SIZE,
        centerY: (cellItem.y + 0.5) * CELL_SIZE,
        track,
        previousTrack,
        periodTicks,
      });
    }
    return items;
  };

  /** 按服务端明确下发的离队事件，为刚离开路径末格的物品生成离场尾段。 */
  const spawnDepartingItems = (
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
    tickDelta: number,
  ): void => {
    if (tickDelta !== 1 || simFrameBuffer.departedItems.length === 0) return;
    const flows = itemCellFlows(layout);
    const alpha = layers.pipeFocus ? BELT_ITEM_FOCUS_ALPHA : 1;
    for (const dep of simFrameBuffer.departedItems) {
      const isPipe = dep.channel === 'pipe';
      if (isPipe && !layers.pipe) continue;
      if (!isPipe && !layers.ground) continue;
      const flow = flows.get(`${dep.channel}:${dep.x},${dep.y}`);
      if (!flow) continue;
      const [outX, outY] = directionDelta(flow.dirOut);
      if (flows.has(`${dep.channel}:${dep.x + outX},${dep.y + outY}`)) {
        continue;
      }
      const radius = isPipe ? PIPE_CORNER_RADIUS : BELT_CORNER_RADIUS;
      const track = buildItemCellTrack(
        dep.x,
        dep.y,
        flow.dirIn,
        flow.dirOut,
        CELL_SIZE,
        radius,
      );
      const nextTrack = buildItemCellTrack(
        dep.x + outX,
        dep.y + outY,
        oppositeDirection(flow.dirOut),
        flow.dirOut,
        CELL_SIZE,
        radius,
      );
      departingItems.push({
        itemId: dep.item,
        channel: dep.channel,
        alpha,
        track,
        nextTrack,
        periodTicks: channelMovePeriodTicks(dep.channel),
        startTick: simFrameBuffer.tick,
      });
    }
  };

  const sync = (
    enabled: boolean,
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
    cameraScale: number,
    rotatorRad: number,
    nowMs: number,
    animate: boolean,
  ) => {
    if (destroyed) return;
    const region = layout.baseDef.region;
    const zone = layout.baseDef.zone;
    const shouldRender =
      enabled &&
      simFrameBuffer.active &&
      simFrameBuffer.region === region &&
      simFrameBuffer.zone === zone;

    if (!shouldRender) {
      if (lastEnabled) {
        for (const node of nodes) node.root.visible = false;
        renderItems = [];
        departingItems = [];
        lastEnabled = false;
        lastVersion = -1;
        lastLayout = null;
        lastElapsedTicks = Number.NaN;
      }
      return;
    }

    const useIcons = cameraScale >= ICON_LOD_MIN_SCALE;
    const version = simFrameBuffer.version;
    const texRev = getItemTextureRevision();
    const sampleRev = getItemSampleRevision();
    const dataChanged =
      !lastEnabled ||
      lastVersion !== version ||
      lastRegion !== region ||
      lastZone !== zone ||
      lastLayout !== layout;
    const visibilityChanged =
      lastGround !== layers.ground || lastPipe !== layers.pipe;
    const focusChanged = lastPipeFocus !== layers.pipeFocus;
    const appearanceChanged =
      dataChanged ||
      visibilityChanged ||
      focusChanged ||
      lastUseIcons !== useIcons ||
      lastTexRev !== texRev ||
      lastSampleRev !== sampleRev;
    const rotatorChanged = Math.abs(lastRotatorRad - rotatorRad) > 1e-4;
    const viewChanged =
      lastRegion !== region ||
      lastZone !== zone ||
      lastLayout !== layout;
    const versionChanged =
      lastEnabled && lastVersion !== version && !viewChanged;

    if (dataChanged || visibilityChanged || focusChanged) {
      if (versionChanged) {
        spawnDepartingItems(layout, layers, simFrameBuffer.tick - lastTick);
      }
      if (viewChanged || visibilityChanged || focusChanged) {
        departingItems = [];
      }
      renderItems = buildRenderItems(layout, layers);
    }

    const elapsedTicks = animate ? sampleSimElapsedTicks(nowMs) : 0;

    // 离场尾段：走完末格后半段并滑入下游设备中心后移除
    const departingCountBefore = departingItems.length;
    if (departingItems.length > 0) {
      const tickNow = simFrameBuffer.tick;
      departingItems = departingItems.filter((item) => {
        const progress =
          0.5 + (tickNow - item.startTick + elapsedTicks) / item.periodTicks;
        return progress <= 1.5;
      });
    }
    const ghostsChanged = departingItems.length !== departingCountBefore;
    const redrawAppearance = appearanceChanged || ghostsChanged;
    const totalItems = renderItems.length + departingItems.length;

    for (let i = 0; i < totalItems; i += 1) {
      const appearance =
        i < renderItems.length
          ? renderItems[i]
          : departingItems[i - renderItems.length];
      let node = nodes[i];
      if (!node) {
        node = createItemNode();
        nodes.push(node);
        drawItemAppearance(node, appearance, useIcons);
      } else if (redrawAppearance) {
        drawItemAppearance(node, appearance, useIcons);
      }
      node.root.visible = true;
    }
    for (let i = totalItems; i < nodes.length; i += 1) {
      nodes[i].root.visible = false;
    }

    if (
      redrawAppearance ||
      elapsedTicks !== lastElapsedTicks ||
      rotatorChanged
    ) {
      for (let i = 0; i < renderItems.length; i += 1) {
        const item = renderItems[i];
        const node = nodes[i];
        if (item.track && item.previousTrack) {
          const phase = itemCellPhase(
            item.cooldown,
            item.periodTicks,
            elapsedTicks,
          );
          const pose = sampleLaggedCellPose(
            item.track,
            item.previousTrack,
            phase,
          );
          node.root.position.set(pose.x, pose.y);
          node.root.rotation = pose.angle - rotatorRad;
        } else {
          node.root.position.set(item.centerX, item.centerY);
          node.root.rotation = -rotatorRad;
        }
      }
      for (let i = 0; i < departingItems.length; i += 1) {
        const item = departingItems[i];
        const progress =
          0.5 +
          (simFrameBuffer.tick - item.startTick + elapsedTicks) /
            item.periodTicks;
        const pose = sampleDepartingCellPose(
          item.track,
          item.nextTrack,
          progress,
        );
        const node = nodes[renderItems.length + i];
        node.root.position.set(pose.x, pose.y);
        node.root.rotation = pose.angle - rotatorRad;
      }
      lastElapsedTicks = elapsedTicks;
    }

    lastEnabled = true;
    lastVersion = version;
    lastTexRev = texRev;
    lastSampleRev = sampleRev;
    lastUseIcons = useIcons;
    lastGround = layers.ground;
    lastPipe = layers.pipe;
    lastPipeFocus = layers.pipeFocus;
    lastRegion = region;
    lastZone = zone;
    lastLayout = layout;
    lastRotatorRad = rotatorRad;
    lastTick = simFrameBuffer.tick;
  };

  return {
    container,
    sync,
    destroy: () => {
      if (destroyed) return;
      destroyed = true;
      if (!container.destroyed) {
        container.destroy({ children: true });
      }
    },
  };
}
