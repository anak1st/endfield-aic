/**
 * 地面传送带层、高架管道层、管道物流件与暗管配对虚线弧。
 */

import { Container, Graphics } from 'pixi.js';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import { CANVAS_PALETTE } from '@/domain/view/palette';
import { createLogisticsFittingSprite } from '../sprites';
import { CELL_SIZE, drawPathSegment } from './primitives';

/** 绘制地面传送带层。 */
export function buildBeltsLayer(
  layout: ResolvedBaseLayout,
  pipeFocus: boolean,
): Container {
  const container = new Container();
  const g = new Graphics();
  for (const seg of layout.belts) {
    drawPathSegment(g, seg, 'belt', pipeFocus ? 1 : 0.96, pipeFocus);
  }
  container.addChildAt(g, 0);
  return container;
}

/** 绘制高架管道路径与基地内部暗管配对弧线（不含带支架的管道物流件）。 */
export function buildPipePathsLayer(
  layout: ResolvedBaseLayout,
  pipeFocus: boolean,
): Container {
  const container = new Container();
  const g = new Graphics();
  const alpha = pipeFocus ? 1 : 0.94;

  for (const seg of layout.pipes) {
    drawPathSegment(g, seg, 'pipe', alpha);
  }

  for (const pair of layout.conduits) {
    const x0 = pair.from[0] * CELL_SIZE + CELL_SIZE / 2;
    const y0 = pair.from[1] * CELL_SIZE + CELL_SIZE / 2;
    const x1 = pair.to[0] * CELL_SIZE + CELL_SIZE / 2;
    const y1 = pair.to[1] * CELL_SIZE + CELL_SIZE / 2;
    const dx = x1 - x0;
    const dy = y1 - y0;
    const dist = Math.hypot(dx, dy);
    const bend = Math.min(48, dist * 0.18);
    const mx = (x0 + x1) / 2 - (dy / (dist || 1)) * bend;
    const my = (y0 + y1) / 2 + (dx / (dist || 1)) * bend;

    const steps = Math.max(8, Math.floor(dist / 14));
    for (let i = 0; i < steps; i += 2) {
      const t0 = i / steps;
      const t1 = Math.min(1, (i + 1) / steps);
      const qx0 =
        (1 - t0) * (1 - t0) * x0 + 2 * (1 - t0) * t0 * mx + t0 * t0 * x1;
      const qy0 =
        (1 - t0) * (1 - t0) * y0 + 2 * (1 - t0) * t0 * my + t0 * t0 * y1;
      const qx1 =
        (1 - t1) * (1 - t1) * x0 + 2 * (1 - t1) * t1 * mx + t1 * t1 * x1;
      const qy1 =
        (1 - t1) * (1 - t1) * y0 + 2 * (1 - t1) * t1 * my + t1 * t1 * y1;
      g.moveTo(qx0, qy0).lineTo(qx1, qy1);
    }
    g.stroke({ width: 1.5, color: CANVAS_PALETTE.conduitArc, alpha: 0.75 });
    g.circle(x0, y0, 4).fill({ color: CANVAS_PALETTE.conduitArc, alpha: 0.9 });
    g.circle(x1, y1, 4)
      .fill({ color: 0xffffff, alpha: 1 })
      .stroke({ width: 1.8, color: CANVAS_PALETTE.conduitArc, alpha: 0.95 });
  }

  container.addChildAt(g, 0);
  return container;
}

/** 绘制纯高架管道层设备（如悬空管道准入口），挂载于管道同高度层。 */
export function buildPipeDevicesLayer(
  layout: ResolvedBaseLayout,
  pipeFocus: boolean,
): Container {
  const container = new Container();
  const alpha = pipeFocus ? 1 : 0.94;
  for (const b of layout.buildings) {
    if (!b.isPipeLayer) continue;
    container.addChild(
      createLogisticsFittingSprite(b, b.logisticsChannel === 'pipe', alpha),
    );
  }
  return container;
}
