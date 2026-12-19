/**
 * 2D 俯视渲染器共用几何常量与物流路径矢量原语（平滑折线路径、流向箭头与链路高亮）。
 *
 * 严格遵循方案 A 视觉规范：
 * - 地面传送带：暖橙光轨 + 通透浅暖带面 + 橙色实心方向三角；
 * - 高架管道（静态空管态）：极淡冰蓝透明玻璃壁 + 顶部细白反光丝 + 冰蓝双箭头。
 */

import { type Graphics } from 'pixi.js';
import { type ResolvedPath, directionDelta } from '@/domain/layout/geometry';
import { mixColorWithWhite } from '@/domain/view/itemColor';
import { CANVAS_PALETTE } from '@/domain/view/palette';
import type { Direction, PortKind } from '@/domain/model/catalog';

/** 单网格逻辑像素尺寸（缩放由外层 worldContainer 统一控制）。 */
export const CELL_SIZE = 32;

/** 传送带 / 管道中心线的转弯圆角半径（像素），在途物品轨迹沿用同一半径。 */
export const BELT_CORNER_RADIUS = 6;
export const PIPE_CORNER_RADIUS = 9;

const HALF = CELL_SIZE / 2;
/** 管道专注时的带面与箭头：直接混成不透明的浅色，避免多层半透明叠加。 */
const BELT_FOCUS_SURFACE = mixColorWithWhite(CANVAS_PALETTE.beltBase, 0.86);
const BELT_FOCUS_ARROW = mixColorWithWhite(CANVAS_PALETTE.beltArrow, 0.86);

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

/** 按任意单位方向向量 `(dx, dy)` 绘制实心三角形流向箭头（支持 45° 转弯切线方向）。 */
export function drawArrowByVector(
  g: Graphics,
  cx: number,
  cy: number,
  dx: number,
  dy: number,
  size: number,
  color: number,
  alpha = 1,
): void {
  const len = Math.hypot(dx, dy) || 1;
  const ux = dx / len;
  const uy = dy / len;
  const px = -uy;
  const py = ux;
  const tipX = cx + ux * size;
  const tipY = cy + uy * size;
  const backX = cx - ux * size * 0.72;
  const backY = cy - uy * size * 0.72;
  const wing = size * 0.82;
  g.poly([
    tipX,
    tipY,
    backX + px * wing,
    backY + py * wing,
    backX - px * wing,
    backY - py * wing,
  ]).fill({ color, alpha });
}

/** 按任意单位方向向量 `(dx, dy)` 绘制管道双箭头 `>>`（支持 45° 转弯切线方向）。 */
function drawPipeDoubleChevronByVector(
  g: Graphics,
  cx: number,
  cy: number,
  dx: number,
  dy: number,
  color: number,
  alpha: number,
): void {
  const len = Math.hypot(dx, dy) || 1;
  const ux = dx / len;
  const uy = dy / len;
  const px = -uy;
  const py = ux;
  const wing = 2.3;
  for (const offset of [-1.6, 1.6]) {
    const ox = cx + ux * offset;
    const oy = cy + uy * offset;
    const tipX = ox + ux * 1.7;
    const tipY = oy + uy * 1.7;
    const backX = ox - ux * 1.15;
    const backY = oy - uy * 1.15;
    g.moveTo(backX + px * wing, backY + py * wing)
      .lineTo(tipX, tipY)
      .lineTo(backX - px * wing, backY - py * wing);
  }
  g.stroke({
    width: 1.25,
    color,
    alpha,
    cap: 'round',
    join: 'round',
  });
}

