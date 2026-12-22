/**
 * 2Hz 实时仿真的设备异常状态微灯渲染层（挂载于设备层之上）。
 */

import { Container, Graphics } from 'pixi.js';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import type { LayerVisibility } from '@/domain/model/viewport';
import { CANVAS_PALETTE } from '@/domain/view/palette';
import { simFrameBuffer } from '@/engine/simBuffer';
import { CELL_SIZE } from './primitives';

export interface DeviceStatusLayerHandle {
  /** 挂载到设备层之上的状态微灯容器。 */
  container: Container;
  /** 每帧调用；仅在帧版本、布局或地面层开关变化时增量重绘。 */
  sync: (
    enabled: boolean,
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
  ) => void;
  /** 销毁图层（重复调用安全）。 */
  destroy: () => void;
}

/** 创建独立的设备异常状态微灯渲染层。 */
export function createDeviceStatusLayer(): DeviceStatusLayerHandle {
  const container = new Container();
  const graphics = new Graphics();
  container.addChild(graphics);

  let destroyed = false;
  let lastEnabled = false;
  let lastVersion = -1;
  let lastGround = true;
  let lastLayout: ResolvedBaseLayout | null = null;
  let footprintCacheLayout: ResolvedBaseLayout | null = null;
  let footprintByPos = new Map<string, [number, number]>();

  const ensureFootprintMap = (layout: ResolvedBaseLayout) => {
    if (footprintCacheLayout === layout) return footprintByPos;
    const next = new Map<string, [number, number]>();
    for (const b of layout.buildings) {
      next.set(`${b.x},${b.y}`, [b.width, b.height]);
    }
    footprintCacheLayout = layout;
    footprintByPos = next;
    return next;
  };

  const sync = (
    enabled: boolean,
    layout: ResolvedBaseLayout,
    layers: LayerVisibility,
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
        graphics.clear();
        lastEnabled = false;
        lastVersion = -1;
        lastLayout = null;
      }
      return;
    }

    const version = simFrameBuffer.version;
    if (
      lastEnabled &&
      lastVersion === version &&
      lastLayout === layout &&
      lastGround === layers.ground
    ) {
      return;
    }

    graphics.clear();
    if (layers.ground && simFrameBuffer.deviceStatuses.length > 0) {
      const footprints = ensureFootprintMap(layout);
      for (const st of simFrameBuffer.deviceStatuses) {
        if (
          st.status === 'working' ||
          st.status === 'idle' ||
          st.status === 'passive'
        ) {
          continue;
        }
        const fp = footprints.get(`${st.pos[0]},${st.pos[1]}`);
        const bw = fp ? fp[0] : 1;
        const dx = (st.pos[0] + bw) * CELL_SIZE - 5.5;
        const dy = st.pos[1] * CELL_SIZE + 5.5;
        const lampColor =
          st.status === 'unpowered'
            ? CANVAS_PALETTE.errorRed
            : st.status === 'blocked'
              ? CANVAS_PALETTE.accentOrange
              : 0x64748b;
        graphics
          .circle(dx, dy, 3.6)
          .fill({ color: lampColor })
          .stroke({ width: 1.2, color: 0xffffff });
      }
    }

    lastEnabled = true;
    lastVersion = version;
    lastLayout = layout;
    lastGround = layers.ground;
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
