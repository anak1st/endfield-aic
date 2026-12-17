/**
 * 供电覆盖范围、环境气体扩散与明晦投影覆盖层。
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

type ProjectionPhaseKey = 'light' | 'dark' | 'equilibrium';

/** 明 / 晦 / 衡三态使用相同的填充与描边透明度。 */
const PROJECTION_FILL_ALPHA = 0.28;
const PROJECTION_BORDER_ALPHA = 0.9;

/** 按投影叠层掩码（明=1、晦=2）得到显示相位；明晦重叠格显示为衡。 */
function projectionPhaseOfMask(mask: number): ProjectionPhaseKey {
  if (mask === 3) return 'equilibrium';
  return mask === 2 ? 'dark' : 'light';
}

function projectionColors(phase: ProjectionPhaseKey): {
  fill: number;
  border: number;
} {
  if (phase === 'equilibrium') {
    return {
      fill: CANVAS_PALETTE.projectionEquilibriumFill,
      border: CANVAS_PALETTE.projectionEquilibriumBorder,
    };
  }
  return phase === 'dark'
    ? {
        fill: CANVAS_PALETTE.projectionDarkFill,
        border: CANVAS_PALETTE.projectionDarkBorder,
      }
    : {
        fill: CANVAS_PALETTE.projectionLightFill,
        border: CANVAS_PALETTE.projectionLightBorder,
      };
}

/** 绘制环境气体扩散范围层（裁切到基地可建边界内）。 */
export function buildGasLayer(layout: ResolvedBaseLayout): Container {
  const container = new Container();
  const gas = new Graphics();
  for (const r of layout.environmentRanges) {
    if (r.kind !== 'gas') continue;
    const x0 = Math.max(0, r.rect.x);
    const y0 = Math.max(0, r.rect.y);
    const x1 = Math.min(layout.width, r.rect.x + r.rect.width);
    const y1 = Math.min(layout.height, r.rect.y + r.rect.height);
    if (x1 <= x0 || y1 <= y0) continue;
    gas
      .rect(
        x0 * CELL_SIZE,
        y0 * CELL_SIZE,
        (x1 - x0) * CELL_SIZE,
        (y1 - y0) * CELL_SIZE,
      )
      .fill({ color: CANVAS_PALETTE.gasFill, alpha: 0.12 })
      .stroke({ width: 1.2, color: CANVAS_PALETTE.gasBorder, alpha: 0.55 });
  }
  container.addChild(gas);
  return container;
}

/** 绘制明/晦/衡投影范围层（裁切到基地可建边界内）。 */
export function buildProjectionLayer(layout: ResolvedBaseLayout): Container {
  const container = new Container();
  // 明=1、晦=2；同一格的投影叠层决定明 / 晦 / 衡三态。
  const projectionCells = new Map<string, number>();
  for (const r of layout.environmentRanges) {
    if (r.kind !== 'projection') continue;
    const x0 = Math.max(0, r.rect.x);
    const y0 = Math.max(0, r.rect.y);
    const x1 = Math.min(layout.width, r.rect.x + r.rect.width);
    const y1 = Math.min(layout.height, r.rect.y + r.rect.height);
    if (x1 <= x0 || y1 <= y0) continue;
    const bit = r.projectionPhase === 'dark' ? 2 : 1;
    for (let cy = y0; cy < y1; cy += 1) {
      for (let cx = x0; cx < x1; cx += 1) {
        const key = `${cx},${cy}`;
        projectionCells.set(key, (projectionCells.get(key) ?? 0) | bit);
      }
    }
  }

  const phases: ProjectionPhaseKey[] = ['light', 'dark', 'equilibrium'];
  const fills: Record<ProjectionPhaseKey, Graphics> = {
    light: new Graphics(),
    dark: new Graphics(),
    equilibrium: new Graphics(),
  };
  const borders: Record<ProjectionPhaseKey, Graphics> = {
    light: new Graphics(),
    dark: new Graphics(),
    equilibrium: new Graphics(),
  };

  // 同一行里相邻且同相的格合并成一条填充矩形，避免格缝。
  const rows = new Map<number, Array<[number, number]>>();
  for (const [key, mask] of projectionCells) {
    const [xs, ys] = key.split(',');
    const y = Number(ys);
    const row = rows.get(y) ?? [];
    row.push([Number(xs), mask]);
    rows.set(y, row);
  }
  const fillRun = (y: number, startX: number, mask: number, count: number): void => {
    const phase = projectionPhaseOfMask(mask);
    fills[phase]
      .rect(
        startX * CELL_SIZE,
        y * CELL_SIZE,
        count * CELL_SIZE,
        CELL_SIZE,
      )
      .fill({ color: projectionColors(phase).fill, alpha: PROJECTION_FILL_ALPHA });
  };
  for (const [y, row] of rows) {
    row.sort((a, b) => a[0] - b[0]);
    let startX = row[0][0];
    let runMask = row[0][1];
    let prevX = startX;
    for (let i = 1; i < row.length; i += 1) {
      const [cx, mask] = row[i];
      if (cx === prevX + 1 && mask === runMask) {
        prevX = cx;
        continue;
      }
      fillRun(y, startX, runMask, prevX - startX + 1);
      startX = cx;
      prevX = cx;
      runMask = mask;
    }
    fillRun(y, startX, runMask, prevX - startX + 1);
  }

  // 只在相位发生变化或离开覆盖区的位置描边，保留 5×5 区块边界又能在重叠处切换为衡色。
  const edge = (
    g: Graphics,
    x1: number,
    y1: number,
    x2: number,
    y2: number,
  ): void => {
    g.moveTo(x1 * CELL_SIZE, y1 * CELL_SIZE).lineTo(
      x2 * CELL_SIZE,
      y2 * CELL_SIZE,
    );
  };
  for (const [key, mask] of projectionCells) {
    const [xs, ys] = key.split(',');
    const cx = Number(xs);
    const cy = Number(ys);
    const g = borders[projectionPhaseOfMask(mask)];
    if ((projectionCells.get(`${cx},${cy - 1}`) ?? 0) !== mask) {
      edge(g, cx, cy, cx + 1, cy);
    }
    if ((projectionCells.get(`${cx},${cy + 1}`) ?? 0) !== mask) {
      edge(g, cx, cy + 1, cx + 1, cy + 1);
    }
    if ((projectionCells.get(`${cx - 1},${cy}`) ?? 0) !== mask) {
      edge(g, cx, cy, cx, cy + 1);
    }
    if ((projectionCells.get(`${cx + 1},${cy}`) ?? 0) !== mask) {
      edge(g, cx + 1, cy, cx + 1, cy + 1);
    }
  }

  for (const phase of phases) {
    container.addChild(fills[phase]);
  }
  for (const phase of phases) {
    borders[phase].stroke({
      width: 1.5,
      color: projectionColors(phase).border,
      alpha: PROJECTION_BORDER_ALPHA,
      cap: 'square',
      join: 'miter',
    });
    container.addChild(borders[phase]);
  }
  return container;
}
