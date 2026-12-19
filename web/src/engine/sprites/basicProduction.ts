/**
 * 官方分类：基础生产建筑纯矢量视觉定义（共 7 座）。
 */

import { CANVAS_PALETTE } from '@/domain/view/palette';
import type { BuildingVisualDef } from './schema';

const P = CANVAS_PALETTE;

export const BASIC_PRODUCTION_VISUALS: readonly BuildingVisualDef[] = [
  {
    id: 'refining_unit',
    category: 'basic_production',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      ctx
        .poly(pts([27, 16, 69, 16, 80, 27, 80, 69, 69, 80, 27, 80, 16, 69, 16, 27]))
        .fill({ color: P.armorDark })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .poly(pts([31, 21, 65, 21, 75, 31, 75, 65, 65, 75, 31, 75, 21, 65, 21, 31]))
        .fill({ color: P.mechDeep })
        .stroke({ width: 0.8, color: P.armorMid });
      ctx
        .roundRect(x(11), y(34), 14, 28, 2)
        .fill({ color: P.armorLight })
        .stroke({ width: 1, color: P.mechStroke });
      ctx
        .moveTo(x(18), y(39))
        .lineTo(x(29), y(39))
        .moveTo(x(18), y(57))
        .lineTo(x(29), y(57))
        .stroke({ width: 2.4, color: P.armorMid, cap: 'round' });
      ctx
        .poly(pts([50, 26, 70, 38, 70, 58, 50, 70, 32, 58, 32, 38]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx
        .poly(pts([50, 31, 65, 40, 65, 56, 50, 65, 37, 56, 37, 40]))
        .fill({ color: P.glowWarm })
        .stroke({ width: 1.4, color: P.accentOrange });
      ctx
        .moveTo(x(50), y(48))
        .lineTo(x(50), y(31))
        .moveTo(x(50), y(48))
        .lineTo(x(65), y(56))
        .moveTo(x(50), y(48))
        .lineTo(x(37), y(56))
        .stroke({ width: 1.15, color: P.accentOrange, alpha: 0.85 });
      ctx
        .circle(x(50), y(48), 3.4)
        .fill({ color: P.accentOrange })
        .stroke({ width: 0.9, color: P.armorLight });
      ctx
        .roundRect(x(70), y(40), 11, 16, 1.8)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.95, color: P.mechStroke });
      ctx.roundRect(x(73.5), y(43), 4.5, 10, 0.8).fill({ color: P.accentOrange });
    },
  },
  {
    id: 'shredding_unit',
    category: 'basic_production',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      ctx
        .poly(pts([24, 21, 72, 21, 80, 29, 80, 69, 72, 77, 24, 77, 16, 69, 16, 29]))
        .fill({ color: P.mechDeep })
        .stroke({ width: 1, color: P.mechStroke });
      ctx
        .poly(pts([37, 18, 59, 18, 74, 48, 59, 77, 37, 77, 22, 48]))
        .fill({ color: P.armorMid })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .roundRect(x(40), y(17), 16, 12, 1.5)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.9, color: P.mechStroke });
      ctx
        .poly(pts([44, 28, 16, 51, 22, 62, 40, 62, 44, 54]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke, join: 'round' });
      ctx
        .poly(pts([52, 28, 80, 51, 74, 62, 56, 62, 52, 54]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke, join: 'round' });
      ctx
        .roundRect(x(44), y(31), 8, 22, 1.5)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.9, color: P.mechStroke });
      ctx.poly(pts([48, 50, 46, 47, 50, 47])).fill({ color: P.accentYellow });
      ctx
        .poly(pts([41, 62, 55, 62, 51, 71, 45, 71]))
        .fill({ color: P.armorDark })
        .stroke({ width: 0.85, color: P.mechStroke });
    },
  },
  {
    id: 'fitting_unit',
    category: 'basic_production',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      ctx
        .moveTo(x(14), y(30))
        .lineTo(x(26), y(38))
        .moveTo(x(82), y(30))
        .lineTo(x(70), y(38))
        .moveTo(x(14), y(66))
        .lineTo(x(26), y(58))
        .moveTo(x(82), y(66))
        .lineTo(x(70), y(58))
        .stroke({ width: 2.5, color: P.armorDark });
      ctx
        .poly(
          pts([
            40, 22, 56, 22, 62, 32, 78, 32, 83, 38, 83, 58, 78, 64, 62, 64, 56, 74,
            40, 74, 34, 64, 18, 64, 13, 58, 13, 38, 18, 32, 34, 32,
          ]),
        )
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .poly(pts([48, 28, 67, 48, 48, 68, 29, 48]))
        .fill({ color: P.armorDark })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .roundRect(x(16), y(39), 13, 18, 2)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.9, color: P.mechStroke });
      ctx
        .roundRect(x(67), y(39), 13, 18, 2)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.9, color: P.mechStroke });
      ctx
        .rect(x(28), y(45), 40, 6)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.8, color: P.chassisStroke });
      ctx
        .circle(x(48), y(48), 9.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .circle(x(48), y(48), 5.5)
        .fill({ color: P.glowWarm })
        .stroke({ width: 1.3, color: P.accentOrange });
    },
  },
  {
    id: 'moulding_unit',
    category: 'basic_production',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      ctx
        .roundRect(x(34), y(19), 28, 58, 4)
        .fill({ color: P.armorMid })
        .stroke({ width: 1.05, color: P.mechStroke });
      ctx.rect(x(39), y(28), 18, 40).fill({ color: P.accentYellow, alpha: 0.78 });
      ctx.rect(x(45), y(28), 6, 40).fill({ color: P.mechDeep });
      ctx
        .poly(pts([18, 30, 39, 30, 39, 66, 18, 66, 18, 58, 11, 58, 11, 38, 18, 38]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .poly(pts([78, 30, 57, 30, 57, 66, 78, 66, 78, 58, 85, 58, 85, 38, 78, 38]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx.roundRect(x(14), y(41), 5, 14, 1).fill({ color: P.armorDark });
      ctx.roundRect(x(77), y(41), 5, 14, 1).fill({ color: P.armorDark });
      ctx
        .circle(x(48), y(48), 14)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx
        .circle(x(48), y(48), 10.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1, color: P.chassisStroke });
      ctx
        .circle(x(48), y(48), 6.5)
        .fill({ color: P.chassisInner })
        .stroke({ width: 1, color: P.accentOrange });
    },
  },
  {
    id: 'seed_picking_unit',
    category: 'basic_production',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      ctx
        .roundRect(x(22), y(70), 88, 62, 3.5)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.15, color: P.mechStroke });
      for (let i = 0; i < 4; i++) {
        const ry = 76 + i * 14;
        ctx
          .roundRect(x(28), y(ry), 76, 9.5, 2)
          .fill({ color: P.armorDark })
          .stroke({ width: 0.75, color: P.mechStroke });
        for (let j = 0; j < 5; j++) {
          ctx.circle(x(37 + j * 14.5), y(ry + 4.8), 3.1).fill({ color: P.foliageMid });
          ctx.circle(x(38 + j * 14.5), y(ry + 4.2), 1.6).fill({ color: P.foliageLight });
        }
      }
      ctx
        .roundRect(x(118), y(68), 24, 68, 2.5)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1, color: P.mechStroke });
      ctx.roundRect(x(127), y(76), 7, 46, 1.5).fill({ color: P.accentYellow });
      ctx
        .roundRect(x(18), y(134), 96, 6, 2)
        .fill({ color: P.accentYellow })
        .stroke({ width: 0.85, color: 0x854d0e });
      ctx
        .roundRect(x(18), y(20), 94, 48, 8)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.25, color: P.mechStroke });
      ctx
        .roundRect(x(108), y(24), 34, 40, 4)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx.rect(x(118), y(24), 6, 40).fill({ color: P.mechDeep });
      ctx.roundRect(x(88), y(26), 5.5, 34, 1.2).fill({ color: P.accentYellow });
      ctx
        .roundRect(x(24), y(34), 28, 20, 4)
        .fill({ color: P.chassisInner })
        .stroke({ width: 0.9, color: P.chassisStroke });
      ctx
        .poly(pts([43, 44, 48, 40, 48, 48]))
        .stroke({ width: 1.4, color: P.accentOrange, join: 'round' });
    },
  },
  {
    id: 'planting_unit',
    category: 'basic_production',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      ctx
        .roundRect(x(18), y(22), 124, 116, 4)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.15, color: P.mechStroke });
      for (const [bx, by, bw, bh] of [
        [28, 36, 48, 28],
        [82, 36, 48, 28],
        [28, 96, 48, 28],
        [82, 96, 48, 28],
      ]) {
        ctx
          .roundRect(x(bx), y(by), bw, bh, 3)
          .fill({ color: P.soilDark })
          .stroke({ width: 1, color: P.mechStroke });
        for (const px of [bx + 14, bx + 34]) {
          const py = by + bh / 2;
          ctx.circle(x(px), y(py), 8.2).fill({ color: P.foliageDark });
          ctx.circle(x(px - 2), y(py - 2), 5.6).fill({ color: P.foliageMid });
          ctx.circle(x(px + 2.5), y(py + 1.5), 4.6).fill({ color: P.foliageMid });
          ctx.circle(x(px), y(py), 3.2).fill({ color: P.foliageLight });
        }
      }
      ctx
        .roundRect(x(22), y(70), 116, 20, 3)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx
        .roundRect(x(34), y(74.5), 68, 11, 2)
        .fill({ color: P.chassisInner })
        .stroke({ width: 0.85, color: P.chassisStroke });
      ctx
        .roundRect(x(106), y(26), 18, 108, 3)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx.roundRect(x(109), y(70), 12, 20, 2).fill({ color: P.armorDark });
      ctx
        .circle(x(22), y(80), 9)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx.circle(x(22), y(80), 4).fill({ color: P.armorMid });
    },
  },
  {
    id: 'waste_treatment_unit',
    category: 'basic_production',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight, ringRadius: 34 },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      // 矩形白灰滤化机身 + 标志性中央黄色散热栅（还原 waste_treatment_unit.webp）
      ctx
        .roundRect(x(16), y(22), 64, 52, 4)
        .fill({ color: P.armorMid })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .roundRect(x(23), y(30), 50, 36, 5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx
        .roundRect(x(26), y(38), 44, 20, 2.5)
        .fill({ color: P.armorDark })
        .stroke({ width: 1, color: P.mechStroke });
      ctx
        .roundRect(x(42), y(42), 24, 12, 1.5)
        .fill({ color: P.accentYellow })
        .stroke({ width: 0.8, color: 0x854d0e });
      // 右侧排气白口
      ctx
        .roundRect(x(70), y(41), 16, 14, 2)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.95, color: P.mechStroke });
    },
  },
];
