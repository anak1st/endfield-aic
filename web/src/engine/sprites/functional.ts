/**
 * 官方分类：功能设备纯矢量视觉定义（共 6 座）。
 *
 * 涵盖气体散布机、明晦炉、分影明晦炉及 3 项 1×1 抽象虚拟阵列节点。
 */

import { CANVAS_PALETTE } from '@/domain/view/palette';
import type { BuildingVisualDef, SpriteDrawHelper } from './schema';

const P = CANVAS_PALETTE;

/** 明晦炉 / 分影明晦炉共享八角棱镜炉体核心。 */
function drawLuminanceForgeCore(h: SpriteDrawHelper, isBipolar: boolean): void {
  const { ctx, x, y, pts } = h;

  // 外八角冷灰护座
  ctx
    .poly(pts([50, 19, 110, 19, 141, 50, 141, 110, 110, 141, 50, 141, 19, 110, 19, 50]))
    .fill({ color: P.armorMid })
    .stroke({ width: 1.2, color: P.mechStroke });

  // 中层深灰棱镜腔
  ctx
    .poly(pts([56, 29, 104, 29, 131, 56, 131, 104, 104, 131, 56, 131, 29, 104, 29, 56]))
    .fill({ color: P.armorDark })
    .stroke({
      width: 1.6,
      color: isBipolar ? P.accentOrange : P.armorLight,
    });

  // 标志性亮白厚八角光环
  ctx
    .poly(pts([62, 38, 98, 38, 122, 62, 122, 98, 98, 122, 62, 122, 38, 98, 38, 62]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.25, color: P.mechStroke });

  // 中心菱形深色光学反应井
  ctx
    .poly(pts([80, 52, 108, 80, 80, 108, 52, 80]))
    .fill({ color: P.mechDeep })
    .stroke({ width: 1.4, color: P.armorMid });

  // 四向投射棱镜底座（分影炉带亮黄双极强化卡扣，单侧明晦炉为冷白银色）
  const prismAccent = isBipolar ? P.accentYellow : P.armorLight;
  const prisms: [number, number, number, number][] = [
    [68, 12, 24, 22], // 北
    [126, 68, 22, 24], // 东（主投影侧）
    [68, 126, 24, 22], // 南（分影副投影侧）
    [12, 68, 22, 24], // 西
  ];
  for (const [px, py, pw, ph] of prisms) {
    ctx
      .roundRect(x(px), y(py), pw, ph, 2.5)
      .fill({ color: prismAccent })
      .stroke({ width: 1, color: P.mechStroke });
    ctx
      .roundRect(x(px + 4), y(py + 4), pw - 8, ph - 8, 1.5)
      .fill({ color: P.armorDark });
  }
}

/** 1×1 抽象虚拟阵列节点纯几何印记（无实体机器，对应明/晦/衡三相位）。 */
function drawVirtualArrayCore(
  h: SpriteDrawHelper,
  phase: 'light' | 'dark' | 'eq',
): void {
  const { ctx, x, y, pts } = h;
  const cfg = {
    light: { bg: 0xffffff, border: 0x64748b, glyph: 0x475569 },
    dark: { bg: 0x1e293b, border: 0x0f172a, glyph: 0xf8fafc },
    eq: { bg: 0xecfccb, border: 0x65a30d, glyph: 0x3f6212 },
  }[phase];

  ctx
    .roundRect(x(2), y(2), 28, 28, 4.5)
    .fill({ color: cfg.bg, alpha: 0.92 })
    .stroke({ width: 1.4, color: cfg.border });
  ctx
    .roundRect(x(5.5), y(5.5), 21, 21, 2.5)
    .stroke({ width: 0.85, color: cfg.border, alpha: 0.45 });

  if (phase === 'light') {
    // 「明」几何日轮符
    ctx
      .circle(x(16), y(16), 5.5)
      .stroke({ width: 1.6, color: cfg.glyph });
    ctx.circle(x(16), y(16), 2.1).fill({ color: cfg.glyph });
  } else if (phase === 'dark') {
    // 「晦」几何双菱暗核符
    ctx
      .poly(pts([16, 8.5, 23.5, 16, 16, 23.5, 8.5, 16]))
      .stroke({ width: 1.6, color: cfg.glyph });
    ctx
      .poly(pts([16, 12.2, 19.8, 16, 16, 19.8, 12.2, 16]))
      .fill({ color: cfg.glyph });
  } else {
    // 「衡」几何平衡双环交错符
    ctx.circle(x(13), y(16), 4.5).stroke({ width: 1.5, color: cfg.glyph });
    ctx.circle(x(19), y(16), 4.5).stroke({ width: 1.5, color: cfg.glyph });
  }
}

