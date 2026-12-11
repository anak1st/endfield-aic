/**
 * 四号谷地合成制造（6×4）与协议核心枢纽（9×9）建筑核心矢量（共 5 座原型）。
 *
 * 坐标系基准：`CELL_SIZE = 32`，每座建筑均以 `rot = 0°` 绘制。
 */

import { CANVAS_PALETTE } from '@/domain/palette';
import type { BuildingDef, BuildingMode } from '@/domain/types';
import { type SpriteDrawHelper, drawStandardChassis } from './chassis';

const P = CANVAS_PALETTE;

/** 12. 研磨机 (`grinding_unit`, 6×4 = 192×128)：大白圆双磨盘 + 贯穿液压横臂 + 橙色锁头。 */
export function drawGrindingUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y } = h;

  // 左右承重侧架
  ctx
    .roundRect(x(16), y(26), 160, 76, 4)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.15, color: P.mechStroke });
  ctx
    .roundRect(x(18), y(30), 22, 68, 3)
    .fill({ color: P.armorMid })
    .stroke({ width: 1, color: P.mechStroke });
  ctx
    .roundRect(x(152), y(30), 22, 68, 3)
    .fill({ color: P.armorMid })
    .stroke({ width: 1, color: P.mechStroke });

  // 四角橙色减震线圈
  for (const [ox, oy] of [
    [35, 22],
    [151, 22],
    [35, 98],
    [151, 98],
  ]) {
    ctx
      .roundRect(x(ox), y(oy), 6, 8, 1.5)
      .fill({ color: P.accentOrange })
      .stroke({ width: 0.75, color: P.mechStroke });
  }

  // 居中标志性大型白色双层研磨圆缸
  ctx
    .circle(x(96), y(64), 41)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.35, color: P.mechStroke });
  ctx
    .circle(x(96), y(64), 31)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.2, color: P.mechStroke });
  ctx
    .circle(x(96), y(64), 25)
    .fill({ color: P.mechDeep })
    .stroke({ width: 0.9, color: P.armorMid });
  // 内部十字研磨分隔肋
  ctx
    .moveTo(x(96), y(39))
    .lineTo(x(96), y(89))
    .moveTo(x(71), y(64))
    .lineTo(x(121), y(64))
    .stroke({ width: 2.2, color: P.armorMid });

  // 贯穿全机宽度的标志性白色液压主梁 + 橙色锁定头
  ctx
    .roundRect(x(22), y(57), 148, 14, 3)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.2, color: P.mechStroke });
  ctx
    .roundRect(x(68), y(55), 26, 18, 3)
    .fill({ color: P.armorDark })
    .stroke({ width: 1, color: P.mechStroke });
  ctx
    .circle(x(66), y(64), 7.5)
    .fill({ color: P.accentOrange })
    .stroke({ width: 1, color: P.mechStroke });
  ctx
    .roundRect(x(150), y(53), 18, 22, 3)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
}

/** 13. 灌装机 (`filling_unit`, 6×4 = 192×128)：长条白灌装轨 + 左圆盘注液台 + 右双翼压盖头。 */
export function drawFillingUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y } = h;

  // 横向白色主灌装工作台底壳
  ctx
    .roundRect(x(16), y(34), 160, 60, 5)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.2, color: P.mechStroke });

  // 中段深灰灌装轨道槽
  ctx
    .roundRect(x(42), y(44), 92, 40, 3)
    .fill({ color: P.armorDark })
    .stroke({ width: 1, color: P.mechStroke });
  ctx
    .roundRect(x(48), y(49), 80, 30, 2)
    .fill({ color: P.chassisFill, alpha: 0.45 });

  // 左侧标志性圆盘注液转台（带暖橙弧边）
  ctx
    .circle(x(40), y(64), 17.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.4, color: P.accentOrange });
  ctx
    .roundRect(x(29), y(56), 24, 16, 2.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1, color: P.mechStroke });
  ctx.roundRect(x(31), y(62.2), 7, 3.6, 1).fill({ color: P.accentOrange });

  // 右侧双翼精密压盖机头
  ctx
    .roundRect(x(122), y(32), 34, 64, 4)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.25, color: P.mechStroke });
  ctx
    .roundRect(x(156), y(44), 18, 40, 3)
    .fill({ color: P.armorDark })
    .stroke({ width: 1, color: P.mechStroke });
  ctx
    .roundRect(x(134), y(55), 18, 18, 3)
    .fill({ color: P.armorDark })
    .stroke({ width: 1, color: P.mechStroke });
  ctx
    .circle(x(145), y(64), 5.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 0.9, color: P.mechStroke });

  // 贯穿左右的长条高压输液主杆
  ctx
    .roundRect(x(53), y(60.5), 82, 7, 2)
    .fill({ color: P.mechDeep })
    .stroke({ width: 0.9, color: P.armorLight });
}

