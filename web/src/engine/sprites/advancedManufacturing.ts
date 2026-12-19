/**
 * 官方分类：合成制造建筑纯矢量视觉定义（共 13 座）。
 *
 * 涵盖装备原件机、灌装机、封装机、研磨机、拆解机、反应池、天有洪炉、
 * 扩容反应池、提纯机、固气转化机、气体反应炉、液气转化机与平衡炉。
 */

import { CANVAS_PALETTE } from '@/domain/view/palette';
import type { BuildingVisualDef, SpriteDrawHelper } from './schema';

const P = CANVAS_PALETTE;

/** 反应池（5×5）与扩容反应池（6×5）共享圆形大反应腔与 5 组并列反应舱。 */
function drawReactorCore(h: SpriteDrawHelper, isExpanded: boolean): void {
  const { ctx, w, x, y } = h;
  const cx = w / 2;
  const cy = 80;
  const accent = isExpanded ? P.accentOrange : P.accentYellow;

  // 外围圆形反应基环
  ctx
    .circle(x(cx), y(cy), 61)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.25, color: P.mechStroke });
  ctx
    .circle(x(cx), y(cy), 54)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: isExpanded ? P.accentOrange : P.mechStroke });

  // 两侧集液/排液箱
  ctx
    .roundRect(x(11), y(34), 14, 92, 3)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .roundRect(x(w - 25), y(34), 14, 92, 3)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx.roundRect(x(14), y(44), 4.5, 72, 1.5).fill({ color: accent, alpha: 0.78 });
  ctx.roundRect(x(w - 18.5), y(44), 4.5, 72, 1.5).fill({ color: accent, alpha: 0.78 });

  // 中央 5 组并列反应舱室
  const boxW = isExpanded ? 124 : 106;
  const boxX = cx - boxW / 2;
  ctx
    .roundRect(x(boxX), y(50), boxW, 60, 3.5)
    .fill({ color: P.mechDeep })
    .stroke({ width: 1.2, color: P.mechStroke });
  const cellStep = boxW / 5;
  for (let i = 0; i < 5; i++) {
    const rx = boxX + 4 + i * cellStep;
    const rw = cellStep - 8;
    const isHi = isExpanded ? i === 2 : i === 3;
    ctx
      .roundRect(x(rx), y(55), rw, 50, 2.5)
      .fill({ color: isHi ? accent : P.armorMid })
      .stroke({ width: 0.9, color: P.mechStroke });
    ctx.roundRect(x(rx + 3), y(62), Math.max(4, rw - 6), 36, 1.5).fill({ color: P.armorDark });
  }
  ctx
    .roundRect(x(boxX + 4), y(66), boxW - 8, 4, 1.2)
    .fill({ color: P.armorLight })
    .stroke({ width: 0.75, color: P.mechStroke });
  ctx
    .roundRect(x(boxX + 4), y(90), boxW - 8, 4, 1.2)
    .fill({ color: P.armorLight })
    .stroke({ width: 0.75, color: P.mechStroke });
}

/** 固气转化机 / 液气转化机（5×5 = 160×160）共享双侧绿光转相支架。 */
function drawTransmuterCore(h: SpriteDrawHelper, isFluid: boolean): void {
  const { ctx, x, y, pts } = h;

  // 外圆与左右柔白发光边条
  ctx
    .circle(x(80), y(80), 54)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.4, color: isFluid ? P.accentYellow : P.accentOrange });
  ctx
    .roundRect(x(6), y(30), 3, 100, 1.5)
    .fill({ color: P.glowCore })
    .stroke({ width: 0.7, color: P.cornerCore });
  ctx
    .roundRect(x(151), y(30), 3, 100, 1.5)
    .fill({ color: P.glowCore })
    .stroke({ width: 0.7, color: P.cornerCore });

  // 左右对称转相导轨与标志性荧光绿能量槽
  ctx
    .roundRect(x(18), y(38), 16, 84, 3)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .roundRect(x(126), y(38), 16, 84, 3)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx.roundRect(x(23), y(62), 6, 36, 1.5).fill({ color: P.cornerCore });
  ctx.roundRect(x(131), y(62), 6, 36, 1.5).fill({ color: P.cornerCore });
  ctx.rect(x(34), y(70), 92, 20).fill({ color: P.glowCore, alpha: 0.65 });

  // 居中八角亮白反应主舱
  ctx
    .poly(pts([58, 44, 102, 44, 116, 58, 116, 102, 102, 116, 58, 116, 44, 102, 44, 58]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.25, color: P.mechStroke });

  if (isFluid) {
    // 液气转化机：标志性 4 孔对称圆反应釜 + 中心圆核
    for (const [cx, cy] of [
      [66, 66],
      [94, 66],
      [66, 94],
      [94, 94],
    ]) {
      ctx
        .circle(x(cx), y(cy), 11)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.1, color: P.mechStroke });
    }
    ctx
      .moveTo(x(62), y(62))
      .lineTo(x(98), y(98))
      .moveTo(x(98), y(62))
      .lineTo(x(62), y(98))
      .stroke({ width: 3.5, color: P.armorLight, cap: 'round' });
    ctx
      .circle(x(80), y(80), 8)
      .fill({ color: P.armorMid })
      .stroke({ width: 1.1, color: P.mechStroke });
  } else {
    // 固气转化机：井字形深灰压框 + X 亮白支架 + 中心绿光核
    ctx
      .roundRect(x(54), y(54), 52, 52, 4)
      .fill({ color: P.armorDark })
      .stroke({ width: 1.1, color: P.mechStroke });
    ctx
      .moveTo(x(58), y(58))
      .lineTo(x(102), y(102))
      .moveTo(x(102), y(58))
      .lineTo(x(58), y(102))
      .stroke({ width: 3, color: P.armorLight });
    ctx
      .circle(x(80), y(80), 9)
      .fill({ color: P.armorLight })
      .stroke({ width: 1.1, color: P.mechStroke });
    ctx.circle(x(80), y(80), 4.8).fill({ color: P.cornerCore });
  }
}

