/**
 * 2Hz 实时仿真的在途物品与设备异常状态渲染层。
 *
 * 在途物品的显示整体延后一个移动周期：冷却为整周期时位于上一格锚点，冷却为 0 时停在
 * 当前格锚点（直行格即格心）。物品沿中心线行进，转弯格沿圆角转向、整个物品（底托与图标）
 * 朝向跟随切线旋转；
 * 首格从上游设备中心滑出，末格离开后再走完一段离场尾段滑入下游设备中心。
 * 暂停时冻结、倍速时按倍率加快。
 * 传送带物品按缩放 LOD 显示：
 * - 物品底托是切掉四角的小八边形，外沿为黑色与物品基础色叠加的描边；
 * - 近景（缩放 >= 80%）：官方物品图标叠在八边形底托上；
 * - 远景（缩放 < 80%）：只显示同一八边形底托，填充为物品基础色；
 * - 近景底色为 50% 白 + 50% 基础色，描边统一为 50% 黑 + 50% 基础色；
 * - 分流 / 汇流 / 桥接 / 准入四组 1×1 物流组件（传送带与管道两通道）均视为独立设备，
 *   其格内不绘制任何在途物品，也不保留占位。
 * 管道在途物仍以介质色圆形流点表示，并位于高架管道层之下。
 */

import { Assets, Container, Graphics, Sprite, type Texture } from 'pixi.js';
import { itemIconUrl } from '@/domain/catalog';
import { ITEM_MAP } from '@/domain/catalogData';
import {
  directionDelta,
  oppositeDirection,
  type ResolvedBaseLayout,
} from '@/domain/geometry';
import {
  averageSampledColor,
  mixColorWithBlack,
  mixColorWithWhite,
} from '@/domain/itemColor';
import {
  itemCellFlows,
  itemExcludedCells,
} from '@/domain/itemDisplay';
import { CANVAS_PALETTE } from '@/domain/palette';
import { sampleSimElapsedTicks, simFrameBuffer } from '@/domain/simBuffer';
import {
  buildItemCellTrack,
  channelMovePeriodTicks,
  itemCellPhase,
  sampleDepartingCellPose,
  sampleLaggedCellPose,
  type ItemCellTrack,
} from '@/domain/simMotion';
import type { ItemCategory, LayerVisibility } from '@/domain/types';
import type { CellItemFrame } from '@/domain/gameTypes';
import {
  BELT_CORNER_RADIUS,
  CELL_SIZE,
  PIPE_CORNER_RADIUS,
} from '@/engine/layers/primitives';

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

/** 近景底色与描边的混合比例：各 50% 白 / 黑 + 50% 基础色。 */
const ITEM_SURFACE_WHITE_RATIO = 0.5;
const ITEM_BORDER_BLACK_RATIO = 0.5;

/** 管道介质色板（供管道流点与采样未就绪时的兜底使用）。 */
const FLUID_ITEM_COLORS: Record<string, number> = {
  water_clean: 0x38bdf8,
  water_polluted: 0x64748b,
  acid_precipitation: 0xf59e0b,
  xiranite_liquid: 0x10b981,
  xiranite_heavy_liquid: 0x059669,
  xircon_effluent: 0xa78bfa,
  cuprium_solution: 0xef4444,
  cuprium_red_solution: 0xdc2626,
  inergen: 0x67e8f9,
  xiragen: 0x34d399,
  xiragen_heavy: 0x0d9488,
  cuprium_gas: 0xf97316,
  cuprium_red_gas: 0xea580c,
  cuprium_scorched_gas: 0xb91c1c,
  cuprium_bright_gas_clear: 0xfacc15,
  cuprium_bright_gas_turbid: 0xca8a04,
};

/** 固态物品按官方 4 大分类映射的兜底色。 */
const CATEGORY_DOT_COLORS: Record<ItemCategory, number> = {
  natural_resource: 0xd97706,
  industrial_product: 0x3b82f6,
  usable_item: 0x16a34a,
  functional_item: 0xeab308,
};

