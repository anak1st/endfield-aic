/**
 * 方案 A · 终末地冷灰白甲参数化标准底盘与坐标转换原语。
 *
 * 所有建筑均以 `rot = 0°`、尺寸 `def.width × def.height`、原点位于建筑几何中心
 * `(-W/2 .. +W/2, -H/2 .. +H/2)` 绘制，实例摆放时直接旋转 `b.rot` 即可与后端端口 100% 对齐。
 */

import type { GraphicsContext } from 'pixi.js';
import { CANVAS_PALETTE } from '@/domain/palette';
import type { BuildingDef, BuildingMode } from '@/domain/types';
import { CELL_SIZE } from '../layers/primitives';

/** 建筑矢量绘制上下文（统一使用左上角逻辑坐标辅助换算至中心原点）。 */
export interface SpriteDrawHelper {
  ctx: GraphicsContext;
  /** 建筑 0° 基准总宽（逻辑像素）。 */
  w: number;
  /** 建筑 0° 基准总高（逻辑像素）。 */
  h: number;
  /** 将左上角局部 X (`0..w`) 转为中心原点 X (`-w/2..+w/2`)。 */
  x: (lx: number) => number;
  /** 将左上角局部 Y (`0..h`) 转为中心原点 Y (`-h/2..+h/2`)。 */
  y: (ly: number) => number;
  /** 将左上角局部顶点数组 `[x0, y0, x1, y1, ...]` 转为中心原点数组。 */
  pts: (coords: number[]) => number[];
  /** 是否处于禁用态（降低饱和度）。 */
  disabled: boolean;
  /** 是否处于缺电告警态。 */
  unpowered: boolean;
}

export function createSpriteHelper(
  ctx: GraphicsContext,
  def: BuildingDef,
  disabled: boolean,
  unpowered: boolean,
): SpriteDrawHelper {
  const w = def.width * CELL_SIZE;
  const h = def.height * CELL_SIZE;
  const hw = w / 2;
  const hh = h / 2;
  return {
    ctx,
    w,
    h,
    x: (lx: number) => lx - hw,
    y: (ly: number) => ly - hh,
    pts: (coords: number[]) =>
      coords.map((v, idx) => (idx % 2 === 0 ? v - hw : v - hh)),
    disabled,
    unpowered,
  };
}

export interface ChassisOptions {
  /** 四角折角灯条颜色（默认暖黄；协议核心等可传翠绿）。 */
  cornerColor?: number;
  /** 存在传送带端口一侧的内缩边距（默认 9.5px）。 */
  beltInset?: number;
}

/**
 * 绘制数据驱动的标准冷灰金属底盘、四角灯条、固定螺栓、传送带槽位与显式管道法兰。
 *
 * 自动根据 `def.ports` 与当前 `mode` 生成对应边界槽口，保证图形端口与逻辑坐标零误差。
 */