/** 沿给定点序列绘制圆角平滑折线（拐点自动切圆弧，端点严格齐平格子边界）。 */
function traceSmoothPolyline(
  g: Graphics,
  pts: [number, number][],
  radius: number,
  offsetY = 0,
): void {
  if (pts.length < 2) return;
  g.moveTo(pts[0][0], pts[0][1] + offsetY);
  if (pts.length === 2) {
    g.lineTo(pts[1][0], pts[1][1] + offsetY);
    return;
  }

  for (let i = 1; i < pts.length - 1; i++) {
    const [x0, y0] = pts[i - 1];
    const [x1, y1] = pts[i];
    const [x2, y2] = pts[i + 1];
    const v1x = x0 - x1;
    const v1y = y0 - y1;
    const v2x = x2 - x1;
    const v2y = y2 - y1;
    const len1 = Math.hypot(v1x, v1y);
    const len2 = Math.hypot(v2x, v2y);
    if (len1 < 1e-3 || len2 < 1e-3) continue;

    // 共线点直接跳过，避免无意义圆弧
    const cross = Math.abs(v1x * v2y - v1y * v2x);
    if (cross < 1e-3) continue;

    const r = Math.min(radius, len1 * 0.45, len2 * 0.45);
    const sx = x1 + (v1x / len1) * r;
    const sy = y1 + (v1y / len1) * r;
    const ex = x1 + (v2x / len2) * r;
    const ey = y1 + (v2y / len2) * r;
    g.lineTo(sx, sy + offsetY);
    g.quadraticCurveTo(x1, y1 + offsetY, ex, ey + offsetY);
  }

  const last = pts[pts.length - 1];
  g.lineTo(last[0], last[1] + offsetY);
}

/** 构建去重后的路径控制点（起止于首尾格边缘，中间保留拐点与端格中心）。 */
function buildPathPoints(seg: ResolvedPath): [number, number][] {
  const pts: [number, number][] = [];
  const first = seg.cells[0];
  pts.push(
    dirEdgeCenter(
      first.x * CELL_SIZE + HALF,
      first.y * CELL_SIZE + HALF,
      first.dirIn,
      HALF,
    ),
  );
  for (const c of seg.cells) {
    pts.push([c.x * CELL_SIZE + HALF, c.y * CELL_SIZE + HALF]);
  }
  const last = seg.cells[seg.cells.length - 1];
  pts.push(
    dirEdgeCenter(
      last.x * CELL_SIZE + HALF,
      last.y * CELL_SIZE + HALF,
      last.dirOut,
      HALF,
    ),
  );
  return pts;
}

/** 绘制一条连续传送带或高架管道路径（平滑圆角折线 + 对应通道质感与流向箭头）。 */
export function drawPathSegment(
  g: Graphics,
  seg: ResolvedPath,
  channel: PortKind,
  alpha: number,
  beltFocus = false,
): void {
  if (seg.cells.length === 0) return;

  const isPipe = channel === 'pipe';
  const pts = buildPathPoints(seg);
  const cornerRadius = isPipe ? PIPE_CORNER_RADIUS : BELT_CORNER_RADIUS;

  if (isPipe) {
    // 静态空管态：极轻悬浮投影 → 极淡冰蓝透明外管壁 → 通透管腔 → 顶部细白镜面反光丝
    traceSmoothPolyline(g, pts, cornerRadius, 2.2);
    g.stroke({
      width: 11,
      color: 0x0f172a,
      alpha: alpha * 0.08,
      join: 'round',
      cap: 'butt',
    });

    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 11.6,
      color: CANVAS_PALETTE.pipeBase,
      alpha: alpha * 0.42,
      join: 'round',
      cap: 'butt',
    });

    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 9.2,
      color: CANVAS_PALETTE.pipeCore,
      alpha: alpha * 0.2,
      join: 'round',
      cap: 'butt',
    });

    traceSmoothPolyline(g, pts, cornerRadius, -2.2);
    g.stroke({
      width: 1.25,
      color: CANVAS_PALETTE.pipeHighlight,
      alpha: alpha * 0.78,
      join: 'round',
      cap: 'butt',
    });
  } else if (beltFocus) {
    // 管道专注只描一条不透明压暗的带面，不叠阴影、边缘、底色的多层描边。
    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 16,
      color: BELT_FOCUS_SURFACE,
      alpha: 1,
      join: 'round',
      cap: 'butt',
    });
  } else {
    // 地面暖橙光轨传送带：微接地影 → 深暖橙外缘 → 亮金橙光轨 → 通透浅暖带面
    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 17.5,
      color: 0x0f172a,
      alpha: alpha * 0.08,
      join: 'round',
      cap: 'butt',
    });

    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 16,
      color: CANVAS_PALETTE.beltBorder,
      alpha,
      join: 'round',
      cap: 'butt',
    });

    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 14.2,
      color: CANVAS_PALETTE.beltBase,
      alpha,
      join: 'round',
      cap: 'butt',
    });

    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 10.6,
      color: CANVAS_PALETTE.beltSurface,
      alpha,
      join: 'round',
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

    const baseCx = c.x * CELL_SIZE + HALF;
    const baseCy = c.y * CELL_SIZE + HALF;
    const [dxIn, dyIn] = directionDelta(c.dirIn);
    const [dxOut, dyOut] = directionDelta(c.dirOut);

    // 转弯格：箭头精确定位到二次贝塞尔圆弧中点 P(0.5) 并顺沿 45° 弯道切线方向
    const cx = isCorner ? baseCx + (dxIn + dxOut) * cornerRadius * 0.25 : baseCx;
    const cy = isCorner ? baseCy + (dyIn + dyOut) * cornerRadius * 0.25 : baseCy;
    const vx = isCorner ? dxOut - dxIn : dxOut;
    const vy = isCorner ? dyOut - dyIn : dyOut;

    if (isPipe) {
      drawPipeDoubleChevronByVector(
        g,
        cx,
        cy,
        vx,
        vy,
        CANVAS_PALETTE.pipeArrow,
        alpha * 0.8,
      );
    } else {
      const arrowColor = beltFocus
        ? BELT_FOCUS_ARROW
        : CANVAS_PALETTE.beltArrow;
      drawArrowByVector(
        g,
        cx,
        cy,
        vx,
        vy,
        isCorner ? 2.9 : 3.3,
        arrowColor,
        beltFocus ? 1 : alpha * 0.88,
      );
    }
  }
}

