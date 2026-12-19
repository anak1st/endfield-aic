/**
 * 1×1 物流功能件纯矢量绘制（分流器、汇流器、桥接器、准入口 × 传送带 / 管道，共 8 项）。
 *
 * 严格遵循仓库统一的方案 A 冷灰白甲图纸风（克制层级、大块面、锐利结构线）：
 * - 传送带系（地面层）：切角冷灰方箱（准入口为四角立柱龙门框），流向强调暖橙色；
 * - 管道系（高架层）：十字四通管座与纵置滚筒阀体，四端配淡冰蓝管口密封条，流向强调冰蓝色；
 * - 功能语义统一（0° 北进南出基准）：
 *   分流器 = 北白入胶囊 + 三向外发散箭头；
 *   汇流器 = 北东西白 T 汇流甲板 + 南橙单出口；
 *   桥接器 = 荧光黄侧护栏/管卡 + 斜纹下穿通道 + 亮白拱弧跨桥；
 *   准入口 = 南北亮黄闸梁/端箍 + 中央放大镜筛选符 + 南向出料微标。
 */

import { Graphics, GraphicsContext } from 'pixi.js';
import type { ResolvedBuilding } from '@/domain/layout/geometry';
import { CANVAS_PALETTE } from '@/domain/view/palette';
import type { LogisticsKind } from '@/domain/model/catalog';
import { CELL_SIZE } from '../layers/primitives';

const P = CANVAS_PALETTE;
const HALF = CELL_SIZE / 2;

const YELLOW_STROKE = 0x854d0e;
const ORANGE_STROKE = 0x9a3412;

/** 1×1 物流件共享 `GraphicsContext` 缓存（键：`channel:kind:configDot`）。 */
const fittingContextCache = new Map<string, GraphicsContext>();

/** 生成以原点为中心的八角切角矩形顶点序列。 */
function chamferRectPoints(hw: number, hh: number, cut: number): number[] {
  return [
    -hw + cut, -hh,
    hw - cut, -hh,
    hw, -hh + cut,
    hw, hh - cut,
    hw - cut, hh,
    -hw + cut, hh,
    -hw, hh - cut,
    -hw, -hh + cut,
  ];
}

/** 生成十字四通管座外轮廓顶点序列（臂端带小斜角）。 */
function crossHubPoints(outer: number, armHalf: number, bevel: number): number[] {
  return [
    -armHalf + bevel, -outer,
    armHalf - bevel, -outer,
    armHalf, -outer + bevel,
    armHalf, -armHalf,
    outer - bevel, -armHalf,
    outer, -armHalf + bevel,
    outer, armHalf - bevel,
    outer - bevel, armHalf,
    armHalf, armHalf,
    armHalf, outer - bevel,
    armHalf - bevel, outer,
    -armHalf + bevel, outer,
    -armHalf, outer - bevel,
    -armHalf, armHalf,
    -outer + bevel, armHalf,
    -outer, armHalf - bevel,
    -outer, -armHalf + bevel,
    -outer + bevel, -armHalf,
    -armHalf, -armHalf,
    -armHalf, -outer + bevel,
  ];
}

/** 将斜带 `c1 <= y - x <= c2` 裁剪至矩形 `[x0, x1] × [y0, y1]`，返回顶点数组。 */
function clipDiagonalStripe(
  x0: number,
  x1: number,
  y0: number,
  y1: number,
  c1: number,
  c2: number,
): number[] {
  let poly: [number, number][] = [
    [x0, y0],
    [x1, y0],
    [x1, y1],
    [x0, y1],
  ];
  poly = clipHalfPlane(poly, (x, y) => y - x - c1);
  poly = clipHalfPlane(poly, (x, y) => c2 - (y - x));
  const flat: number[] = [];
  for (const [px, py] of poly) {
    flat.push(px, py);
  }
  return flat;
}

/** 单半平面多边形裁剪（保留 `fn(x, y) >= 0` 一侧）。 */
function clipHalfPlane(
  poly: [number, number][],
  fn: (x: number, y: number) => number,
): [number, number][] {
  if (poly.length === 0) return [];
  const out: [number, number][] = [];
  for (let i = 0; i < poly.length; i++) {
    const a = poly[i];
    const b = poly[(i + 1) % poly.length];
    const fa = fn(a[0], a[1]);
    const fb = fn(b[0], b[1]);
    if (fa >= 0 && fb >= 0) {
      out.push(b);
    } else if (fa >= 0 && fb < 0) {
      const t = fa / (fa - fb);
      out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    } else if (fa < 0 && fb >= 0) {
      const t = fa / (fa - fb);
      out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], b);
    }
  }
  return out;
}

