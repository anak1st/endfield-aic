/**
 * 建筑矢量通用预设与可复用骨架原语（镜像 `crates/aic-data/src/buildings/presets.rs` 职责）。
 *
 * 集中维护方案 A 冷灰白甲标准底盘、X 形四支腿工业骨架、显式管道法兰、
 * 传送带接口槽以及禁用态斜线，避免各分类建筑文件重复绘制基础结构。
 */

import { CANVAS_PALETTE } from '@/domain/view/palette';
import type { BuildingDef, BuildingMode, PortDef } from '@/domain/model/catalog';
import { CELL_SIZE } from '../layers/primitives';
import type { ChassisSpec, SpriteDrawHelper } from './schema';

const P = CANVAS_PALETTE;

/** 仅绘制单个显式管道法兰（齐平建筑外框边界，静态淡冰蓝密封环）。 */
export function drawPipeFlange(h: SpriteDrawHelper, p: PortDef): void {
  const { ctx, w, h: height, x, y } = h;
  const cx = p.x * CELL_SIZE + CELL_SIZE / 2;
  const cy = p.y * CELL_SIZE + CELL_SIZE / 2;
  const ringColor =
    p.flow === 'activation_input' ? 0x0d9488 : P.pipeArrow;

  if (p.dir === 'west' || p.dir === 'east') {
    const isW = p.dir === 'west';
    ctx
      .roundRect(x(isW ? 0 : w - 9.5), y(cy - 6.5), 9.5, 13, 1.2)
      .fill({ color: P.armorMid })
      .stroke({ width: 0.95, color: P.mechStroke });
    ctx
      .roundRect(x(isW ? 0 : w - 3.2), y(cy - 7.5), 3.2, 15, 0.8)
      .fill({ color: ringColor })
      .stroke({ width: 0.75, color: P.mechStroke });
    ctx
      .circle(x(isW ? 8.8 : w - 8.8), y(cy), 3.4)
      .fill({ color: 0xe0f2fe })
      .stroke({ width: 1.2, color: ringColor });
  } else {
    const isN = p.dir === 'north';
    ctx
      .roundRect(x(cx - 6.5), y(isN ? 0 : height - 9.5), 13, 9.5, 1.2)
      .fill({ color: P.armorMid })
      .stroke({ width: 0.95, color: P.mechStroke });
    ctx
      .roundRect(x(cx - 7.5), y(isN ? 0 : height - 3.2), 15, 3.2, 0.8)
      .fill({ color: ringColor })
      .stroke({ width: 0.75, color: P.mechStroke });
    ctx
      .circle(x(cx), y(isN ? 8.8 : height - 8.8), 3.4)
      .fill({ color: 0xe0f2fe })
      .stroke({ width: 1.2, color: ringColor });
  }
}

/** 仅绘制单个传送带边界槽位（入=白条、出=黄条 + 定向 V 箭头）。 */
export function drawBeltPortSlot(h: SpriteDrawHelper, p: PortDef): void {
  const { ctx, w, h: height, x, y } = h;
  const cx = p.x * CELL_SIZE + CELL_SIZE / 2;
  const cy = p.y * CELL_SIZE + CELL_SIZE / 2;
  const isIn = p.flow === 'input';
  const barColor = isIn ? P.beltInBar : P.beltOutBar;

  if (p.dir === 'north' || p.dir === 'south') {
    const isN = p.dir === 'north';
    const y0 = isN ? 1.2 : height - 9.2;
    ctx
      .roundRect(x(cx - 10.5), y(y0), 21, 8, 1.2)
      .fill({ color: P.beltSlotBg })
      .stroke({ width: 0.75, color: P.chassisStroke });
    ctx
      .roundRect(x(cx - 9), y(isN ? 1.2 : height - 3.2), 18, 2, 0.6)
      .fill({ color: barColor });
    const dirSign = (isN && isIn) || (!isN && !isIn) ? 1 : -1;
    const ay = isN ? 5.8 : height - 5.8;
    ctx
      .moveTo(x(cx - 3.4), y(ay - 1.5 * dirSign))
      .lineTo(x(cx), y(ay + 1.9 * dirSign))
      .lineTo(x(cx + 3.4), y(ay - 1.5 * dirSign))
      .stroke({
        width: 1.3,
        color: P.beltArrowSlot,
        cap: 'round',
        join: 'round',
      });
  } else {
    const isW = p.dir === 'west';
    const x0 = isW ? 1.2 : w - 9.2;
    ctx
      .roundRect(x(x0), y(cy - 10.5), 8, 21, 1.2)
      .fill({ color: P.beltSlotBg })
      .stroke({ width: 0.75, color: P.chassisStroke });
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
        color: P.beltArrowSlot,
        cap: 'round',
        join: 'round',
      });
  }
}