/** 推导任意物品的兜底色（流体按介质色，固体按官方分类色）。 */
export function resolveItemDotColor(itemId: string): number {
  const fluid = FLUID_ITEM_COLORS[itemId];
  if (fluid !== undefined) return fluid;
  const cat = ITEM_MAP.get(itemId)?.category;
  if (cat) return CATEGORY_DOT_COLORS[cat];
  return CANVAS_PALETTE.signalYellow;
}

type TextureCacheEntry = Texture | 'loading' | 'failed';
const textureCache = new Map<string, TextureCacheEntry>();
let textureRevision = 0;

/** 异步按需预加载物品图标纹理；尚未就绪时返回 `null` 由调用方回退色块。 */
function acquireItemTexture(itemId: string): Texture | null {
  const entry = textureCache.get(itemId);
  if (entry === 'loading' || entry === 'failed') return null;
  if (entry) return entry;

  textureCache.set(itemId, 'loading');
  void Assets.load<Texture>(itemIconUrl(itemId))
    .then((tex) => {
      textureCache.set(itemId, tex);
      textureRevision += 1;
    })
    .catch(() => {
      textureCache.set(itemId, 'failed');
    });
  return null;
}

const sampledItemColors = new Map<string, number>();
const sampledItemFailed = new Set<string>();
const samplingItem = new Set<string>();
let sampleRevision = 0;

/** 将已加载的物品图标压到 32×32 后采样 alpha 加权平均色。 */
function beginItemColorSample(itemId: string): void {
  if (
    sampledItemColors.has(itemId) ||
    sampledItemFailed.has(itemId) ||
    samplingItem.has(itemId) ||
    typeof Image === 'undefined'
  ) {
    return;
  }
  samplingItem.add(itemId);
  const image = new Image();
  image.decoding = 'async';
  image.onload = () => {
    try {
      const size = 32;
      const canvas = document.createElement('canvas');
      canvas.width = size;
      canvas.height = size;
      const ctx = canvas.getContext('2d', { willReadFrequently: true });
      if (!ctx) throw new Error('无法创建采样画布');
      ctx.drawImage(image, 0, 0, size, size);
      const pixels = ctx.getImageData(0, 0, size, size).data;
      const color = averageSampledColor(pixels);
      if (color === null) sampledItemFailed.add(itemId);
      else sampledItemColors.set(itemId, color);
    } catch {
      sampledItemFailed.add(itemId);
    } finally {
      samplingItem.delete(itemId);
      sampleRevision += 1;
    }
  };
  image.onerror = () => {
    samplingItem.delete(itemId);
    sampledItemFailed.add(itemId);
    sampleRevision += 1;
  };
  image.src = itemIconUrl(itemId);
}

/** 取物品图标采样色；尚未完成采样时先回退兜底色并异步启动采样。 */
function itemSampleColor(itemId: string): number {
  const sampled = sampledItemColors.get(itemId);
  if (sampled !== undefined) return sampled;
  beginItemColorSample(itemId);
  return resolveItemDotColor(itemId);
}

/** 取物品八边形底托的远景 / 近景填充色与统一描边色。 */
function itemTileColors(itemId: string): {
  farFill: number;
  nearFill: number;
  border: number;
} {
  const base = itemSampleColor(itemId);
  return {
    farFill: base,
    nearFill: mixColorWithWhite(base, ITEM_SURFACE_WHITE_RATIO),
    border: mixColorWithBlack(base, ITEM_BORDER_BLACK_RATIO),
  };
}

/** 绘制切去四角的小八边形底托（外框尺寸在描边后仍严格等于 ITEM_SIZE）。 */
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

/** 绘制一个在途物品外观所需的字段。 */
interface ItemAppearance {
  itemId: string;
  channel: 'belt' | 'pipe';
  /** 传送带物品在管道专注时的透明度。 */
  alpha: number;
}

