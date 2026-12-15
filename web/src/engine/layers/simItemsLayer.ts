/**
 * 2Hz 实时仿真动态渲染层（传送带/管道在途物品 LOD 自适应 + 设备异常状态微灯）。
 *
 * LOD 策略：
 * - 近景（缩放 >= 80%）：传送带在途物品使用官方物品图标 Sprite 对象池（带微缩白底托，加载前色块兜底）；
 * - 远景（缩放 < 80%）：自动降级为单次 Graphics 批绘制的分类色块圆点，俯瞰全基地清晰且低开销；
 * - 管道流体/气体：统一按介质主色绘制管内柔和液点；
 * - 设备状态微灯：仅对断电 / 输出阻塞 / 手动停机设备叠加右上角轻量状态灯。
 */

import { Assets, Container, Graphics, Sprite, type Texture } from 'pixi.js';
import { itemIconUrl } from '@/domain/catalog';
import { ITEM_MAP } from '@/domain/catalogData';
import type { ResolvedBaseLayout } from '@/domain/geometry';
import { CANVAS_PALETTE } from '@/domain/palette';
import { simFrameBuffer } from '@/domain/simBuffer';
import type { ItemCategory, LayerVisibility } from '@/domain/types';
import { CELL_SIZE } from '@/engine/layers/primitives';

/** 切换到物品真实图标显示的最小相机缩放比例。 */
export const ICON_LOD_MIN_SCALE = 0.8;

/** 图标 Sprite 逻辑边长（单格 24px，留出暖橙光轨边框）。 */
const ICON_DISPLAY_SIZE = 16;

/** 流体与气体官方介质色板（供管道流点与图标加载兜底使用）。 */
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

/** 固态物品按官方 4 大分类映射的远景色块颜色。 */
const CATEGORY_DOT_COLORS: Record<ItemCategory, number> = {
  natural_resource: 0xd97706,
  industrial_product: 0x3b82f6,
  usable_item: 0x16a34a,
  functional_item: 0xeab308,
};

/** 推导任意物品的远景色块 / 管道流点颜色。 */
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

export interface SimItemsLayerHandle {
  /** 挂载到画布 `rotator` 的动态渲染容器。 */
  container: Container;
  /** 每渲染帧调用，内部按版本号与 LOD 阈值增量重绘，空闲时零开销返回。 */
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
  let lastUseIcons = false;
  let lastGround = true;
  let lastPipe = true;
  let lastRegion = '';
  let lastZone = '';
  let lastRotatorRad = 0;

  const hideAllSprites = () => {
    for (let i = 0; i < activeSprites; i++) {
      spritePool[i].visible = false;
    }
    activeSprites = 0;
  };

  const obtainSprite = (): Sprite => {
    if (activeSprites < spritePool.length) {
      const sp = spritePool[activeSprites++];
      sp.visible = true;
      return sp;
    }
    const sp = new Sprite();
    sp.anchor.set(0.5);
    sp.width = ICON_DISPLAY_SIZE;
    sp.height = ICON_DISPLAY_SIZE;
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
      lastUseIcons === useIcons &&
      lastGround === layers.ground &&
      lastPipe === layers.pipe &&
      lastRegion === region &&
      lastZone === zone;

    if (unchanged) {
      // 视图旋转期间保持已有图标正立
      if (useIcons && Math.abs(lastRotatorRad - rotatorRad) > 1e-4) {
        for (let i = 0; i < activeSprites; i++) {
          spritePool[i].rotation = -rotatorRad;
        }
        lastRotatorRad = rotatorRad;
      }
      return;
    }

    lastEnabled = true;
    lastVersion = version;
    lastTexRev = textureRevision;
    lastUseIcons = useIcons;
    lastGround = layers.ground;
    lastPipe = layers.pipe;
    lastRegion = region;
    lastZone = zone;
    lastRotatorRad = rotatorRad;

    baseGraphics.clear();
    statusGraphics.clear();
    hideAllSprites();

    // 1. 绘制传送带与管道在途物品
    for (const item of simFrameBuffer.cellItems) {
      const isPipe = item.channel === 'pipe';
      if (isPipe && !layers.pipe) continue;
      if (!isPipe && !layers.ground) continue;

      const cx = (item.x + 0.5) * CELL_SIZE;
      const cy = (item.y + 0.5) * CELL_SIZE;
      const dotColor = resolveItemDotColor(item.item_id);

      if (isPipe) {
        baseGraphics
          .circle(cx, cy, useIcons ? 4.2 : 3.2)
          .fill({ color: dotColor, alpha: 0.9 })
          .stroke({ width: 0.9, color: 0xffffff, alpha: 0.9 });
        continue;
      }

      if (useIcons) {
        const tex = acquireItemTexture(item.item_id);
        if (tex) {
          const tray = ICON_DISPLAY_SIZE + 2;
          baseGraphics
            .roundRect(cx - tray / 2, cy - tray / 2, tray, tray, 2.5)
            .fill({ color: 0xffffff, alpha: 0.94 })
            .stroke({ width: 0.85, color: 0x334155, alpha: 0.55 });
          const sp = obtainSprite();
          sp.texture = tex;
          sp.position.set(cx, cy);
          sp.width = ICON_DISPLAY_SIZE;
          sp.height = ICON_DISPLAY_SIZE;
          sp.rotation = -rotatorRad;
          continue;
        }
      }

      // 远景色块或纹理加载兜底
      baseGraphics
        .circle(cx, cy, useIcons ? 5.2 : 4.2)
        .fill({ color: dotColor })
        .stroke({ width: 1, color: CANVAS_PALETTE.signalStroke, alpha: 0.8 });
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