/** 绘制分流核心语义：北侧白甲圆头入口胶囊（内嵌暗↓）+ 东/南/西三向外发散箭头。 */
function drawSplitterCore(
  ctx: GraphicsContext,
  topY: number,
  outArrowColor: number,
  arrowReach: number,
): void {
  // 北入亮白圆头胶囊（从北侧边缘直探至格心）
  const capW = 3.8;
  const arcCy = -1.2;
  ctx
    .moveTo(-capW, topY)
    .lineTo(capW, topY)
    .lineTo(capW, arcCy)
    .arc(0, arcCy, capW, 0, Math.PI, false)
    .closePath()
    .fill({ color: P.armorLight })
    .stroke({ width: 1.0, color: P.mechStroke, join: 'round' });

  // 入口胶囊内向心暗三角（↓）
  ctx.poly([0, -3.2, -2.3, -7.2, 2.3, -7.2]).fill({ color: P.armorDark });

  // 东 / 南 / 西三个饱满向外实心三角
  const base = arrowReach - 4.2;
  const wing = 3.4;
  ctx
    .poly([0, arrowReach, -wing, base, wing, base])
    .poly([arrowReach, 0, base, -wing, base, wing])
    .poly([-arrowReach, 0, -base, -wing, -base, wing])
    .fill({ color: outArrowColor });
}

/** 绘制汇流核心语义：北/东/西亮白 T 形汇流甲板（三向心暗箭头）+ 南侧橙色单出口块。 */
function drawConvergerCore(
  ctx: GraphicsContext,
  reach: number,
  southEdge: number,
): void {
  // 北 / 东 / 西连成一体的亮白 T 形汇流甲板
  const tHalf = 4.2;
  const tMidTop = -4.2;
  const tBottom = 3.2;
  ctx
    .poly([
      -tHalf, -reach,
      tHalf, -reach,
      tHalf, tMidTop,
      reach, tMidTop,
      reach, tBottom,
      -reach, tBottom,
      -reach, tMidTop,
      -tHalf, tMidTop,
    ])
    .fill({ color: P.armorLight })
    .stroke({ width: 1.0, color: P.mechStroke, join: 'round' });

  // 三向汇入暗三角（北↓、西→、东←）
  const armCy = (tMidTop + tBottom) / 2;
  const triIn = reach - 1.6;
  ctx
    .poly([0, -4.6, -2.3, -triIn, 2.3, -triIn])
    .poly([-4.6, armCy, -triIn, armCy - 2.3, -triIn, armCy + 2.3])
    .poly([4.6, armCy, triIn, armCy - 2.3, triIn, armCy + 2.3])
    .fill({ color: P.armorDark });

  // 南侧工业橙单出口锁块 + 亮白向下出口三角
  const outTop = 5.4;
  ctx
    .roundRect(-5.2, outTop, 10.4, southEdge - outTop, 1.4)
    .fill({ color: P.accentOrange })
    .stroke({ width: 0.9, color: ORANGE_STROKE });
  const arrowTip = southEdge - 1.4;
  ctx
    .poly([0, arrowTip, -2.9, outTop + 1.4, 2.9, outTop + 1.4])
    .fill({ color: P.armorLight });
}

/** 绘制极简立交跨桥核心：南北斜纹下穿通道 + 东西亮白甲板实心拱弧桥。 */
function drawBridgeCore(
  ctx: GraphicsContext,
  spanY: number,
  spanX: number,
  underBg: number,
  stripeColor: number,
  seamBg: number,
): void {
  // 1. 南北向下穿通道底带 + 45° 斜纹
  const bandHalfW = 3.8;
  ctx
    .roundRect(-bandHalfW, -spanY, bandHalfW * 2, spanY * 2, 1.0)
    .fill({ color: underBg })
    .stroke({ width: 0.8, color: P.chassisStroke });

  const offsets = [-8.0, -3.4, 1.2, 5.8, 10.4];
  for (const offset of offsets) {
    const pts = clipDiagonalStripe(
      -bandHalfW + 0.5,
      bandHalfW - 0.5,
      -spanY + 0.6,
      spanY - 0.6,
      offset - 0.9,
      offset + 0.9,
    );
    if (pts.length >= 6) {
      ctx.poly(pts).fill({ color: stripeColor, alpha: 0.85 });
    }
  }

  // 2. 东西向上跨实心拱弧桥（两端精准抵入侧护栏/管卡，垂直居中跨过斜纹通道）
  const archHalf = 4.9;
  const baseY = 2.4;
  const apexY = -5.8;
  const traceArch = () => {
    ctx
      .moveTo(-spanX, baseY)
      .lineTo(-archHalf, baseY)
      .bezierCurveTo(-archHalf, apexY, archHalf, apexY, archHalf, baseY)
      .lineTo(spanX, baseY);
  };

  traceArch();
  ctx.stroke({ width: 7.4, color: seamBg, cap: 'butt', join: 'round' });
  traceArch();
  ctx.stroke({ width: 5.6, color: P.mechStroke, cap: 'butt', join: 'round' });
  traceArch();
  ctx.stroke({ width: 3.6, color: P.armorLight, cap: 'butt', join: 'round' });
}

