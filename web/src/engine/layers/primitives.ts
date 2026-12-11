/**
 * 2D 俯视渲染器共用几何常量与物流矢量原语（平滑折线路径、箭头、1×1 地面/管道功能件）。
 *
 * 严格遵循方案 A 视觉规范：
 * - 地面传送带：暖橙光轨 + 通透浅暖带面 + 橙色实心方向三角；
 * - 高架管道（静态空管态）：极淡冰蓝透明玻璃壁 + 顶部细白反光丝 + 冰蓝双箭头；
 * - 1×1 物流件：以 0° 标准朝向（北进南出）缓存 `GraphicsContext`，实例按 `b.rot` 零损耗旋转复用。
 */

import { Graphics, GraphicsContext } from 'pixi.js';
import {
  type ResolvedBuilding,
  type ResolvedPath,
  directionDelta,
} from '@/domain/geometry';
import { CANVAS_PALETTE } from '@/domain/palette';
import type { Direction, LogisticsKind, PortKind } from '@/domain/types';

/** 单网格逻辑像素尺寸（缩放由外层 worldContainer 统一控制）。 */
export const CELL_SIZE = 32;

const HALF = CELL_SIZE / 2;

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
  drawArrowByVector(g, cx, cy, dx, dy, size, color, alpha);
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
  overrideColor?: number,
  extraWidth = 0,
): void {
  if (seg.cells.length === 0) return;

  const isPipe = channel === 'pipe';
  const pts = buildPathPoints(seg);
  const cornerRadius = isPipe ? 9 : 6;

  // 高亮/选中覆盖模式（单色醒目轮廓线）
  if (overrideColor !== undefined) {
    traceSmoothPolyline(g, pts, cornerRadius);
    g.stroke({
      width: (isPipe ? 11 : 15) + extraWidth,
      color: overrideColor,
      alpha,
      join: 'round',
      cap: 'butt',
    });
    return;
  }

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
      drawArrowByVector(
        g,
        cx,
        cy,
        vx,
        vy,
        isCorner ? 2.9 : 3.3,
        CANVAS_PALETTE.beltArrow,
        alpha * 0.88,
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
  const cornerRadius = isPipe ? 9 : 6;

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

/** 1×1 物流件共享 `GraphicsContext` 缓存（按 `0°` 北进南出基准构建，旋转由实例承担）。 */
const fittingContextCache = new Map<string, GraphicsContext>();

/** 构建 1×1 地面传送带物流件在中心 `(0, 0)`、朝向 `0°`（北进南出）的矢量上下文。 */
function buildBeltFittingContext(
  kind: LogisticsKind,
  hasConfigDot: boolean,
): GraphicsContext {
  const ctx = new GraphicsContext();
  const s = CELL_SIZE;
  const h = HALF;

  // 外方形冷灰工业底壳（坐标 -16..+16）
  ctx
    .roundRect(-h + 1.5, -h + 1.5, s - 3, s - 3, 3)
    .fill({ color: CANVAS_PALETTE.chassisFill })
    .stroke({ width: 1.15, color: CANVAS_PALETTE.chassisStroke });

  if (kind === 'splitter' || kind === 'converger') {
    const isSplit = kind === 'splitter';
    const armFill = isSplit
      ? CANVAS_PALETTE.accentOrange
      : CANVAS_PALETTE.armorLight;
    const armStroke = isSplit ? 0x9a3412 : CANVAS_PALETTE.mechStroke;

    // 四侧传送带接口小缺口
    ctx.roundRect(-6.5, -h + 1, 13, 3, 0.8).fill({ color: CANVAS_PALETTE.beltSlotBg });
    ctx.roundRect(-6.5, h - 4, 13, 3, 0.8).fill({ color: CANVAS_PALETTE.beltSlotBg });
    ctx.roundRect(-h + 1, -6.5, 3, 13, 0.8).fill({ color: CANVAS_PALETTE.beltSlotBg });
    ctx.roundRect(h - 4, -6.5, 3, 13, 0.8).fill({ color: CANVAS_PALETTE.beltSlotBg });

    // 中央圆形分/汇流转盘
    ctx
      .circle(0, 0, 10.6)
      .fill({ color: CANVAS_PALETTE.armorLight })
      .stroke({ width: 1.2, color: CANVAS_PALETTE.mechStroke });
    ctx
      .circle(0, 0, 7.2)
      .fill({ color: CANVAS_PALETTE.chassisInner })
      .stroke({ width: 0.8, color: CANVAS_PALETTE.chassisStroke });

    if (isSplit) {
      // 北侧入口橙色分流臂 + 东/南/西三向出料箭头
      ctx
        .roundRect(-2.8, -h + 1.5, 5.6, 14.5, 1.5)
        .fill({ color: armFill })
        .stroke({ width: 1, color: armStroke });
      ctx.poly([0, 11.2, -2.3, 8, 2.3, 8]).fill({ color: CANVAS_PALETTE.beltArrow });
      ctx.poly([11.2, 0, 8, -2.3, 8, 2.3]).fill({ color: CANVAS_PALETTE.beltArrow });
      ctx.poly([-11.2, 0, -8, -2.3, -8, 2.3]).fill({ color: CANVAS_PALETTE.beltArrow });
    } else {
      // 南侧出口亮白汇流臂 + 北/东/西三向入料小标 + 南出橙标
      ctx
        .roundRect(-2.8, 0, 5.6, 14.5, 1.5)
        .fill({ color: armFill })
        .stroke({ width: 1, color: armStroke });
      ctx.poly([0, -7.8, -2.2, -11, 2.2, -11]).fill({ color: CANVAS_PALETTE.armorDark });
      ctx.poly([-7.8, 0, -11, -2.2, -11, 2.2]).fill({ color: CANVAS_PALETTE.armorDark });
      ctx.poly([7.8, 0, 11, -2.2, 11, 2.2]).fill({ color: CANVAS_PALETTE.armorDark });
      ctx.poly([0, 13.5, -2.3, 10.3, 2.3, 10.3]).fill({ color: CANVAS_PALETTE.beltArrow });
    }

    ctx
      .circle(0, 0, 3.2)
      .fill({ color: CANVAS_PALETTE.armorDark })
      .stroke({ width: 1.3, color: armFill });
    return ctx;
  }

  if (kind === 'connector') {
    // 东西底层暖橙通道
    ctx
      .rect(-h + 1.5, -5, s - 3, 10)
      .fill({ color: CANVAS_PALETTE.beltSurface })
      .stroke({ width: 1.1, color: CANVAS_PALETTE.beltBase });
    // 两侧荧光黄桥梁护栏
    ctx
      .roundRect(-h + 2.5, -8, 3.5, 16, 1)
      .fill({ color: CANVAS_PALETTE.accentYellow })
      .stroke({ width: 0.7, color: 0x854d0e });
    ctx
      .roundRect(h - 6, -8, 3.5, 16, 1)
      .fill({ color: CANVAS_PALETTE.accentYellow })
      .stroke({ width: 0.7, color: 0x854d0e });
    // 南北上层跨桥亮白盖板
    ctx
      .roundRect(-7.5, -h + 1.5, 15, s - 3, 2)
      .fill({ color: CANVAS_PALETTE.armorLight })
      .stroke({ width: 1.15, color: CANVAS_PALETTE.mechStroke });
    ctx
      .moveTo(0, -12)
      .lineTo(0, 12)
      .stroke({ width: 1.6, color: CANVAS_PALETTE.beltBase, alpha: 0.75 });
    ctx
      .roundRect(-3.6, -3.6, 7.2, 7.2, 2)
      .fill({ color: CANVAS_PALETTE.armorDark })
      .stroke({ width: 1.4, color: CANVAS_PALETTE.accentYellow });
    return ctx;
  }

  // admission（物品准入口：上下荧光黄限流闸 + 居中定向箭头）
  ctx
    .roundRect(-10.5, -h + 2.5, 21, 3.2, 0.8)
    .fill({ color: CANVAS_PALETTE.accentYellow })
    .stroke({ width: 0.7, color: 0x854d0e });
  ctx
    .roundRect(-10.5, h - 5.7, 21, 3.2, 0.8)
    .fill({ color: CANVAS_PALETTE.accentYellow })
    .stroke({ width: 0.7, color: 0x854d0e });
  ctx
    .roundRect(-7.2, -10.3, 14.4, 20.6, 1.8)
    .fill({ color: CANVAS_PALETTE.armorLight })
    .stroke({ width: 1.05, color: CANVAS_PALETTE.mechStroke });
  ctx.poly([0, 4.5, -3.8, -2.5, 3.8, -2.5]).fill({ color: CANVAS_PALETTE.beltArrow });
  if (hasConfigDot) {
    ctx
      .circle(9.5, -9.5, 3)
      .fill({ color: CANVAS_PALETTE.signalYellow })
      .stroke({ width: 0.9, color: CANVAS_PALETTE.signalStroke });
  }
  return ctx;
}

/** 构建 1×1 高架管道物流件在中心 `(0, 0)`、朝向 `0°`（北进南出）的矢量上下文。 */
function buildPipeFittingContext(
  kind: LogisticsKind,
  hasConfigDot: boolean,
): GraphicsContext {
  const ctx = new GraphicsContext();
  const h = HALF;

  if (kind === 'admission') {
    // 管道准入口：紧凑管阀闸盒 + 上下荧光黄限流环 + 淡蓝透明视窗
    ctx
      .roundRect(-10.5, -h + 1.5, 21, CELL_SIZE - 3, 3)
      .fill({ color: CANVAS_PALETTE.chassisFill })
      .stroke({ width: 1.15, color: CANVAS_PALETTE.mechStroke });
    ctx
      .roundRect(-8.8, -h + 3, 17.6, 3.2, 1)
      .fill({ color: CANVAS_PALETTE.accentYellow })
      .stroke({ width: 0.7, color: 0x854d0e });
    ctx
      .roundRect(-8.8, h - 6.2, 17.6, 3.2, 1)
      .fill({ color: CANVAS_PALETTE.accentYellow })
      .stroke({ width: 0.7, color: 0x854d0e });
    ctx
      .roundRect(-5.6, -9.5, 11.2, 19, 1.8)
      .fill({ color: CANVAS_PALETTE.pipeCore, alpha: 0.35 })
      .stroke({ width: 1.05, color: CANVAS_PALETTE.pipeBase, alpha: 0.75 });
    ctx
      .moveTo(-2.6, -2.2)
      .lineTo(0, 0.8)
      .lineTo(2.6, -2.2)
      .moveTo(-2.6, 1.4)
      .lineTo(0, 4.4)
      .lineTo(2.6, 1.4)
      .stroke({ width: 1.3, color: CANVAS_PALETTE.pipeArrow, cap: 'round', join: 'round' });
    if (hasConfigDot) {
      ctx
        .circle(8.5, -9.5, 2.8)
        .fill({ color: CANVAS_PALETTE.signalYellow })
        .stroke({ width: 0.9, color: CANVAS_PALETTE.signalStroke });
    }
    return ctx;
  }

  // 十字形金属四通管座（与方形传送带件强区分）
  const o = h - 1;
  const c = 7.5;
  ctx
    .poly([
      -c, -o, c, -o, c, -c, o, -c, o, c, c, c, c, o, -c, o, -c, c, -o, c, -o, -c, -c, -c,
    ])
    .fill({ color: CANVAS_PALETTE.chassisFill })
    .stroke({ width: 1.15, color: CANVAS_PALETTE.mechStroke, join: 'round' });

  // 四侧淡蓝玻璃管口密封圈
  ctx.roundRect(-5.2, -o, 10.4, 2.5, 0.8).fill({ color: CANVAS_PALETTE.pipeBase, alpha: 0.75 });
  ctx.roundRect(-5.2, o - 2.5, 10.4, 2.5, 0.8).fill({ color: CANVAS_PALETTE.pipeBase, alpha: 0.75 });
  ctx.roundRect(-o, -5.2, 2.5, 10.4, 0.8).fill({ color: CANVAS_PALETTE.pipeBase, alpha: 0.75 });
  ctx.roundRect(o - 2.5, -5.2, 2.5, 10.4, 0.8).fill({ color: CANVAS_PALETTE.pipeBase, alpha: 0.75 });

  if (kind === 'connector') {
    // 东西底层透明管 + 南北上层跨桥管
    ctx
      .moveTo(-12.5, 0)
      .lineTo(12.5, 0)
      .stroke({ width: 6.8, color: CANVAS_PALETTE.pipeCore, alpha: 0.5 });
    ctx
      .roundRect(-5.5, -12.5, 11, 25, 1.8)
      .fill({ color: CANVAS_PALETTE.armorLight })
      .stroke({ width: 1.05, color: CANVAS_PALETTE.mechStroke });
    ctx
      .moveTo(0, -12)
      .lineTo(0, 12)
      .stroke({ width: 5.5, color: CANVAS_PALETTE.pipeBase, alpha: 0.48 });
    ctx.roundRect(-12.5, -4.5, 2.4, 9, 0.8).fill({ color: CANVAS_PALETTE.accentYellow });
    ctx.roundRect(10.1, -4.5, 2.4, 9, 0.8).fill({ color: CANVAS_PALETTE.accentYellow });
    return ctx;
  }

  // 分流 / 汇流内部十字淡蓝流道
  ctx
    .moveTo(0, -12.5)
    .lineTo(0, 12.5)
    .moveTo(-12.5, 0)
    .lineTo(12.5, 0)
    .stroke({ width: 6, color: CANVAS_PALETTE.pipeCore, alpha: 0.55 });

  if (kind === 'splitter') {
    // 北入口银白分流阀臂 + 三出口黄三角
    ctx
      .roundRect(-2.4, -12.5, 4.8, 13.5, 1.2)
      .fill({ color: CANVAS_PALETTE.armorLight })
      .stroke({ width: 1, color: CANVAS_PALETTE.mechStroke });
    ctx.poly([0, 11.6, -2.3, 8.6, 2.3, 8.6]).fill({ color: CANVAS_PALETTE.accentYellow });
    ctx.poly([11.6, 0, 8.6, -2.3, 8.6, 2.3]).fill({ color: CANVAS_PALETTE.accentYellow });
    ctx.poly([-11.6, 0, -8.6, -2.3, -8.6, 2.3]).fill({ color: CANVAS_PALETTE.accentYellow });
  } else {
    // 南出口橙色汇流阀臂
    ctx
      .roundRect(-2.4, -1, 4.8, 13.5, 1.2)
      .fill({ color: CANVAS_PALETTE.accentOrange })
      .stroke({ width: 1, color: 0x9a3412 });
    ctx.poly([0, -8.2, -2.2, -11.2, 2.2, -11.2]).fill({ color: CANVAS_PALETTE.armorDark });
    ctx.poly([-8.2, 0, -11.2, -2.2, -11.2, 2.2]).fill({ color: CANVAS_PALETTE.armorDark });
    ctx.poly([8.2, 0, 11.2, -2.2, 11.2, 2.2]).fill({ color: CANVAS_PALETTE.armorDark });
  }

  return ctx;
}

/** 创建 1×1 物流件共享矢量实例（自动按 `b.rot` 旋转并定位至格中心）。 */
export function createLogisticsFittingSprite(
  b: ResolvedBuilding,
  isPipe: boolean,
  alpha: number,
): Graphics {
  const kind = b.logisticsKind ?? 'connector';
  const hasConfigDot =
    kind === 'admission' &&
    (b.placement.rate !== undefined || b.placement.item !== undefined);
  const key = `${isPipe ? 'pipe' : 'belt'}:${kind}:${hasConfigDot ? 1 : 0}`;
  let ctx = fittingContextCache.get(key);
  if (!ctx) {
    ctx = isPipe
      ? buildPipeFittingContext(kind, hasConfigDot)
      : buildBeltFittingContext(kind, hasConfigDot);
    fittingContextCache.set(key, ctx);
  }

  const g = new Graphics(ctx);
  g.position.set(b.x * CELL_SIZE + HALF, b.y * CELL_SIZE + HALF);
  g.rotation = (b.rot * Math.PI) / 180;
  g.alpha = alpha;
  return g;
}