/** 通用标准冷灰金属底盘（矩形生产设备共享）。 */
export function drawStandardChassis(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
  cornerColorOpt?: number,
  beltInset = 9.5,
): void {
  const { ctx, w, h: height, x, y, disabled, unpowered } = h;
  const pad = 1.5;
  const activePorts = def.ports.filter(
    (p) => p.mode === null || p.mode === mode,
  );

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

  const fillOuter = disabled ? P.disabledFill : P.chassisFill;
  const fillInner = disabled ? 0xf3f4f6 : P.chassisInner;
  const strokeOuter = unpowered ? P.errorRed : P.chassisStroke;

  ctx
    .roundRect(x(pad), y(pad), w - pad * 2, height - pad * 2, 3.2)
    .fill({ color: fillOuter })
    .stroke({ width: unpowered ? 1.8 : 1.15, color: strokeOuter });

  ctx
    .roundRect(
      x(leftI),
      y(topI),
      w - leftI - rightI,
      height - topI - botI,
      2.4,
    )
    .fill({ color: fillInner })
    .stroke({ width: 0.85, color: P.chassisStroke, alpha: 0.5 });

  // 四角折角状态灯条
  const cornerColor = disabled
    ? 0x9ca3af
    : unpowered
      ? P.errorRed
      : (cornerColorOpt ?? P.cornerLight);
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
    .stroke({ width: 1.75, color: cornerColor, cap: 'round', join: 'round' });

  // 侧边固定螺栓
  if (w >= CELL_SIZE * 2 && height >= CELL_SIZE * 2) {
    for (const [bx, by] of [
      [4.5, topI + 4],
      [w - 4.5, topI + 4],
      [4.5, height - botI - 4],
      [w - 4.5, height - botI - 4],
    ]) {
      ctx
        .circle(x(bx), y(by), 1.8)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.75, color: P.chassisStroke });
      ctx.circle(x(bx), y(by), 0.7).fill({ color: P.boltFill });
    }
  }

  for (const p of activePorts) {
    if (p.kind === 'belt') {
      drawBeltPortSlot(h, p);
    } else {
      drawPipeFlange(h, p);
    }
  }
}

/**
 * X 形四角圆盘支腿骨架母版（适用于水泵、气泵、储罐、暗管、废料处理机、矿机、供电桩等）。
 *
 * 自动在物理占位内绘制四角锚座支腿与可选暖黄环形基圈，并在端口边界齐平绘制管道法兰。
 */
export function drawXLegsChassis(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
  ringColorOpt?: number | null,
  ringRadiusOpt?: number,
): void {
  const { ctx, w, h: height, x, y, disabled, unpowered } = h;
  const cx = w / 2;
  const cy = height / 2;
  const pad = Math.min(w, height) >= CELL_SIZE * 3 ? 11 : 9;
  const legW = Math.min(w, height) >= CELL_SIZE * 3 ? 10 : 7;

  // 若缺电则绘红警边界提示
  if (unpowered) {
    ctx
      .roundRect(x(1.5), y(1.5), w - 3, height - 3, 5)
      .stroke({ width: 1.6, color: P.errorRed });
  }

  // 四角斜向支腿 + 圆盘锚座
  const legs: [number, number][] = [
    [pad, pad],
    [w - pad, pad],
    [pad, height - pad],
    [w - pad, height - pad],
  ];
  for (const [lx, ly] of legs) {
    ctx
      .moveTo(x(cx), y(cy))
      .lineTo(x(lx), y(ly))
      .stroke({ width: legW + 2, color: P.mechStroke, cap: 'round' });
    ctx
      .moveTo(x(cx), y(cy))
      .lineTo(x(lx), y(ly))
      .stroke({
        width: legW,
        color: disabled ? P.disabledFill : P.chassisFill,
        cap: 'round',
      });
    ctx
      .circle(x(lx), y(ly), legW * 0.62)
      .fill({ color: P.armorLight })
      .stroke({ width: 1.05, color: P.mechStroke });
    ctx.circle(x(lx), y(ly), legW * 0.24).fill({ color: P.boltFill });
  }

  // 中心圆形工业底座环（默认暖黄光环，可选关闭）
  if (ringColorOpt !== null) {
    const r = ringRadiusOpt ?? Math.min(w, height) * 0.36;
    const ringColor = disabled
      ? 0x9ca3af
      : unpowered
        ? P.errorRed
        : (ringColorOpt ?? P.cornerLight);
    ctx
      .circle(x(cx), y(cy), r)
      .fill({ color: P.mechDeep })
      .stroke({ width: 2.1, color: ringColor });
  }

  // 自动绘制生效的物理管道/传送带端口
  const activePorts = def.ports.filter(
    (p) => p.mode === null || p.mode === mode,
  );
  for (const p of activePorts) {
    if (p.kind === 'pipe') {
      drawPipeFlange(h, p);
    } else {
      drawBeltPortSlot(h, p);
    }
  }
}

/** 按 `ChassisSpec` 统一装配建筑底盘。 */
export function applyChassisPreset(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
  chassis: ChassisSpec,
): void {
  if (chassis.kind === 'standard') {
    drawStandardChassis(h, def, mode, chassis.cornerColor, chassis.beltInset);
  } else if (chassis.kind === 'x_legs') {
    drawXLegsChassis(h, def, mode, chassis.ringColor, chassis.ringRadius);
  }
}

/** 禁用态轻斜线覆盖（统一在核心机芯完成后叠加）。 */
export function drawDisabledSlash(h: SpriteDrawHelper): void {
  if (!h.disabled) return;
  const { ctx, w, h: height, x, y } = h;
  ctx
    .moveTo(x(3), y(height - 3))
    .lineTo(x(w - 3), y(3))
    .stroke({ width: 1.4, color: 0x6b7280, alpha: 0.65 });
}