export const ADVANCED_MANUFACTURING_VISUALS: readonly BuildingVisualDef[] = [
  {
    id: 'gear_assembly_unit',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      ctx
        .roundRect(x(14), y(24), 164, 80, 4)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx
        .roundRect(x(68), y(24), 56, 80, 3)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1, color: P.mechStroke });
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
      // S 形旋转对称双机械长臂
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
    },
  },
  {
    id: 'filling_unit',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      ctx
        .roundRect(x(16), y(34), 160, 60, 5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .roundRect(x(42), y(44), 92, 40, 3)
        .fill({ color: P.armorDark })
        .stroke({ width: 1, color: P.mechStroke });
      ctx.roundRect(x(48), y(49), 80, 30, 2).fill({ color: P.chassisFill, alpha: 0.45 });
      ctx
        .circle(x(40), y(64), 17.5)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.4, color: P.accentOrange });
      ctx
        .roundRect(x(29), y(56), 24, 16, 2.5)
        .fill({ color: P.armorMid })
        .stroke({ width: 1, color: P.mechStroke });
      ctx.roundRect(x(31), y(62.2), 7, 3.6, 1).fill({ color: P.accentOrange });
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
      ctx
        .roundRect(x(53), y(60.5), 82, 7, 2)
        .fill({ color: P.mechDeep })
        .stroke({ width: 0.9, color: P.armorLight });
    },
  },
  {
    id: 'packaging_unit',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      ctx
        .roundRect(x(22), y(26), 148, 76, 6)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .poly(pts([42, 54, 78, 28, 114, 28, 150, 54, 150, 74, 114, 100, 78, 100, 42, 74]))
        .fill({ color: P.armorMid })
        .stroke({ width: 0.95, color: P.chassisStroke });
      ctx
        .roundRect(x(18), y(50), 156, 28, 3)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.15, color: P.mechStroke });
      for (let i = 0; i < 5; i++) {
        ctx
          .roundRect(x(46 + i * 6.5), y(55), 4.5, 18, 1.2)
          .fill({ color: P.accentOrange })
          .stroke({ width: 0.65, color: 0x7c2d12 });
        ctx
          .roundRect(x(116 + i * 6.5), y(55), 4.5, 18, 1.2)
          .fill({ color: P.armorLight })
          .stroke({ width: 0.65, color: P.mechStroke });
      }
      ctx
        .roundRect(x(19), y(53), 18, 22, 2.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1, color: P.mechStroke });
      ctx
        .roundRect(x(155), y(53), 18, 22, 2.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1, color: P.mechStroke });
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
    },
  },
  {
    id: 'grinding_unit',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y } = h;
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
      ctx
        .moveTo(x(96), y(39))
        .lineTo(x(96), y(89))
        .moveTo(x(71), y(64))
        .lineTo(x(121), y(64))
        .stroke({ width: 2.2, color: P.armorMid });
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
    },
  },
  {
    id: 'dismantling_unit',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      // 宽幅拆解机身主护罩 + 标志性上下荧光黄缘边 + 居中 X 形拆解夹具
      ctx
        .poly(
          pts([
            18, 25, 70, 25, 82, 18, 110, 18, 122, 25, 174, 25, 178, 35, 178, 93,
            174, 103, 122, 103, 110, 110, 82, 110, 70, 103, 18, 103, 14, 93, 14, 35,
          ]),
        )
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .moveTo(x(74), y(22))
        .lineTo(x(84), y(18))
        .lineTo(x(108), y(18))
        .lineTo(x(118), y(22))
        .moveTo(x(74), y(106))
        .lineTo(x(84), y(110))
        .lineTo(x(108), y(110))
        .lineTo(x(118), y(106))
        .stroke({ width: 2.8, color: P.accentYellow, join: 'round' });
      ctx
        .roundRect(x(22), y(34), 148, 60, 3.5)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .roundRect(x(28), y(58), 136, 12, 2)
        .fill({ color: P.armorLight })
        .stroke({ width: 1, color: P.mechStroke });
      // 居中 X 形黄黑强力拆解夹具
      ctx
        .poly(
          pts([
            78, 38, 90, 38, 96, 46, 102, 38, 114, 38, 122, 46, 122, 58, 114, 64,
            122, 70, 122, 82, 114, 90, 102, 90, 96, 82, 90, 90, 78, 90, 70, 82,
            70, 70, 78, 64, 70, 58, 70, 46,
          ]),
        )
        .fill({ color: P.armorDark })
        .stroke({ width: 1.8, color: P.accentYellow, join: 'round' });
      ctx
        .moveTo(x(82), y(50))
        .lineTo(x(110), y(78))
        .moveTo(x(110), y(50))
        .lineTo(x(82), y(78))
        .stroke({ width: 3.8, color: P.armorMid, cap: 'round' });
      ctx
        .circle(x(96), y(64), 6.5)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.3, color: P.accentYellow });
    },
  },
  {
    id: 'reactor_crucible',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => drawReactorCore(h, false),
  },
  {
    id: 'forge_of_the_sky',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      // 天有洪炉（5×5 = 160×160）：外圆底环 + 白色八角穹框 + 标志性井字形重型炉架与绿光指示点
      ctx
        .circle(x(80), y(80), 54)
        .fill({ color: P.armorMid })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .poly(pts([60, 26, 100, 26, 134, 60, 134, 100, 100, 134, 60, 134, 26, 100, 26, 60]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.25, color: P.mechStroke });
      ctx
        .roundRect(x(44), y(40), 72, 80, 10)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.2, color: P.mechStroke });
      // 井字形高强度交叉压梁
      ctx.rect(x(54), y(38), 10, 84).fill({ color: P.chassisStroke });
      ctx.rect(x(96), y(38), 10, 84).fill({ color: P.chassisStroke });
      ctx.rect(x(42), y(52), 76, 10).fill({ color: P.chassisStroke });
      ctx.rect(x(42), y(98), 76, 10).fill({ color: P.chassisStroke });
      // 井字交点绿标 + 中央洪炉方核
      for (const [gx, gy] of [
        [59, 43],
        [101, 43],
        [59, 117],
        [101, 117],
      ]) {
        ctx.roundRect(x(gx - 2), y(gy - 3), 4, 6, 1).fill({ color: P.cornerCore });
      }
      ctx
        .roundRect(x(66), y(64), 28, 32, 4)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx
        .roundRect(x(71), y(69), 18, 22, 2.5)
        .fill({ color: P.mechDeep });
      ctx.rect(x(77), y(73), 6, 2.5).fill({ color: P.cornerCore });
      ctx.rect(x(77), y(84.5), 6, 2.5).fill({ color: P.cornerCore });
    },
  },
  {
    id: 'reactor_crucible_expanded',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard', cornerColor: P.accentOrange },
    drawCore: (h) => drawReactorCore(h, true),
  },
  {
    id: 'purification_unit',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      // 提纯机（5×5 = 160×160）：上下双白弧环 + 双锥对顶沙漏分离室 + 中央金色核心腰
      ctx
        .circle(x(80), y(80), 58)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.3, color: P.mechStroke });
      ctx
        .circle(x(80), y(80), 46)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.15, color: P.mechStroke });
      // 左右白色进出料集箱（右上方橙标、右下方黄标）
      ctx
        .roundRect(x(22), y(32), 18, 96, 3)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .roundRect(x(120), y(32), 18, 96, 3)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx.roundRect(x(122), y(34), 14, 16, 1.5).fill({ color: P.accentOrange });
      ctx.roundRect(x(122), y(110), 14, 16, 1.5).fill({ color: P.accentYellow });
      // 标志性左右对顶双锥分离室 + 上下平行冷凝管
      ctx
        .poly(pts([40, 62, 76, 75, 76, 85, 40, 98]))
        .fill({ color: P.armorDark })
        .stroke({ width: 1, color: P.armorMid });
      ctx
        .poly(pts([120, 62, 84, 75, 84, 85, 120, 98]))
        .fill({ color: P.armorDark })
        .stroke({ width: 1, color: P.armorMid });
      ctx
        .roundRect(x(46), y(50), 68, 10, 4)
        .fill({ color: P.armorMid })
        .stroke({ width: 0.9, color: P.mechStroke });
      ctx
        .roundRect(x(46), y(100), 68, 10, 4)
        .fill({ color: P.armorMid })
        .stroke({ width: 0.9, color: P.mechStroke });
      // 中央黄金精炼缩腰环
      ctx
        .roundRect(x(74), y(71), 12, 18, 2.5)
        .fill({ color: P.accentYellow })
        .stroke({ width: 1, color: 0x92400e });
    },
  },
  {
    id: 'transmuting_unit_solid_gas',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => drawTransmuterCore(h, false),
  },
  {
    id: 'gas_reactor',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      // 气体反应炉（5×5 = 160×160）：巨型冷灰球形反应罐 + 两侧鲜明亮黄导轨 + 十字白压架
      ctx
        .circle(x(80), y(80), 50)
        .fill({ color: P.armorMid })
        .stroke({ width: 1.25, color: P.mechStroke });
      // 四斜高压进气管
      for (const deg of [45, 135, 225, 315]) {
        const a = (deg * Math.PI) / 180;
        ctx
          .moveTo(x(80 + Math.cos(a) * 16), y(80 + Math.sin(a) * 16))
          .lineTo(x(80 + Math.cos(a) * 38), y(80 + Math.sin(a) * 38));
      }
      ctx.stroke({ width: 6, color: P.armorDark, cap: 'round' });
      // 两侧标志性亮黄气路集箱
      ctx
        .roundRect(x(14), y(40), 12, 80, 2.5)
        .fill({ color: P.accentYellow })
        .stroke({ width: 1, color: 0x854d0e });
      ctx
        .roundRect(x(134), y(40), 12, 80, 2.5)
        .fill({ color: P.accentYellow })
        .stroke({ width: 1, color: 0x854d0e });
      // 横向白色十字连接主梁 + 居中八角气体监测盖
      ctx
        .roundRect(x(24), y(72), 112, 16, 2.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .roundRect(x(70), y(28), 20, 104, 3)
        .fill({ color: P.armorDark })
        .stroke({ width: 1, color: P.mechStroke });
      ctx
        .circle(x(80), y(80), 18)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .circle(x(80), y(80), 10)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.2, color: P.accentOrange });
    },
  },
  {
    id: 'transmuting_unit_fluid_gas',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard' },
    drawCore: (h) => drawTransmuterCore(h, true),
  },
  {
    id: 'forge_of_equilibrium',
    category: 'advanced_manufacturing',
    chassis: { kind: 'standard', cornerColor: P.cornerCore },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      // 平衡炉（5×5 = 160×160）：大八角亮白外框 + X 形白黄交错衡臂 + 两侧亮绿平衡光柱
      ctx
        .poly(pts([52, 24, 108, 24, 136, 52, 136, 108, 108, 136, 52, 136, 24, 108, 24, 52]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.3, color: P.mechStroke });
      ctx
        .poly(pts([58, 34, 102, 34, 126, 58, 126, 102, 102, 126, 58, 126, 34, 102, 34, 58]))
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.1, color: P.mechStroke });
      // 两侧亮绿平衡监测导轨
      ctx
        .roundRect(x(16), y(44), 12, 72, 2.5)
        .fill({ color: P.armorMid })
        .stroke({ width: 1, color: P.mechStroke });
      ctx
        .roundRect(x(132), y(44), 12, 72, 2.5)
        .fill({ color: P.armorMid })
        .stroke({ width: 1, color: P.mechStroke });
      ctx.roundRect(x(20), y(56), 4, 48, 1.5).fill({ color: P.cornerCore });
      ctx.roundRect(x(136), y(56), 4, 48, 1.5).fill({ color: P.cornerCore });
      // X 形白黄交错平衡支臂
      ctx
        .moveTo(x(48), y(48))
        .lineTo(x(112), y(112))
        .moveTo(x(112), y(48))
        .lineTo(x(48), y(112))
        .stroke({ width: 7.5, color: P.armorLight, cap: 'round' });
      for (const [bx, by] of [
        [56, 56],
        [104, 56],
        [56, 104],
        [104, 104],
      ]) {
        ctx.roundRect(x(bx - 5), y(by - 5), 10, 10, 2).fill({ color: P.accentYellow });
      }
      // 中心平衡八角核与白十字
      ctx
        .circle(x(80), y(80), 18)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.3, color: P.armorLight });
      ctx
        .moveTo(x(73), y(73))
        .lineTo(x(87), y(87))
        .moveTo(x(87), y(73))
        .lineTo(x(73), y(87))
        .stroke({ width: 2.6, color: P.armorLight, cap: 'round' });
    },
  },
];
