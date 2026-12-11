/**
 * 2D 俯视渲染器共用几何常量与基础绘制原语（箭头、1×1 物流件、路径折线）。
 */

import type { Graphics } from 'pixi.js';
import {
  type ResolvedBuilding,
  type ResolvedPath,
  directionDelta,
} from '@/domain/geometry';
import { CANVAS_PALETTE } from '@/domain/palette';
import type { Direction, PortKind } from '@/domain/types';

/** 单网格逻辑像素尺寸（缩放由外层 worldContainer 统一控制）。 */
export const CELL_SIZE = 32;

/** 计算单元格沿指定方向外推 `half` 后的边中点坐标。 */
export function dirEdgeCenter(
  cx: number,
  cy: number,
  dir: Direction,
  half: number,
): [number, number] {
  const [dx, dy] = directionDelta(dir);
  return [cx + dx * half, cy + dy * half];
}

/** 在指定中心沿给定朝向绘制实心三角形流向箭头。 */
export function drawArrowHead(
  g: Graphics,
  cx: number,
  cy: number,
  dir: Direction,
  size: number,
  color: number,
  alpha = 1,
): void {
  const [dx, dy] = directionDelta(dir);
  const px = -dy;
  const py = dx;
  const tipX = cx + dx * size;
  const tipY = cy + dy * size;
  const backX = cx - dx * size * 0.75;
  const backY = cy - dy * size * 0.75;
  const wing = size * 0.85;
  g.poly([
    tipX,
    tipY,
    backX + px * wing,
    backY + py * wing,
    backX - px * wing,
    backY - py * wing,
  ]).fill({ color, alpha });
}

/** 绘制 1×1 物流件（分流/汇流/桥接/准入）的精密符号。 */
export function drawLogisticsFitting(
  g: Graphics,
  b: ResolvedBuilding,
  isPipe: boolean,
  alpha: number,
): void {
  const x = b.x * CELL_SIZE;
  const y = b.y * CELL_SIZE;
  const cx = x + CELL_SIZE / 2;
  const cy = y + CELL_SIZE / 2;
  const pad = isPipe ? 5 : 3;
  const fill = isPipe ? 0xe0f2fe : 0xf1f5f9;
  const stroke = isPipe ? CANVAS_PALETTE.pipeBase : CANVAS_PALETTE.beltBorder;

  g.rect(x + pad, y + pad, CELL_SIZE - pad * 2, CELL_SIZE - pad * 2)
    .fill({ color: fill, alpha })
    .stroke({ width: 1.4, color: stroke, alpha });

  if (b.logisticsKind === 'connector') {
    g.moveTo(cx, y + pad)
      .lineTo(cx, y + CELL_SIZE - pad)
      .stroke({ width: 2.5, color: stroke, alpha });
    g.moveTo(x + pad, cy)
      .lineTo(cx - 4, cy)
      .moveTo(cx + 4, cy)
      .lineTo(x + CELL_SIZE - pad, cy)
      .stroke({ width: 2.5, color: stroke, alpha });
    return;
  }

  if (b.logisticsKind === 'admission') {
    const outPort = b.ports.find((p) => p.flow === 'output');
    g.poly([cx, cy - 7, cx + 7, cy, cx, cy + 7, cx - 7, cy]).stroke({
      width: 1.4,
      color: stroke,
      alpha,
    });
    if (outPort) {
      drawArrowHead(g, cx, cy, outPort.dir, 4.5, stroke, alpha);
    }
    if (b.placement.rate !== undefined || b.placement.item !== undefined) {
      g.circle(x + CELL_SIZE - pad - 3, y + pad + 3, 2.5).fill({
        color: CANVAS_PALETTE.signalYellow,
        alpha,
      });
    }
    return;
  }

  for (const p of b.ports) {
    const [ex, ey] = dirEdgeCenter(cx, cy, p.dir, CELL_SIZE / 2 - pad - 1);
    g.moveTo(cx, cy)
      .lineTo(ex, ey)
      .stroke({ width: 1.8, color: stroke, alpha });
    if (p.flow === 'output') {
      drawArrowHead(
        g,
        cx + (ex - cx) * 0.58,
        cy + (ey - cy) * 0.58,
        p.dir,
        3.6,
        stroke,
        alpha,
      );
    }
  }
  g.circle(cx, cy, 2.6).fill({ color: stroke, alpha });
}

/** 绘制一条连续传送带或高架管道路径（逐格连贯折线 + 流向箭头）。 */
export function drawPathSegment(
  g: Graphics,
  seg: ResolvedPath,
  channel: PortKind,
  alpha: number,
  overrideColor?: number,
  extraWidth = 0,
): void {
  if (seg.cells.length === 0) return;

  const isPipe = channel === 'pipe';
  const baseColor =
    overrideColor ??
    (isPipe ? CANVAS_PALETTE.pipeBase : CANVAS_PALETTE.beltBase);
  const coreColor =
    overrideColor ??
    (isPipe ? CANVAS_PALETTE.pipeCore : CANVAS_PALETTE.beltBase);
  const lineWidth = (isPipe ? 9 : 13) + extraWidth;
  const half = CELL_SIZE / 2;

  const pts: [number, number][] = [];
  const first = seg.cells[0];
  pts.push(
    dirEdgeCenter(
      first.x * CELL_SIZE + half,
      first.y * CELL_SIZE + half,
      first.dirIn,
      half,
    ),
  );
  for (const c of seg.cells) {
    pts.push([c.x * CELL_SIZE + half, c.y * CELL_SIZE + half]);
  }
  const last = seg.cells[seg.cells.length - 1];
  pts.push(
    dirEdgeCenter(
      last.x * CELL_SIZE + half,
      last.y * CELL_SIZE + half,
      last.dirOut,
      half,
    ),
  );

  g.moveTo(pts[0][0], pts[0][1]);
  for (let i = 1; i < pts.length; i++) {
    g.lineTo(pts[i][0], pts[i][1]);
  }
  g.stroke({
    width: lineWidth,
    color: baseColor,
    alpha,
    join: 'miter',
    cap: 'butt',
  });

  if (isPipe && overrideColor === undefined) {
    g.moveTo(pts[0][0], pts[0][1]);
    for (let i = 1; i < pts.length; i++) {
      g.lineTo(pts[i][0], pts[i][1]);
    }
    g.stroke({
      width: 3.5,
      color: coreColor,
      alpha: alpha * 0.9,
      join: 'miter',
      cap: 'butt',
    });
  }

  for (let i = 0; i < seg.cells.length; i++) {
    const c = seg.cells[i];
    const oppositeOut =
      c.dirOut === 'north'
        ? 'south'
        : c.dirOut === 'south'
          ? 'north'
          : c.dirOut === 'east'
            ? 'west'
            : 'east';
    const isCorner = c.dirIn !== oppositeOut;
    const shouldDraw =
      seg.cells.length <= 3 ||
      i === 0 ||
      i === seg.cells.length - 1 ||
      isCorner ||
      i % 2 === 0;
    if (!shouldDraw) continue;

    drawArrowHead(
      g,
      c.x * CELL_SIZE + half,
      c.y * CELL_SIZE + half,
      c.dirOut,
      isPipe ? 3.2 : 3.8,
      CANVAS_PALETTE.beltArrow,
      alpha * 0.95,
    );
  }
}
