/**
 * 2Hz 实时仿真动态渲染层（传送带 / 管道在途物品与设备异常状态微灯）。
 *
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
import type { ResolvedBaseLayout } from '@/domain/geometry';
import {
  averageSampledColor,
  mixColorWithBlack,
  mixColorWithWhite,
} from '@/domain/itemColor';
import { itemExcludedCells } from '@/domain/itemDisplay';
import { CANVAS_PALETTE } from '@/domain/palette';
import { simFrameBuffer } from '@/domain/simBuffer';
import type { ItemCategory, LayerVisibility } from '@/domain/types';
import { CELL_SIZE } from '@/engine/layers/primitives';

/** 切换到官方物品图标显示的最小相机缩放比例。 */
export const ICON_LOD_MIN_SCALE = 0.8;

/** 物品显示尺寸近远景一致：八边形外框 10px，小于传送带内带宽 10.6px；图标内嵌 8px。 */
const ITEM_SIZE = 10;
const ITEM_ICON_SIZE = 8;
const ITEM_BORDER_WIDTH = 0.8;
const ITEM_CORNER_CUT = 1.8;
/** 管道专注时传送带物品的透明度。 */
const BELT_ITEM_FOCUS_ALPHA = 0.14;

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

export interface SimItemsLayerHandle {
  /** 挂载到画布 `rotator` 的动态渲染容器。 */
  container: Container;
  /** 每渲染帧调用；按帧版本、采样 / 纹理版本、缩放和图层可见性增量重绘。 */
  sync: (
    enabled: boolean,
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
    cameraScale: number,
    rotatorRad: number,
  ) => void;
  /** 销毁图层与内部对象池。 */
  destroy: () => void;
}

/** 创建 2Hz 实时在途物品与设备状态微灯渲染层。 */
export function createSimItemsLayer(): SimItemsLayerHandle {
  const container = new Container();
  const baseGraphics = new Graphics();
  const spriteContainer = new Container();
  const statusGraphics = new Graphics();
  container.addChild(baseGraphics, spriteContainer, statusGraphics);

  const spritePool: Sprite[] = [];
  let activeSprites = 0;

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
  let lastRotatorRad = 0;

  const hideAllSprites = () => {
    for (let i = 0; i < activeSprites; i += 1) {
      spritePool[i].visible = false;
    }
    activeSprites = 0;
  };

  const obtainSprite = (): Sprite => {
    if (activeSprites < spritePool.length) {
      const sp = spritePool[activeSprites];
      activeSprites += 1;
      sp.visible = true;
      return sp;
    }
    const sp = new Sprite();
    sp.anchor.set(0.5);
    sp.width = ITEM_ICON_SIZE;
    sp.height = ITEM_ICON_SIZE;
    spritePool.push(sp);
    spriteContainer.addChild(sp);
    activeSprites += 1;
    return sp;
  };

  const sync = (
    enabled: boolean,
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
    cameraScale: number,
    rotatorRad: number,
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
        baseGraphics.clear();
        statusGraphics.clear();
        hideAllSprites();
        lastEnabled = false;
        lastVersion = -1;
      }
      return;
    }

    const useIcons = cameraScale >= ICON_LOD_MIN_SCALE;
    const version = simFrameBuffer.version;
    const unchanged =
      lastEnabled &&
      lastVersion === version &&
      lastTexRev === textureRevision &&
      lastSampleRev === sampleRevision &&
      lastUseIcons === useIcons &&
      lastGround === layers.ground &&
      lastPipe === layers.pipe &&
      lastPipeFocus === layers.pipeFocus &&
      lastRegion === region &&
      lastZone === zone;

    if (unchanged) {
      // 视图旋转期间保持已有图标正立
      if (useIcons && Math.abs(lastRotatorRad - rotatorRad) > 1e-4) {
        for (let i = 0; i < activeSprites; i += 1) {
          spritePool[i].rotation = -rotatorRad;
        }
        lastRotatorRad = rotatorRad;
      }
      return;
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
    lastRotatorRad = rotatorRad;

    baseGraphics.clear();
    statusGraphics.clear();
    hideAllSprites();

    const excludedItemCells = itemExcludedCells(layout);

    // 1. 绘制传送带与管道在途物品
    for (const item of simFrameBuffer.cellItems) {
      const isPipe = item.channel === 'pipe';
      if (isPipe && !layers.pipe) continue;
      if (!isPipe && !layers.ground) continue;

      const cellKey = `${item.x},${item.y}`;
      if (excludedItemCells.has(cellKey)) continue;

      const cx = (item.x + 0.5) * CELL_SIZE;
      const cy = (item.y + 0.5) * CELL_SIZE;

      if (isPipe) {
        const dotColor = resolveItemDotColor(item.item_id);
        baseGraphics
          .circle(cx, cy, 3.4)
          .fill({ color: dotColor, alpha: 0.9 })
          .stroke({ width: 0.9, color: 0xffffff, alpha: 0.9 });
        continue;
      }

      const tile = itemTileColors(item.item_id);
      const beltAlpha = layers.pipeFocus ? BELT_ITEM_FOCUS_ALPHA : 1;
      if (useIcons) {
        const texture = acquireItemTexture(item.item_id);
        if (texture) {
          // 近景：白 + 基础色各半的八边形底托上叠加官方物品图标
          drawItemTile(
            baseGraphics,
            cx,
            cy,
            tile.nearFill,
            tile.border,
            beltAlpha,
          );
          const sp = obtainSprite();
          sp.texture = texture;
          sp.position.set(cx, cy);
          sp.width = ITEM_ICON_SIZE;
          sp.height = ITEM_ICON_SIZE;
          sp.rotation = -rotatorRad;
          sp.alpha = beltAlpha;
          continue;
        }
      }

      // 远景（或图标尚未加载）：只显示基础色八边形底托
      drawItemTile(baseGraphics, cx, cy, tile.farFill, tile.border, beltAlpha);
    }

    // 2. 绘制设备异常状态微灯（仅对断电 / 阻塞 / 停机叠加提示点，保持正常运行态画布整洁）
    if (layers.ground && simFrameBuffer.deviceStatuses.length > 0) {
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
    }
  };

  return {
    container,
    sync,
    destroy: () => {
      hideAllSprites();
      container.destroy({ children: true });
    },
  };
}