/** 单条在途物品在本帧的绘制数据。 */
interface RenderItem extends ItemAppearance {
  cooldown: number;
  /** 当前格中心坐标。 */
  centerX: number;
  centerY: number;
  /** 当前格中心线轨迹；找不到路径方向的异常帧为 `null`，退回格心显示。 */
  track: ItemCellTrack | null;
  /** 上一格中心线轨迹；显示延后一拍时走它的后半段。 */
  previousTrack: ItemCellTrack | null;
  /** 离开路径末格后的虚拟下一格轨迹；仅路径末格有值。 */
  nextTrack: ItemCellTrack | null;
  /** 是否位于路径末格（离开后需要一段离场尾段）。 */
  atPathEnd: boolean;
  /** `通道:x,y` 键，用于判断下一帧是否仍停在同一格。 */
  cellKey: string;
  /** 单格移动周期（拍）。 */
  periodTicks: number;
}

/** 已离开路径末格、仍在走完延后一拍尾段的物品。 */
interface DepartingItem extends ItemAppearance {
  track: ItemCellTrack;
  nextTrack: ItemCellTrack;
  periodTicks: number;
  /** 首次发现其离开时的帧拍号。 */
  startTick: number;
}

/** 在途物品渲染节点：底托与图标共用一个可移动、可整体旋转的容器。 */
interface ItemNode {
  root: Container;
  tile: Graphics;
  icon: Sprite;
}

export interface SimItemsLayerHandle {
  /** 挂载到画布 `rotator` 的在途物品容器（位于传送带之上、地面设备之下）。 */
  container: Container;
  /** 挂载到设备层之上的状态微灯容器。 */
  statusContainer: Container;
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
  /** 销毁图层与内部对象池。 */
  destroy: () => void;
}