/** 14. 封装机 (`packaging_unit`, 6×4 = 192×128)：对称白甲 + 左橙组件列 + 右银滚筒列 + 中央热封臂。 */
export function drawPackagingUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y, pts } = h;

  // 对称白色封装机舱主甲板
  ctx
    .roundRect(x(22), y(26), 148, 76, 6)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.2, color: P.mechStroke });
  ctx
    .poly(pts([42, 54, 78, 28, 114, 28, 150, 54, 150, 74, 114, 100, 78, 100, 42, 74]))
    .fill({ color: P.armorMid })
    .stroke({ width: 0.95, color: P.chassisStroke });

  // 横向中央封装传送总舱
  ctx
    .roundRect(x(18), y(50), 156, 28, 3)
    .fill({ color: P.mechDeep })
    .stroke({ width: 1.15, color: P.mechStroke });

  // 左侧 5 列标志性橙色待封组件列阵
  for (let i = 0; i < 5; i++) {
    ctx
      .roundRect(x(46 + i * 6.5), y(55), 4.5, 18, 1.2)
      .fill({ color: P.accentOrange })
      .stroke({ width: 0.65, color: 0x7c2d12 });
  }
  // 右侧 5 列银白色已封滚筒列阵
  for (let i = 0; i < 5; i++) {
    ctx
      .roundRect(x(116 + i * 6.5), y(55), 4.5, 18, 1.2)
      .fill({ color: P.armorLight })
      .stroke({ width: 0.65, color: P.mechStroke });
  }

  // 左右两侧白色定位卡爪
  ctx
    .roundRect(x(19), y(53), 18, 22, 2.5)
    .fill({ color: P.armorLight })
    .stroke({ width: 1, color: P.mechStroke });
  ctx
    .roundRect(x(155), y(53), 18, 22, 2.5)
    .fill({ color: P.armorLight })
    .stroke({ width: 1, color: P.mechStroke });

  // 中央竖向热封压头机械臂
  ctx
    .roundRect(x(78), y(45), 36, 36, 3.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.15, color: P.mechStroke });
  ctx
    .roundRect(x(90), y(18), 12, 42, 3)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .circle(x(96), y(57), 6.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: P.accentOrange });
}