export const FUNCTIONAL_VISUALS: readonly BuildingVisualDef[] = [
  {
    id: 'gas_dispersing_unit',
    category: 'functional',
    chassis: { kind: 'standard', cornerColor: 0x06b6d4 },
    drawCore: (h) => {
      const { ctx, x, y, pts } = h;
      // 左右标志性修长柔白发光灯条
      ctx
        .roundRect(x(4.5), y(26), 3, 44, 1.5)
        .fill({ color: 0xecfeff })
        .stroke({ width: 0.8, color: 0x0891b2 });
      ctx
        .roundRect(x(88.5), y(26), 3, 44, 1.5)
        .fill({ color: 0xecfeff })
        .stroke({ width: 0.8, color: 0x0891b2 });

      // 八角储气基座 + 穹顶气腔
      ctx
        .poly(pts([27, 14, 69, 14, 82, 27, 82, 69, 69, 82, 27, 82, 14, 69, 14, 27]))
        .fill({ color: P.armorMid })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .circle(x(48), y(48), 32)
        .fill({ color: P.chassisInner })
        .stroke({ width: 0.95, color: P.chassisStroke });

      // 左侧进气导风槽 & 右侧黄色安全阀
      ctx
        .roundRect(x(10), y(38), 22, 20, 2)
        .fill({ color: P.armorDark })
        .stroke({ width: 0.95, color: P.mechStroke });
      ctx
        .roundRect(x(74), y(36), 5.5, 24, 1.5)
        .fill({ color: P.accentYellow })
        .stroke({ width: 0.8, color: 0x854d0e });

      // 上下对称白色压紧扣臂
      ctx
        .roundRect(x(41.5), y(10.5), 13, 18, 2.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.95, color: P.mechStroke });
      ctx
        .roundRect(x(41.5), y(67.5), 13, 18, 2.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 0.95, color: P.mechStroke });

      // 中心白色八角散气罩 + 16 叶径向散气百叶格栅
      ctx
        .poly(pts([37, 21, 59, 21, 75, 37, 75, 59, 59, 75, 37, 75, 21, 59, 21, 37]))
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .circle(x(48), y(48), 19.5)
        .fill({ color: 0xecfeff })
        .stroke({ width: 1.4, color: 0x0891b2 });
      for (let i = 0; i < 16; i++) {
        const a = (i * Math.PI) / 8;
        ctx
          .moveTo(x(48 + Math.cos(a) * 10.5), y(48 + Math.sin(a) * 10.5))
          .lineTo(x(48 + Math.cos(a) * 18.5), y(48 + Math.sin(a) * 18.5));
      }
      ctx.stroke({ width: 0.95, color: 0x0e7490, alpha: 0.55 });
      ctx
        .circle(x(48), y(48), 9.5)
        .fill({ color: P.armorLight })
        .stroke({ width: 1, color: P.mechStroke });
    },
  },
  {
    id: 'forge_of_luminance',
    category: 'functional',
    chassis: { kind: 'standard', cornerColor: P.armorMid },
    drawCore: (h) => drawLuminanceForgeCore(h, false),
  },
  {
    id: 'forge_of_luminance_bipolar',
    category: 'functional',
    chassis: { kind: 'standard', cornerColor: 0x84cc16 },
    drawCore: (h) => drawLuminanceForgeCore(h, true),
  },
  {
    id: 'array_light_t1',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'light'),
  },
  {
    id: 'array_light_t2',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'light'),
  },
  {
    id: 'array_light_t3',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'light'),
  },
  {
    id: 'array_light_t4',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'light'),
  },
  {
    id: 'array_dark_t1',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'dark'),
  },
  {
    id: 'array_dark_t2',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'dark'),
  },
  {
    id: 'array_dark_t3',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'dark'),
  },
  {
    id: 'array_dark_t4',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'dark'),
  },
  {
    id: 'array_equilibrium_t1',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'eq'),
  },
  {
    id: 'array_equilibrium_t2',
    category: 'functional',
    chassis: { kind: 'custom' },
    drawCore: (h) => drawVirtualArrayCore(h, 'eq'),
  },
];
