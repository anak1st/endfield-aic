/**
 * 官方分类：电力供应建筑纯矢量视觉定义（共 5 座）。
 */

import { CANVAS_PALETTE } from '@/domain/view/palette';
import type { BuildingVisualDef, SpriteDrawHelper } from './schema';

const P = CANVAS_PALETTE;

/** 绘制供电桩主体：深色圆盘 + 三角塔顶 + 中心能量核。 */
function drawDiffuserCore(
  h: SpriteDrawHelper,
  coreColor: number,
  coreStroke: number,
) {
  const { ctx, x, y, pts, disabled } = h;
  ctx
    .circle(x(32), y(32), 17.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .poly(pts([32, 18, 44, 39, 20, 39]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke, join: 'round' });
  ctx
    .circle(x(32), y(33), 4.8)
    .fill({ color: disabled ? 0x9ca3af : coreColor })
    .stroke({ width: 0.95, color: coreStroke });
}

/** 绘制中继器主体：中央塔座 + 三条拉线臂 + 端部绝缘子。 */
function drawRepeaterCore(
  h: SpriteDrawHelper,
  coreColor: number,
  coreStroke: number,
) {
  const { ctx, x, y, disabled } = h;
  const cx = 48;
  const cy = 48;
  // 三条拉线臂与端部绝缘子
  const arms: [number, number][] = [
    [20, 28],
    [76, 28],
    [48, 78],
  ];
  for (const [ax, ay] of arms) {
    ctx
      .moveTo(x(cx), y(cy))
      .lineTo(x(ax), y(ay))
      .stroke({ width: 2, color: P.mechStroke, alpha: 0.9 });
    ctx
      .circle(x(ax), y(ay), 3.4)
      .fill({ color: P.armorLight })
      .stroke({ width: 0.9, color: P.mechStroke });
  }
  // 中央塔座与能量核
  ctx
    .circle(x(cx), y(cy), 15.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .circle(x(cx), y(cy), 10)
    .fill({ color: P.armorLight })
    .stroke({ width: 0.95, color: P.mechStroke });
  ctx
    .circle(x(cx), y(cy), 4.6)
    .fill({ color: disabled ? 0x9ca3af : coreColor })
    .stroke({ width: 0.95, color: coreStroke });
}

export const POWER_VISUALS: readonly BuildingVisualDef[] = [
  {
    id: 'relay_tower',
    category: 'power',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight, ringRadius: 22.5 },
    drawCore: (h) => drawDiffuserCore(h, P.accentYellow, P.mechStroke),
  },
  {
    id: 'relay_tower_xiranite',
    category: 'power',
    chassis: { kind: 'x_legs', ringColor: P.traceUpstream, ringRadius: 22.5 },
    drawCore: (h) => drawDiffuserCore(h, P.glowCore, P.traceUpstream),
  },
  {
    id: 'relay_pole',
    category: 'power',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight, ringRadius: 30 },
    drawCore: (h) => drawRepeaterCore(h, P.accentYellow, P.mechStroke),
  },
  {
    id: 'relay_pole_xiranite',
    category: 'power',
    chassis: { kind: 'x_legs', ringColor: P.traceUpstream, ringRadius: 30 },
    drawCore: (h) => drawRepeaterCore(h, P.glowCore, P.traceUpstream),
  },
  {
    id: 'thermal_bank',
    category: 'power',
    chassis: { kind: 'standard', beltInset: 9.5 },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      // 外方散热护框
      ctx
        .roundRect(x(11), y(15), 42, 42, 3.5)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.1, color: P.mechStroke });

      // 上下对称亮白散热盖板（各带工业橙指向小三角）
      ctx
        .roundRect(x(14), y(17), 36, 12.5, 2)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.95, color: P.mechStroke });
      ctx
        .roundRect(x(14), y(42.5), 36, 12.5, 2)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.95, color: P.mechStroke });
      ctx.poly(pts([32, 22, 30, 19, 34, 19])).fill({ color: P.accentOrange });
      ctx.poly(pts([32, 50, 30, 53, 34, 53])).fill({ color: P.accentOrange });

      // 中央双极热电芯
      ctx
        .roundRect(x(16), y(31), 32, 10, 4)
        .fill({ color: P.mechDeep })
        .stroke({ width: 0.95, color: P.armorMid });
      ctx
        .circle(x(21.5), y(36), 3.1)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.8, color: P.mechStroke });
      ctx
        .circle(x(42.5), y(36), 3.1)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.8, color: P.mechStroke });
      ctx
        .roundRect(x(26.5), y(33.5), 11, 5, 2)
        .fill({ color: P.glowWarm })
        .stroke({ width: 0.9, color: P.accentOrange });
    },
  },
];