/**
 * 绘制路径选中态或上下游链路追踪高亮（透出底层带面与结构，不涂死成实心粗条）。
 *
 * - `selected`：外侧柔和信号黄光晕 + 中心锐利黑黄战术引导丝 + 清晰切线箭头；
 * - `trace`：外侧克制彩色光晕 + 中心细流向追踪丝 + 同色切线小箭头。
 */
export function drawPathHighlight(
  g: Graphics,
  seg: ResolvedPath,
  channel: PortKind,
  mode: 'selected' | 'trace',
  color: number,
): void {
  if (seg.cells.length === 0) return;

  const isPipe = channel === 'pipe';
  const pts = buildPathPoints(seg);
  const cornerRadius = isPipe ? PIPE_CORNER_RADIUS : BELT_CORNER_RADIUS;

  if (mode === 'selected') {
    // 1. 外圈柔和信号黄光晕（托出路径边界但不遮盖下方带面）
    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: isPipe ? 18 : 22,
      color: CANVAS_PALETTE.signalYellow,
      alpha: 0.34,
      join: 'round',
      cap: 'butt',
    });

    // 2. 中心细锐黑黄双层引导丝
    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 3.4,
      color: CANVAS_PALETTE.signalStroke,
      alpha: 0.85,
      join: 'round',
      cap: 'round',
    });
    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 1.8,
      color: CANVAS_PALETTE.signalYellow,
      alpha: 1,
      join: 'round',
      cap: 'round',
    });
  } else {
    // 链路追踪：柔和浅色外晕 + 中心细追踪流丝
    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: isPipe ? 15.5 : 19.5,
      color,
      alpha: 0.2,
      join: 'round',
      cap: 'butt',
    });
    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: 2.2,
      color,
      alpha: 0.9,
      join: 'round',
      cap: 'round',
    });
  }

  // 3. 在路径节点/弯道上叠加与圆弧切线严格贴合的方向箭头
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
      seg.cells.length <= 2 ||
      i === 0 ||
      i === seg.cells.length - 1 ||
      isCorner ||
      i % 2 === 0;
    if (!shouldDraw) continue;

    const baseCx = c.x * CELL_SIZE + HALF;
    const baseCy = c.y * CELL_SIZE + HALF;
    const [dxIn, dyIn] = directionDelta(c.dirIn);
    const [dxOut, dyOut] = directionDelta(c.dirOut);
    const cx = isCorner ? baseCx + (dxIn + dxOut) * cornerRadius * 0.25 : baseCx;
    const cy = isCorner ? baseCy + (dyIn + dyOut) * cornerRadius * 0.25 : baseCy;
    const vx = isCorner ? dxOut - dxIn : dxOut;
    const vy = isCorner ? dyOut - dyIn : dyOut;

    if (mode === 'selected') {
      drawArrowByVector(g, cx, cy, vx, vy, 4.1, CANVAS_PALETTE.signalStroke, 0.95);
      drawArrowByVector(g, cx, cy, vx, vy, 2.7, CANVAS_PALETTE.signalYellow, 1);
    } else {
      drawArrowByVector(g, cx, cy, vx, vy, 3.1, color, 0.95);
    }
  }
}