/** 绘制居中放大镜筛选符号（供传送带与管道准入口共用）。 */
function drawMagnifierGlyph(
  ctx: GraphicsContext,
  radius: number,
  color: number,
): void {
  const cx = -1.0;
  const cy = -1.0;
  const hs = radius * 0.72;
  const he = radius + 2.1;
  ctx
    .circle(cx, cy, radius)
    .moveTo(cx + hs, cy + hs)
    .lineTo(cx + he, cy + he)
    .stroke({ width: 1.9, color, cap: 'round' });
}

/** 绘制准入口已配置过滤/限速规则时的右上角信号黄提示灯。 */
function drawAdmissionConfigDot(ctx: GraphicsContext, cx: number, cy: number): void {
  ctx
    .circle(cx, cy, 2.8)
    .fill({ color: P.signalYellow })
    .stroke({ width: 0.9, color: P.signalStroke });
}

/** 构建 1×1 地面传送带物流件在中心 `(0, 0)`、朝向 `0°`（北进南出）的矢量上下文。 */
function buildBeltFittingContext(
  kind: LogisticsKind,
  hasConfigDot: boolean,
): GraphicsContext {
  const ctx = new GraphicsContext();
  const o = HALF - 1.4;

  if (kind === 'splitter' || kind === 'converger') {
    // 1. 八角切角冷灰方箱 + 中央浅灰转盘圆槽（简洁两层，圆盘完整包住内部核心）
    ctx
      .poly(chamferRectPoints(o, o, 2.6))
      .fill({ color: P.chassisFill })
      .stroke({ width: 1.15, color: P.mechStroke, join: 'round' });
    ctx
      .circle(0, 0, 12.2)
      .fill({ color: P.chassisInner })
      .stroke({ width: 0.8, color: P.chassisStroke, alpha: 0.65 });

    // 2. 分流 / 汇流核心语义结构
    if (kind === 'splitter') {
      drawSplitterCore(ctx, -o + 0.6, P.beltArrow, 11.4);
    } else {
      drawConvergerCore(ctx, 11.4, o - 0.6);
    }
    return ctx;
  }

  if (kind === 'connector') {
    // 1. 八角切角冷灰方箱
    ctx
      .poly(chamferRectPoints(o, o, 2.5))
      .fill({ color: P.chassisFill })
      .stroke({ width: 1.15, color: P.mechStroke, join: 'round' });

    // 2. 南北斜纹下穿通道 + 东西亮白甲板跨桥拱弧（两端直接嵌入左右黄护栏内缘）
    drawBridgeCore(ctx, 11.8, o - 3.6, P.chassisInner, P.armorDark, P.chassisFill);

    // 3. 左右标志性荧光黄圆柱护栏条（压住拱桥两端接缝，零切口外露）
    ctx
      .roundRect(-o + 1.0, -8.2, 3.0, 16.4, 1.0)
      .roundRect(o - 4.0, -8.2, 3.0, 16.4, 1.0)
      .fill({ color: P.accentYellow })
      .stroke({ width: 0.75, color: YELLOW_STROKE });
    return ctx;
  }

  // admission（物品准入口：四角立柱龙门框 + 南北荧光黄闸梁 + 居中白甲与放大镜）
  ctx
    .roundRect(-o + 1.2, -o + 0.6, (o - 1.2) * 2, (o - 0.6) * 2, 1.8)
    .fill({ color: P.chassisFill })
    .stroke({ width: 1.1, color: P.mechStroke });

  // 南北荧光黄闸门横梁（南梁中点带深炭向下流向三角）
  ctx
    .roundRect(-9.2, -o + 0.6, 18.4, 3.2, 0.7)
    .roundRect(-9.2, o - 3.8, 18.4, 3.2, 0.7)
    .fill({ color: P.accentYellow })
    .stroke({ width: 0.75, color: YELLOW_STROKE });
  ctx.poly([0, o - 0.7, -2.6, o - 3.4, 2.6, o - 3.4]).fill({ color: P.mechDeep });

  // 四角微外凸方形龙门立柱
  const pSize = 4.6;
  ctx
    .roundRect(-o, -o, pSize, pSize, 1.0)
    .roundRect(o - pSize, -o, pSize, pSize, 1.0)
    .roundRect(-o, o - pSize, pSize, pSize, 1.0)
    .roundRect(o - pSize, o - pSize, pSize, pSize, 1.0)
    .fill({ color: P.armorLight })
    .stroke({ width: 0.9, color: P.mechStroke });

  // 中央亮白通廊甲板 + 深炭放大镜筛选符号
  ctx
    .roundRect(-8.0, -8.8, 16.0, 17.6, 1.8)
    .fill({ color: P.armorLight })
    .stroke({ width: 0.95, color: P.mechStroke });
  drawMagnifierGlyph(ctx, 3.4, P.mechDeep);

  if (hasConfigDot) {
    drawAdmissionConfigDot(ctx, 10.6, -10.6);
  }
  return ctx;
}

