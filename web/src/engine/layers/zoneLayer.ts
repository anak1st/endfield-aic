/**
 * 供电覆盖范围层与气体扩散 / 明晦投影环境覆盖层。
 */

import { Container, Graphics } from 'pixi.js';
import type { ResolvedBaseLayout } from '@/domain/geometry';
import { CANVAS_PALETTE } from '@/domain/palette';
import { CELL_SIZE } from './primitives';

/** 绘制供电覆盖层（薄青蓝透层）。 */
export function buildPowerLayer(layout: ResolvedBaseLayout): Container {
  const container = new Container();
  const g = new Graphics();
  for (const r of layout.powerRanges) {
    const x0 = Math.max(0, r.rect.x);
    const y0 = Math.max(0, r.rect.y);
    const x1 = Math.min(layout.width, r.rect.x + r.rect.width);
    const y1 = Math.min(layout.height, r.rect.y + r.rect.height);
    if (x1 <= x0 || y1 <= y0) continue;
    g.rect(
      x0 * CELL_SIZE,
      y0 * CELL_SIZE,
      (x1 - x0) * CELL_SIZE,
      (y1 - y0) * CELL_SIZE,
    )
      .fill({ color: CANVAS_PALETTE.powerFill, alpha: 0.08 })
      .stroke({ width: 1, color: CANVAS_PALETTE.powerBorder, alpha: 0.35 });
  }
  container.addChild(g);
  return container;
}

/** 绘制气体扩散与明/晦投影范围层（裁切到基地可建边界内）。 */
export function buildEnvironmentLayer(layout: ResolvedBaseLayout): Container {
  const container = new Container();
  const g = new Graphics();
  for (const r of layout.environmentRanges) {
    const x0 = Math.max(0, r.rect.x);
    const y0 = Math.max(0, r.rect.y);
    const x1 = Math.min(layout.width, r.rect.x + r.rect.width);
    const y1 = Math.min(layout.height, r.rect.y + r.rect.height);
    if (x1 <= x0 || y1 <= y0) continue;
    const x = x0 * CELL_SIZE;
    const y = y0 * CELL_SIZE;
    const w = (x1 - x0) * CELL_SIZE;
    const h = (y1 - y0) * CELL_SIZE;
    if (r.kind === 'gas') {
      g.rect(x, y, w, h)
        .fill({ color: CANVAS_PALETTE.gasFill, alpha: 0.12 })
        .stroke({ width: 1.2, color: CANVAS_PALETTE.gasBorder, alpha: 0.55 });
    } else if (r.kind === 'projection') {
      const isDark = r.projectionPhase === 'dark';
      g.rect(x, y, w, h)
        .fill({
          color: isDark
            ? CANVAS_PALETTE.projectionDarkFill
            : CANVAS_PALETTE.projectionLightFill,
          alpha: 0.16,
        })
        .stroke({
          width: 1.5,
          color: isDark
            ? CANVAS_PALETTE.projectionDarkBorder
            : CANVAS_PALETTE.projectionLightBorder,
          alpha: 0.75,
        });
    }
  }
  container.addChild(g);
  return container;
}