/** 15. 装备原件机 (`gear_assembly_unit`, 6×4 = 192×128)：中心旋转对称 S 形双机械长臂 + 中心黄金齿轮台。 */
export function drawGearAssemblyUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y } = h;

  // 左右浅白底座衬板 + 中央深黑装配井
  ctx
    .roundRect(x(14), y(24), 164, 80, 4)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.15, color: P.mechStroke });
  ctx
    .roundRect(x(68), y(24), 56, 80, 3)
    .fill({ color: P.mechDeep })
    .stroke({ width: 1, color: P.mechStroke });

  // 中央圆形黄金精密齿轮组装转台
  ctx
    .circle(x(96), y(64), 22)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.3, color: P.mechStroke });
  ctx
    .circle(x(96), y(64), 15)
    .fill({ color: P.accentYellow, alpha: 0.88 })
    .stroke({ width: 1.2, color: 0x92400e });
  ctx
    .roundRect(x(85), y(53), 22, 22, 3)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .circle(x(96), y(64), 5)
    .fill({ color: P.armorMid })
    .stroke({ width: 0.9, color: P.accentOrange });

  // 标志性中心对称 S 形上下双机械臂（带橙色关节头）
  // 上臂：右向延伸至左端垂直折臂
  ctx
    .roundRect(x(46), y(26), 120, 11, 2.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .roundRect(x(46), y(24), 10, 44, 2.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx.rect(x(52.5), y(26), 2.4, 40).fill({ color: P.accentOrange });
  ctx
    .roundRect(x(56), y(60), 28, 8, 2)
    .fill({ color: P.armorLight })
    .stroke({ width: 0.95, color: P.mechStroke });

  // 下臂：左向延伸至右端垂直折臂
  ctx
    .roundRect(x(26), y(91), 120, 11, 2.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .roundRect(x(136), y(60), 10, 44, 2.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx.rect(x(137.1), y(62), 2.4, 40).fill({ color: P.accentOrange });
  ctx
    .roundRect(x(108), y(60), 28, 8, 2)
    .fill({ color: P.armorLight })
    .stroke({ width: 0.95, color: P.mechStroke });
}

/** 16. 协议核心 / 次级协议核心 (`protocol_core` / `protocol_core_sub`, 9×9 = 288×288)。 */
export function drawProtocolCore(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
  isSub = false,
): void {
  drawStandardChassis(h, def, mode, {
    cornerColor: isSub ? P.accentYellow : P.cornerCore,
    beltInset: 11,
  });
  const { ctx, x, y, pts } = h;
  const cx = 144;
  const cy = 144;
  const coreAccent = isSub ? P.accentYellow : P.cornerCore;
  const coreGlow = isSub ? P.glowWarm : P.glowCore;

  // 下半区双侧汇流母线纹理
  for (let i = 0; i < 5; i++) {
    ctx
      .moveTo(x(46 + i * 9), y(246))
      .lineTo(x(46 + i * 9), y(194))
      .lineTo(x(100 + i * 5.5), y(156))
      .moveTo(x(242 - i * 9), y(246))
      .lineTo(x(242 - i * 9), y(194))
      .lineTo(x(188 - i * 5.5), y(156))
      .stroke({ width: 3.2, color: P.armorDark, alpha: 0.45 });
  }

  // 下方两座稳压电容模块
  ctx
    .roundRect(x(42), y(212), 60, 36, 3.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.2, color: P.mechStroke });
  ctx
    .roundRect(x(186), y(212), 60, 36, 3.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.2, color: P.mechStroke });

  // 外围巨型倒三角协议基底甲板
  ctx
    .poly(pts([144, 256, 52, 94, 236, 94]))
    .fill({ color: P.armorDark })
    .stroke({ width: 3.4, color: P.armorLight, join: 'round' });
  ctx
    .poly(pts([144, 246, 61, 100, 227, 100]))
    .fill({ color: P.mechDeep })
    .stroke({ width: 1.2, color: P.accentYellow, join: 'round' });

  // 顶部协议整流盖板
  ctx
    .roundRect(x(109), y(58), 70, 26, 3.5)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.2, color: P.mechStroke });

  // 三向 120° 巨型协议液压撑臂
  for (const deg of [90, 210, 330]) {
    const rad = (deg * Math.PI) / 180;
    const cos = Math.cos(rad);
    const sin = Math.sin(rad);
    const px = -sin;
    const py = cos;
    const armPoly = (r0: number, r1: number, hw: number): number[] =>
      pts([
        cx + cos * r0 - px * hw,
        cy + sin * r0 - py * hw,
        cx + cos * r1 - px * hw,
        cy + sin * r1 - py * hw,
        cx + cos * r1 + px * hw,
        cy + sin * r1 + py * hw,
        cx + cos * r0 + px * hw,
        cy + sin * r0 + py * hw,
      ]);

    ctx
      .poly(armPoly(18, 108, 11))
      .fill({ color: P.armorLight })
      .stroke({ width: 1.25, color: P.mechStroke, join: 'round' });
    ctx
      .poly(armPoly(28, 90, 5.5))
      .fill({ color: P.armorMid })
      .stroke({ width: 0.9, color: P.mechStroke });
    ctx.poly(armPoly(72, 79, 5.5)).fill({ color: P.accentYellow });
    ctx
      .circle(x(cx + cos * 98), y(cy + sin * 98), 4.8)
      .fill({ color: P.mechDeep })
      .stroke({ width: 1.2, color: P.armorLight });
  }

  // 中心协议反应环与标志性发光三角核心
  ctx
    .circle(x(cx), y(cy), 43)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.5, color: P.mechStroke });
  ctx
    .circle(x(cx), y(cy), 30)
    .fill({ color: P.mechDeep })
    .stroke({ width: 1.3, color: P.armorMid });
  ctx
    .poly(pts([144, 165, 125, 131, 163, 131]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.2, color: P.mechStroke, join: 'round' });
  ctx
    .poly(pts([144, 157, 132, 136, 156, 136]))
    .fill({ color: coreGlow })
    .stroke({ width: 1.8, color: coreAccent, join: 'round' });
}
