/**
 * 官方分类：仓库存取建筑纯矢量视觉定义（共 14 座）。
 *
 * 涵盖主/次协议核心、协议储存箱、存取线源桩/基段、仓库存/取货口、
 * 4 款暗管出入口、储液罐、储气罐与重建供应端口。
 */

import { CANVAS_PALETTE } from '@/domain/view/palette';
import { drawPipeFlange } from './presets';
import type { BuildingVisualDef, SpriteDrawHelper } from './schema';

const P = CANVAS_PALETTE;

/** 单口暗管入口 / 出口共享机身（X 支腿 + 白顶管阀 + 黑弧潜地弯管）。 */
function drawSingleConduitCore(h: SpriteDrawHelper, isInlet: boolean): void {
  const { ctx, x, y } = h;
  // 机身基座
  ctx
    .roundRect(x(18), y(27), 60, 42, 4)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: P.mechStroke });

  if (isInlet) {
    // 入口：西侧白阀箱 → 东侧潜地深色弯管
    ctx
      .roundRect(x(40), y(36), 44, 24, 12)
      .fill({ color: P.mechDeep })
      .stroke({ width: 1.15, color: P.mechStroke });
    ctx
      .roundRect(x(12), y(34), 32, 28, 3)
      .fill({ color: P.armorLight })
      .stroke({ width: 1.15, color: P.mechStroke });
    ctx
      .roundRect(x(17), y(39), 22, 18, 2)
      .fill({ color: P.armorDark });
  } else {
    // 出口：西侧潜地深色弯管 → 东侧白阀箱
    ctx
      .roundRect(x(12), y(36), 44, 24, 12)
      .fill({ color: P.mechDeep })
      .stroke({ width: 1.15, color: P.mechStroke });
    ctx
      .roundRect(x(52), y(34), 32, 28, 3)
      .fill({ color: P.armorLight })
      .stroke({ width: 1.15, color: P.mechStroke });
    ctx
      .roundRect(x(57), y(39), 22, 18, 2)
      .fill({ color: P.armorDark });
  }
}

/** 多口暗管入口 / 出口（3×5 = 96×160）共享机身。 */
function drawManifoldConduitCore(
  h: SpriteDrawHelper,
  isInlet: boolean,
): void {
  const { ctx, x, y } = h;
  // 上下四锚座 + 胶囊基座
  ctx
    .roundRect(x(10), y(8), 76, 144, 18)
    .fill({ color: P.chassisFill })
    .stroke({ width: 1.2, color: P.mechStroke });
  ctx
    .roundRect(x(16), y(16), 64, 128, 12)
    .fill({ color: P.armorDark })
    .stroke({ width: 1, color: P.mechStroke });
  // 中间白色 X 形加固桁架
  ctx
    .moveTo(x(24), y(58))
    .lineTo(x(72), y(102))
    .moveTo(x(72), y(58))
    .lineTo(x(24), y(102))
    .stroke({ width: 3.5, color: P.armorLight });

  // 双口白阀箱（对齐 y=1 和 y=3 端口中心 cy=48, 112）与 U 形潜地汇流管
  const valveX = isInlet ? 12 : 52;
  const pipeX = isInlet ? 64 : 18;
  // 竖向潜地汇流主干
  ctx
    .roundRect(x(pipeX), y(36), 20, 88, 10)
    .fill({ color: P.mechDeep })
    .stroke({ width: 1.15, color: P.mechStroke });

  for (const cy of [48, 112]) {
    ctx
      .roundRect(x(isInlet ? 38 : 22), y(cy - 10), 38, 20, 4)
      .fill({ color: P.mechDeep })
      .stroke({ width: 1, color: P.mechStroke });
    ctx
      .roundRect(x(valveX), y(cy - 13), 32, 26, 3)
      .fill({ color: P.armorLight })
      .stroke({ width: 1.15, color: P.mechStroke });
    ctx.roundRect(x(valveX + 5), y(cy - 8), 22, 16, 2).fill({ color: P.armorDark });
  }
}