export function drawStandardChassis(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
  opts: ChassisOptions = {},
): void {
  const { ctx, w, h: height, x, y, disabled, unpowered } = h;
  const pad = 1.5;

  const activePorts = def.ports.filter(
    (p) => p.mode === null || p.mode === mode,
  );

  const beltInset = opts.beltInset ?? 9.5;
  const hasBeltN = activePorts.some(
    (p) => p.kind === 'belt' && p.dir === 'north',
  );
  const hasBeltS = activePorts.some(
    (p) => p.kind === 'belt' && p.dir === 'south',
  );
  const hasBeltW = activePorts.some(
    (p) => p.kind === 'belt' && p.dir === 'west',
  );
  const hasBeltE = activePorts.some(
    (p) => p.kind === 'belt' && p.dir === 'east',
  );

  const topI = hasBeltN ? beltInset : 4.5;
  const botI = hasBeltS ? beltInset : 4.5;
  const leftI = hasBeltW ? beltInset : 4.5;
  const rightI = hasBeltE ? beltInset : 4.5;

  const fillOuter = disabled
    ? CANVAS_PALETTE.disabledFill
    : CANVAS_PALETTE.chassisFill;
  const fillInner = disabled ? 0xf3f4f6 : CANVAS_PALETTE.chassisInner;
  const strokeOuter = unpowered
    ? CANVAS_PALETTE.errorRed
    : CANVAS_PALETTE.chassisStroke;

  // 1. 外底座金属框
  ctx
    .roundRect(x(pad), y(pad), w - pad * 2, height - pad * 2, 3.2)
    .fill({ color: fillOuter })
    .stroke({ width: unpowered ? 1.8 : 1.15, color: strokeOuter });

  // 2. 内沉安装甲板
  ctx
    .roundRect(
      x(leftI),
      y(topI),
      w - leftI - rightI,
      height - topI - botI,
      2.4,
    )
    .fill({ color: fillInner })
    .stroke({ width: 0.85, color: CANVAS_PALETTE.chassisStroke, alpha: 0.5 });

  // 3. 四角工业折角灯条
  const cornerColor = disabled
    ? 0x9ca3af
    : unpowered
      ? CANVAS_PALETTE.errorRed
      : (opts.cornerColor ?? CANVAS_PALETTE.cornerLight);
  const cLen = Math.min(11, Math.min(w, height) * 0.14);
  const cl = leftI + 2.5;
  const ct = topI + 2.5;
  const cr = w - rightI - 2.5;
  const cb = height - botI - 2.5;

  ctx
    .moveTo(x(cl), y(ct + cLen))
    .lineTo(x(cl), y(ct + 1.5))
    .lineTo(x(cl + 1.5), y(ct))
    .lineTo(x(cl + cLen), y(ct))
    .moveTo(x(cr - cLen), y(ct))
    .lineTo(x(cr - 1.5), y(ct))
    .lineTo(x(cr), y(ct + 1.5))
    .lineTo(x(cr), y(ct + cLen))
    .moveTo(x(cl), y(cb - cLen))
    .lineTo(x(cl), y(cb - 1.5))
    .lineTo(x(cl + 1.5), y(cb))
    .lineTo(x(cl + cLen), y(cb))
    .moveTo(x(cr - cLen), y(cb))
    .lineTo(x(cr - 1.5), y(cb))
    .lineTo(x(cr), y(cb - 1.5))
    .lineTo(x(cr), y(cb - cLen))
    .stroke({
      width: 1.75,
      color: cornerColor,
      cap: 'round',
      join: 'round',
    });

  // 4. 侧边固定螺栓（尺寸足够时绘制）
  if (w >= CELL_SIZE * 2 && height >= CELL_SIZE * 2) {
    const bolts: [number, number][] = [
      [4.5, topI + 4],
      [w - 4.5, topI + 4],
      [4.5, height - botI - 4],
      [w - 4.5, height - botI - 4],
    ];
    for (const [bx, by] of bolts) {
      ctx
        .circle(x(bx), y(by), 1.8)
        .fill({ color: CANVAS_PALETTE.armorLight })
        .stroke({ width: 0.75, color: CANVAS_PALETTE.chassisStroke });
      ctx.circle(x(bx), y(by), 0.7).fill({ color: CANVAS_PALETTE.boltFill });
    }
  }

  // 5. 数据驱动：传送带接口槽 + 显式管道法兰
  for (const p of activePorts) {
    const cx = p.x * CELL_SIZE + CELL_SIZE / 2;
    const cy = p.y * CELL_SIZE + CELL_SIZE / 2;

    if (p.kind === 'belt') {
      const isIn = p.flow === 'input';
      const barColor = isIn
        ? CANVAS_PALETTE.beltInBar
        : CANVAS_PALETTE.beltOutBar;

      if (p.dir === 'north' || p.dir === 'south') {
        const isN = p.dir === 'north';
        const y0 = isN ? 1.2 : height - 9.2;
        ctx
          .roundRect(x(cx - 10.5), y(y0), 21, 8, 1.2)
          .fill({ color: CANVAS_PALETTE.beltSlotBg })
          .stroke({ width: 0.75, color: CANVAS_PALETTE.chassisStroke });
        ctx
          .roundRect(x(cx - 9), y(isN ? 1.2 : height - 3.2), 18, 2, 0.6)
          .fill({ color: barColor });
        // 箭头：入朝内、出朝外
        const dirSign = (isN && isIn) || (!isN && !isIn) ? 1 : -1;
        const ay = isN ? 5.8 : height - 5.8;
        ctx
          .moveTo(x(cx - 3.4), y(ay - 1.5 * dirSign))
          .lineTo(x(cx), y(ay + 1.9 * dirSign))
          .lineTo(x(cx + 3.4), y(ay - 1.5 * dirSign))
          .stroke({
            width: 1.3,
            color: CANVAS_PALETTE.beltArrowSlot,
            cap: 'round',
            join: 'round',
          });
      } else {
        const isW = p.dir === 'west';
        const x0 = isW ? 1.2 : w - 9.2;
        ctx
          .roundRect(x(x0), y(cy - 10.5), 8, 21, 1.2)
          .fill({ color: CANVAS_PALETTE.beltSlotBg })
          .stroke({ width: 0.75, color: CANVAS_PALETTE.chassisStroke });
        ctx
          .roundRect(x(isW ? 1.2 : w - 3.2), y(cy - 9), 2, 18, 0.6)
          .fill({ color: barColor });
        const dirSign = (isW && isIn) || (!isW && !isIn) ? 1 : -1;
        const ax = isW ? 5.8 : w - 5.8;
        ctx
          .moveTo(x(ax - 1.5 * dirSign), y(cy - 3.4))
          .lineTo(x(ax + 1.9 * dirSign), y(cy))
          .lineTo(x(ax - 1.5 * dirSign), y(cy + 3.4))
          .stroke({
            width: 1.3,
            color: CANVAS_PALETTE.beltArrowSlot,
            cap: 'round',
            join: 'round',
          });
      }
    } else {
      // 显式优化管道法兰（齐平格子边界，静态淡冰蓝密封环）
      const ringColor =
        p.flow === 'activation_input'
          ? 0x0d9488
          : CANVAS_PALETTE.pipeArrow;
      if (p.dir === 'west' || p.dir === 'east') {
        const isW = p.dir === 'west';
        ctx
          .roundRect(x(isW ? 0 : w - 9.5), y(cy - 6.5), 9.5, 13, 1.2)
          .fill({ color: CANVAS_PALETTE.armorMid })
          .stroke({ width: 0.95, color: CANVAS_PALETTE.mechStroke });
        ctx
          .roundRect(x(isW ? 0 : w - 3.2), y(cy - 7.5), 3.2, 15, 0.8)
          .fill({ color: ringColor })
          .stroke({ width: 0.75, color: CANVAS_PALETTE.mechStroke });
        ctx
          .circle(x(isW ? 8.8 : w - 8.8), y(cy), 3.4)
          .fill({ color: 0xe0f2fe })
          .stroke({ width: 1.2, color: ringColor });
      } else {
        const isN = p.dir === 'north';
        ctx
          .roundRect(x(cx - 6.5), y(isN ? 0 : height - 9.5), 13, 9.5, 1.2)
          .fill({ color: CANVAS_PALETTE.armorMid })
          .stroke({ width: 0.95, color: CANVAS_PALETTE.mechStroke });
        ctx
          .roundRect(x(cx - 7.5), y(isN ? 0 : height - 3.2), 15, 3.2, 0.8)
          .fill({ color: ringColor })
          .stroke({ width: 0.75, color: CANVAS_PALETTE.mechStroke });
        ctx
          .circle(x(cx), y(isN ? 8.8 : height - 8.8), 3.4)
          .fill({ color: 0xe0f2fe })
          .stroke({ width: 1.2, color: ringColor });
      }
    }
  }
}

/** 禁用态轻斜线覆盖（统一在机芯绘制完成后叠加）。 */
export function drawDisabledSlash(h: SpriteDrawHelper): void {
  if (!h.disabled) return;
  const { ctx, w, h: height, x, y } = h;
  ctx
    .moveTo(x(3), y(height - 3))
    .lineTo(x(w - 3), y(3))
    .stroke({ width: 1.4, color: 0x6b7280, alpha: 0.65 });
}