/** 绘制高架管道十字四通冷灰管座与四端冰蓝密封条。 */
function drawPipeCrossShell(ctx: GraphicsContext): void {
  const o = HALF - 1.0;
  const arm = 7.8;
  ctx
    .poly(crossHubPoints(o, arm, 1.3))
    .fill({ color: P.chassisFill })
    .stroke({ width: 1.15, color: P.mechStroke, join: 'round' });

  // 四臂外端淡冰蓝玻璃管口密封条
  ctx
    .roundRect(-5.0, -o, 10.0, 2.2, 0.6)
    .roundRect(-5.0, o - 2.2, 10.0, 2.2, 0.6)
    .roundRect(-o, -5.0, 2.2, 10.0, 0.6)
    .roundRect(o - 2.2, -5.0, 2.2, 10.0, 0.6)
    .fill({ color: P.pipeBase, alpha: 0.85 });
}

/** 构建 1×1 高架管道物流件在中心 `(0, 0)`、朝向 `0°`（北进南出）的矢量上下文。 */
function buildPipeFittingContext(
  kind: LogisticsKind,
  hasConfigDot: boolean,
): GraphicsContext {
  const ctx = new GraphicsContext();
  const o = HALF - 1.0;

  if (kind === 'admission') {
    // 1. 纵置滚筒阀体：南北冰蓝管口 + 南北荧光黄圆弧端箍 + 收腰冷灰阀身
    ctx
      .roundRect(-5.0, -o, 10.0, 2.4, 0.6)
      .roundRect(-5.0, o - 2.4, 10.0, 2.4, 0.6)
      .fill({ color: P.pipeBase, alpha: 0.88 })
      .stroke({ width: 0.75, color: P.pipeArrow, alpha: 0.75 });

    ctx
      .roundRect(-10.4, -o + 2.0, 20.8, 3.4, 1.1)
      .roundRect(-10.4, o - 5.4, 20.8, 3.4, 1.1)
      .fill({ color: P.accentYellow })
      .stroke({ width: 0.75, color: YELLOW_STROKE });

    ctx
      .roundRect(-9.2, -9.6, 18.4, 19.2, 2.4)
      .fill({ color: P.chassisFill })
      .stroke({ width: 1.1, color: P.mechStroke });

    // 南端黄箍中点向下流向微标（置于阀身外层，避免被裁切）
    ctx.poly([0, o - 2.2, -2.5, o - 4.9, 2.5, o - 4.9]).fill({ color: P.mechDeep });

    // 2. 筒顶浅冰白视窗甲板 + 冰蓝放大镜筛选符
    ctx
      .roundRect(-6.4, -7.6, 12.8, 15.2, 1.8)
      .fill({ color: 0xf0f9ff })
      .stroke({ width: 0.95, color: P.pipeArrow });
    drawMagnifierGlyph(ctx, 2.9, P.pipeArrow);

    if (hasConfigDot) {
      drawAdmissionConfigDot(ctx, 9.2, -10.2);
    }
    return ctx;
  }

  // 分流 / 汇流 / 桥接共享十字四通管座
  drawPipeCrossShell(ctx);

  if (kind === 'splitter') {
    drawSplitterCore(ctx, -o + 2.2, P.pipeArrow, 11.4);
    return ctx;
  }

  if (kind === 'converger') {
    drawConvergerCore(ctx, 11.3, o - 2.3);
    return ctx;
  }

  // connector（管道桥接器：南北冰蓝斜纹下穿管 + 东西亮白跨桥拱弧 + 东西荧光黄管卡压接）
  drawBridgeCore(ctx, o - 2.4, o - 4.0, 0xe0f2fe, P.pipeArrow, P.chassisFill);

  ctx
    .roundRect(-o + 2.2, -4.6, 2.4, 9.2, 0.7)
    .roundRect(o - 4.6, -4.6, 2.4, 9.2, 0.7)
    .fill({ color: P.accentYellow })
    .stroke({ width: 0.7, color: YELLOW_STROKE });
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