export const WAREHOUSE_VISUALS: readonly BuildingVisualDef[] = [
  {
    id: 'protocol_core',
    category: 'warehouse',
    chassis: { kind: 'standard', cornerColor: P.cornerCore, beltInset: 11 },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      const cx = 144;
      const cy = 144;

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
      ctx
        .roundRect(x(42), y(212), 60, 36, 3.5)
        .fill({ color: P.armorMid })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .roundRect(x(186), y(212), 60, 36, 3.5)
        .fill({ color: P.armorMid })
        .stroke({ width: 1.2, color: P.mechStroke });

      // 巨型倒三角协议基底甲板
      ctx
        .poly(pts([144, 256, 52, 94, 236, 94]))
        .fill({ color: P.armorDark })
        .stroke({ width: 3.4, color: P.armorLight, join: 'round' });
      ctx
        .poly(pts([144, 246, 61, 100, 227, 100]))
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.2, color: P.accentYellow, join: 'round' });
      ctx
        .roundRect(x(109), y(58), 70, 26, 3.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });

      // 三向 120° 协议液压撑臂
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
        .fill({ color: P.glowCore })
        .stroke({ width: 1.8, color: P.cornerCore, join: 'round' });
    },
  },
  {
    id: 'protocol_core_sub',
    category: 'warehouse',
    chassis: { kind: 'standard', cornerColor: P.accentYellow, beltInset: 11 },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      const cx = 144;
      const cy = 144;

      // 四角标志性黄环副塔（还原 protocol_core_sub.webp）
      for (const [tx, ty] of [
        [56, 56],
        [232, 56],
        [56, 232],
        [232, 232],
      ]) {
        ctx
          .circle(x(tx), y(ty), 22)
          .fill({ color: P.armorMid })
          .stroke({ width: 1.4, color: P.mechStroke });
        ctx
          .circle(x(tx), y(ty), 16)
          .fill({ color: P.armorDark })
          .stroke({ width: 2.2, color: P.accentYellow });
      }

      // 中央巨型纯白六叶旋翼伞盖
      ctx
        .circle(x(cx), y(cy), 90)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.6, color: P.mechStroke });
      ctx
        .circle(x(cx), y(cy), 72)
        .stroke({ width: 1.1, color: P.chassisStroke, alpha: 0.45 });
      for (let i = 0; i < 6; i++) {
        const a = (i * Math.PI) / 3;
        ctx
          .moveTo(x(cx + Math.cos(a) * 26), y(cy + Math.sin(a) * 26))
          .lineTo(x(cx + Math.cos(a + 0.25) * 86), y(cy + Math.sin(a + 0.25) * 86));
      }
      ctx.stroke({ width: 2.4, color: P.armorMid, cap: 'round' });
      ctx
        .circle(x(cx), y(cy), 30)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.35, color: P.mechStroke });
      ctx
        .circle(x(cx), y(cy), 12)
        .fill({ color: P.glowWarm })
        .stroke({ width: 1.4, color: P.accentYellow });
    },
  },
  {
    id: 'protocol_stash',
    category: 'warehouse',
    chassis: { kind: 'standard' },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      ctx
        .moveTo(x(21), y(21))
        .lineTo(x(34), y(34))
        .moveTo(x(75), y(21))
        .lineTo(x(62), y(34))
        .moveTo(x(21), y(75))
        .lineTo(x(34), y(62))
        .moveTo(x(75), y(75))
        .lineTo(x(62), y(62))
        .stroke({ width: 3.4, color: P.armorDark, cap: 'round' });
      ctx
        .roundRect(x(30), y(30), 36, 36, 4)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .roundRect(x(34), y(34), 28, 28, 2.5)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.9, color: P.mechStroke });
      ctx.roundRect(x(37), y(40), 22, 19, 1.5).fill({ color: P.armorMid, alpha: 0.55 });
      ctx
        .roundRect(x(43), y(28), 14, 5.5, 1.8)
        .fill({ color: P.accentOrange })
        .stroke({ width: 0.9, color: P.mechStroke });
      ctx
        .roundRect(x(35), y(53), 8, 8, 2)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.85, color: P.mechStroke });
    },
  },
  {
    id: 'warehouse_bus_source',
    category: 'warehouse',
    chassis: { kind: 'custom' },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      // 4×4 = 128×128：亮白外框 + 深灰内井 + 四向接口卡扣 + 中央 3×3 绿光矩阵（还原原图）
      ctx
        .roundRect(x(1.5), y(1.5), 125, 125, 4)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.3, color: P.mechStroke });
      ctx
        .roundRect(x(18), y(18), 92, 92, 4)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.2, color: P.mechStroke });
      // 对角黄/白功能角块
      ctx.roundRect(x(26), y(26), 16, 16, 4).fill({ color: P.glowWarm });
      ctx.roundRect(x(86), y(86), 16, 16, 4).fill({ color: P.glowWarm });
      ctx.roundRect(x(86), y(26), 16, 16, 4).fill({ color: P.armorLight });
      ctx.roundRect(x(26), y(86), 16, 16, 4).fill({ color: P.armorLight });
      // 四向存取线接口卡舌
      for (const [px, py, pw, ph] of [
        [56, 3, 16, 22],
        [56, 103, 16, 22],
        [3, 56, 22, 16],
        [103, 56, 22, 16],
      ]) {
        ctx
          .roundRect(x(px), y(py), pw, ph, 2)
          .fill({ color: P.armorMid })
          .stroke({ width: 1, color: P.mechStroke });
      }
      // 中央 3×3 绿光核心方阵
      ctx
        .roundRect(x(46), y(46), 36, 36, 3)
        .fill({ color: P.mechDeep })
        .stroke({ width: 1.1, color: P.mechStroke });
      for (let r = 0; r < 3; r++) {
        for (let c = 0; c < 3; c++) {
          ctx
            .rect(x(50 + c * 9.5), y(50 + r * 9.5), 8, 8)
            .fill({ color: P.glowCore });
        }
      }
    },
  },
  {
    id: 'warehouse_bus_segment',
    category: 'warehouse',
    chassis: { kind: 'custom' },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      // 4×8 = 128×256：两侧深灰挂口滑轨 + 中央纯白桥面板 + 双 X 橙标盖板 + 四角绿灯
      ctx
        .roundRect(x(1.5), y(1.5), 125, 253, 3.5)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.25, color: P.mechStroke });
      ctx
        .roundRect(x(22), y(3), 84, 250, 2.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      // 四角绿光定位灯
      for (const [gx, gy] of [
        [5, 6],
        [109, 6],
        [5, 236],
        [109, 236],
      ]) {
        ctx
          .roundRect(x(gx), y(gy), 14, 14, 2.5)
          .fill({ color: P.cornerCore })
          .stroke({ width: 0.8, color: P.mechStroke });
      }
      // 中部双联仓库存取面板（带金色 X 徽标）
      for (const py of [92, 134]) {
        ctx
          .roundRect(x(34), y(py), 60, 30, 3.5)
          .fill({ color: P.chassisInner })
          .stroke({ width: 1.4, color: P.armorDark });
        ctx
          .moveTo(x(58), y(py + 9))
          .lineTo(x(70), y(py + 21))
          .moveTo(x(70), y(py + 9))
          .lineTo(x(58), y(py + 21))
          .stroke({ width: 2.2, color: P.accentYellow, cap: 'round' });
      }
      // 上下两端暖黄徽标块
      ctx.roundRect(x(52), y(18), 24, 14, 3).fill({ color: P.glowWarm });
      ctx.roundRect(x(52), y(224), 24, 14, 3).fill({ color: P.glowWarm });
    },
  },
  {
    id: 'warehouse_loader',
    category: 'warehouse',
    chassis: { kind: 'custom' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      ctx
        .roundRect(x(1.5), y(1.5), 93, 29, 2.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx.rect(x(2), y(21), 92, 9).fill({ color: P.armorMid });
      ctx
        .roundRect(x(11), y(23), 6, 8, 1)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.7, color: P.mechStroke });
      ctx
        .roundRect(x(79), y(23), 6, 8, 1)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.7, color: P.mechStroke });
      ctx
        .poly(pts([35, 3, 35, 21, 41, 26, 55, 26, 61, 21, 61, 3]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .rect(x(37), y(1), 22, 7.5)
        .fill({ color: P.beltSlotBg })
        .stroke({ width: 0.8, color: P.mechStroke });
      ctx.rect(x(38.5), y(1.2), 19, 2.2).fill({ color: P.beltInBar });
      ctx
        .poly(pts([41, 11, 55, 11, 48, 22.5]))
        .fill({ color: P.glowWarm })
        .stroke({ width: 1.7, color: P.accentYellow, join: 'round' });
    },
  },
  {
    id: 'warehouse_unloader',
    category: 'warehouse',
    chassis: { kind: 'custom' },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      ctx
        .roundRect(x(1.5), y(1.5), 93, 29, 2.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
      ctx.rect(x(2), y(2), 92, 9).fill({ color: P.armorMid });
      ctx
        .roundRect(x(11), y(1), 6, 8, 1)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.7, color: P.mechStroke });
      ctx
        .roundRect(x(79), y(1), 6, 8, 1)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.7, color: P.mechStroke });
      ctx.rect(x(4), y(22.5), 29, 4.2).fill({ color: P.accentOrange, alpha: 0.85 });
      ctx.rect(x(63), y(22.5), 29, 4.2).fill({ color: P.accentOrange, alpha: 0.85 });
      ctx
        .poly(pts([35, 29, 35, 11, 41, 6, 55, 6, 61, 11, 61, 29]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .rect(x(37), y(23.5), 22, 7.5)
        .fill({ color: P.beltSlotBg })
        .stroke({ width: 0.8, color: P.mechStroke });
      ctx.rect(x(38.5), y(28.5), 19, 2.2).fill({ color: P.beltOutBar });
      ctx
        .poly(pts([41, 10.5, 55, 10.5, 48, 22]))
        .fill({ color: 0xffedd5 })
        .stroke({ width: 1.8, color: P.accentOrange, join: 'round' });
    },
  },
  {
    id: 'conduit_inlet',
    category: 'warehouse',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight, ringRadius: 34 },
    drawCore: (h) => drawSingleConduitCore(h, true),
  },
  {
    id: 'conduit_outlet',
    category: 'warehouse',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight, ringRadius: 34 },
    drawCore: (h) => drawSingleConduitCore(h, false),
  },
  {
    id: 'conduit_inlet_manifold',
    category: 'warehouse',
    chassis: { kind: 'custom' },
    drawCore: (h, def) => {
      drawManifoldConduitCore(h, true);
      for (const p of def.ports) drawPipeFlange(h, p);
    },
  },
  {
    id: 'conduit_outlet_manifold',
    category: 'warehouse',
    chassis: { kind: 'custom' },
    drawCore: (h, def) => {
      drawManifoldConduitCore(h, false);
      for (const p of def.ports) drawPipeFlange(h, p);
    },
  },
  {
    id: 'tank_liquid',
    category: 'warehouse',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight, ringRadius: 34 },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      // 圆形透明液罐顶盖 + 四斜橙筋（还原 tank_liquid.webp）
      ctx
        .circle(x(48), y(48), 29)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .circle(x(48), y(48), 21.5)
        .fill({ color: 0xe0f2fe })
        .stroke({ width: 1.6, color: P.pipeBase });
      for (const deg of [45, 135, 225, 315]) {
        const a = (deg * Math.PI) / 180;
        ctx
          .moveTo(x(48 + Math.cos(a) * 10), y(48 + Math.sin(a) * 10))
          .lineTo(x(48 + Math.cos(a) * 21), y(48 + Math.sin(a) * 21));
      }
      ctx.stroke({ width: 2, color: P.accentOrange, cap: 'round' });
      ctx
        .circle(x(48), y(48), 10)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.15, color: P.mechStroke });
    },
  },
  {
    id: 'tank_gas',
    category: 'warehouse',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight, ringRadius: 34 },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      // 八角亮白高压护框 + 居中六边发光气阀（还原 tank_gas.webp，一眼区分圆储液罐）
      ctx
        .poly(pts([32, 20, 64, 20, 76, 32, 76, 64, 64, 76, 32, 76, 20, 64, 20, 32]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.25, color: P.mechStroke });
      ctx
        .poly(pts([36, 28, 60, 28, 68, 48, 60, 68, 36, 68, 28, 48]))
        .fill({ color: P.armorDark })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .poly(pts([40, 34, 56, 34, 62, 48, 56, 62, 40, 62, 34, 48]))
        .fill({ color: P.armorMid })
        .stroke({ width: 1.6, color: P.glowWarm });
      ctx
        .circle(x(48), y(48), 7.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1, color: P.mechStroke });
    },
  },
  {
    id: 'rebuilding_supply_port',
    category: 'warehouse',
    chassis: { kind: 'standard', cornerColor: P.armorMid },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      // 菱形亮白交付框 + 四向压杆（还原 rebuilding_supply_port.webp）
      ctx
        .poly(pts([48, 17, 79, 48, 48, 79, 17, 48]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.3, color: P.mechStroke, join: 'round' });
      ctx
        .poly(pts([48, 25, 71, 48, 48, 71, 25, 48]))
        .fill({ color: P.armorDark })
        .stroke({ width: 1, color: P.mechStroke });
      ctx
        .poly(pts([48, 33, 63, 48, 48, 63, 33, 48]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .moveTo(x(48), y(20))
        .lineTo(x(48), y(33))
        .moveTo(x(48), y(63))
        .lineTo(x(48), y(76))
        .moveTo(x(20), y(48))
        .lineTo(x(33), y(48))
        .moveTo(x(63), y(48))
        .lineTo(x(76), y(48))
        .stroke({ width: 2.5, color: P.armorDark });
    },
  },
];