/** 创建 2Hz 实时在途物品与设备状态微灯渲染层。 */
export function createSimItemsLayer(): SimItemsLayerHandle {
  const container = new Container();
  const itemContainer = new Container();
  container.addChild(itemContainer);
  const statusContainer = new Container();
  const statusGraphics = new Graphics();
  statusContainer.addChild(statusGraphics);

  const nodes: ItemNode[] = [];
  let renderItems: RenderItem[] = [];
  let departingItems: DepartingItem[] = [];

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
      const dotColor = resolveItemDotColor(item.itemId);
      node.tile
        .circle(0, 0, PIPE_DOT_RADIUS)
        .fill({ color: dotColor, alpha: 0.9 })
        .stroke({ width: PIPE_DOT_BORDER, color: 0xffffff, alpha: 0.9 });
      return;
    }

    const tile = itemTileColors(item.itemId);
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
      const cellKey = `${channel}:${cellItem.x},${cellItem.y}`;
      const periodTicks = channelMovePeriodTicks(channel);
      if (!flow) {
        items.push({
          itemId: cellItem.item_id,
          channel,
          alpha,
          cooldown: 0,
          centerX: (cellItem.x + 0.5) * CELL_SIZE,
          centerY: (cellItem.y + 0.5) * CELL_SIZE,
          track: null,
          previousTrack: null,
          nextTrack: null,
          atPathEnd: false,
          cellKey,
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
      const [outX, outY] = directionDelta(flow.dirOut);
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
      const hasOutgoingPath = flows.has(
        `${channel}:${cellItem.x + outX},${cellItem.y + outY}`,
      );
      // 末格之后补一个朝出料方向的虚拟直行格，供离场尾段滑入下游设备
      const nextTrack = hasOutgoingPath
        ? null
        : buildItemCellTrack(
            cellItem.x + outX,
            cellItem.y + outY,
            oppositeDirection(flow.dirOut),
            flow.dirOut,
            CELL_SIZE,
            radius,
          );
      items.push({
        itemId: cellItem.item_id,
        channel,
        alpha,
        cooldown: cellItem.cooldown,
        centerX: (cellItem.x + 0.5) * CELL_SIZE,
        centerY: (cellItem.y + 0.5) * CELL_SIZE,
        track,
        previousTrack,
        nextTrack,
        atPathEnd: !hasOutgoingPath,
        cellKey,
        periodTicks,
      });
    }
    return items;
  };

  const drawDeviceStatuses = (
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
  ): void => {
    statusGraphics.clear();
    if (!layers.ground || simFrameBuffer.deviceStatuses.length === 0) return;

    const buildingFootprintByPos = new Map<string, [number, number]>();
    for (const b of layout.buildings) {
      buildingFootprintByPos.set(`${b.x},${b.y}`, [b.width, b.height]);
    }

    for (const st of simFrameBuffer.deviceStatuses) {
      if (
        st.status === 'working' ||
        st.status === 'idle' ||
        st.status === 'passive'
      ) {
        continue;
      }
      const fp = buildingFootprintByPos.get(`${st.pos[0]},${st.pos[1]}`);
      const bw = fp ? fp[0] : 1;
      const dx = (st.pos[0] + bw) * CELL_SIZE - 5.5;
      const dy = st.pos[1] * CELL_SIZE + 5.5;
      const lampColor =
        st.status === 'unpowered'
          ? CANVAS_PALETTE.errorRed
          : st.status === 'blocked'
            ? CANVAS_PALETTE.accentOrange
            : 0x64748b;
      statusGraphics
        .circle(dx, dy, 3.6)
        .fill({ color: lampColor })
        .stroke({ width: 1.2, color: 0xffffff });
    }
  };

  /** 找出刚刚离开路径末格的物品，为延后一拍的显示保留一段离场尾段。 */
  const spawnDepartingItems = (tickDelta: number): void => {
    if (tickDelta !== 1) return;
    const currentByCell = new Map<string, CellItemFrame>();
    for (const cellItem of simFrameBuffer.cellItems) {
      currentByCell.set(
        `${cellItem.channel}:${cellItem.x},${cellItem.y}`,
        cellItem,
      );
    }
    for (const previous of renderItems) {
      if (!previous.atPathEnd || !previous.track || !previous.nextTrack) {
        continue;
      }
      const current = currentByCell.get(previous.cellKey);
      // 冷却照常递减说明同一件物品仍停在末格（例如阻塞）；否则它已离开
      const stayed =
        current !== undefined &&
        current.item_id === previous.itemId &&
        current.cooldown === Math.max(0, previous.cooldown - 1);
      if (stayed) continue;
      departingItems.push({
        itemId: previous.itemId,
        channel: previous.channel,
        alpha: previous.alpha,
        track: previous.track,
        nextTrack: previous.nextTrack,
        periodTicks: previous.periodTicks,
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
    const region = layout.baseDef.region;
    const zone = layout.baseDef.zone;
    const shouldRender =
      enabled &&
      simFrameBuffer.active &&
      simFrameBuffer.region === region &&
      simFrameBuffer.zone === zone;

    if (!shouldRender) {
      if (lastEnabled) {
        statusGraphics.clear();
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
      lastTexRev !== textureRevision ||
      lastSampleRev !== sampleRevision;
    const rotatorChanged = Math.abs(lastRotatorRad - rotatorRad) > 1e-4;
    const viewChanged =
      lastRegion !== region ||
      lastZone !== zone ||
      lastLayout !== layout;
    const versionChanged =
      lastEnabled && lastVersion !== version && !viewChanged;

    if (dataChanged || visibilityChanged || focusChanged) {
      if (versionChanged) {
        spawnDepartingItems(simFrameBuffer.tick - lastTick);
      }
      if (viewChanged || visibilityChanged || focusChanged) {
        departingItems = [];
      }
      renderItems = buildRenderItems(layout, layers);
    }
    if (dataChanged || visibilityChanged) {
      drawDeviceStatuses(layout, layers);
    }

    const elapsedTicks = animate ? sampleSimElapsedTicks(nowMs) : 0;

    // 离场尾段：走完末格后半段并滑入下游设备中心后移除
    const departingCountBefore = departingItems.length;
    if (departingItems.length > 0) {
      const tickNow = simFrameBuffer.tick;
      departingItems = departingItems.filter((item) => {
        const progress =
          0.5 +
          ((tickNow - item.startTick) + elapsedTicks) / item.periodTicks;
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
          ((simFrameBuffer.tick - item.startTick) + elapsedTicks) /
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
    lastTexRev = textureRevision;
    lastSampleRev = sampleRevision;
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
    statusContainer,
    sync,
    destroy: () => {
      container.destroy({ children: true });
      statusContainer.destroy({ children: true });
    },
  };
}
