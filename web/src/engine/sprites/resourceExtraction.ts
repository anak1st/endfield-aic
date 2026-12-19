/**
 * 官方分类：资源开采建筑纯矢量视觉定义（共 8 座）。
 *
 * 涵盖 3 款矿机、水泵、二型耐酸水泵、给水器、气体收集泵以及世界固定复合设施净水节点（27×3）。
 */

import { CANVAS_PALETTE } from '@/domain/view/palette';
import { drawPipeFlange } from './presets';
import type { BuildingVisualDef, SpriteDrawHelper } from './schema';

const P = CANVAS_PALETTE;

/** 矿机共享核心绘制（区分一型电驱、二型电驱与水驱矿机的特征色与顶盖）。 */
function drawMiningRigCore(
  h: SpriteDrawHelper,
  accent: number,
  isMk2: boolean,
): void {
  const { ctx, x, y } = h;
  // 中心圆形钻井塔座
  ctx
    .circle(x(48), y(48), 28)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.25, color: P.mechStroke });
  // 十字形顶部压紧护架
  ctx
    .roundRect(x(20), y(36), 56, 24, 5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .roundRect(x(36), y(20), 24, 56, 5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: P.mechStroke });
  // 中心深色钻杆核心
  ctx
    .circle(x(48), y(48), 14)
    .fill({ color: P.mechDeep })
    .stroke({ width: 1.2, color: accent });
  ctx
    .circle(x(48), y(48), 6.5)
    .fill({ color: accent })
    .stroke({ width: 1, color: P.armorLight });
  // 右上角标志性竖直工程天线臂
  ctx
    .roundRect(x(60), y(16), 9, 26, 2.5)
    .fill({ color: isMk2 ? P.accentOrange : P.accentYellow })
    .stroke({ width: 0.9, color: P.mechStroke });
}

/** 抽水泵共享核心绘制（西侧外伸探水吸管彻底焊入涡轮本体，零缝隙）。 */
function drawWaterPumpCore(h: SpriteDrawHelper, isAcid: boolean): void {
  const { ctx, x, y } = h;
  const cx = 48;
  const cy = 48;
  const accent = isAcid ? P.accentYellow : P.pipeArrow;

  // 西侧外伸探水吸管（从 -48 伸入涡轮壳内部 +26，零缝隙）
  ctx
    .roundRect(x(-48), y(37), 74, 22, 4)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.15, color: P.mechStroke });
  ctx
    .roundRect(x(-43), y(41.5), 64, 13, 2.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 0.85, color: P.mechStroke });
  // 西端圆形滤水进水头
  ctx
    .circle(x(-43), y(cy), 10.5)
    .fill({ color: P.mechDeep })
    .stroke({ width: 1.15, color: P.mechStroke });
  ctx
    .circle(x(-43), y(cy), 5)
    .fill({ color: accent })
    .stroke({ width: 1, color: P.armorLight });
  // 探水管衔接锁紧套环
  ctx
    .roundRect(x(4), y(34.5), 12, 27, 2)
    .fill({ color: P.armorLight })
    .stroke({ width: 1, color: P.mechStroke });
  ctx
    .roundRect(x(1.5), y(35.5), 4, 25, 1)
    .fill({ color: isAcid ? P.accentOrange : P.accentYellow })
    .stroke({ width: 0.75, color: P.mechStroke });

  // 圆形离心涡轮主体（压在吸管接缝上形成整体机械包裹感）
  ctx
    .circle(x(cx), y(cy), 30)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.2, color: P.mechStroke });
  ctx
    .circle(x(cx), y(cy), 21.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1, color: P.mechStroke });
  for (let i = 0; i < 8; i++) {
    const a = (i * Math.PI) / 4;
    ctx
      .moveTo(x(cx), y(cy))
      .lineTo(x(cx + Math.cos(a) * 19.5), y(cy + Math.sin(a) * 19.5));
  }
  ctx.stroke({ width: 1.8, color: P.armorMid });
  ctx
    .circle(x(cx), y(cy), 9.5)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx.circle(x(cx), y(cy), 4).fill({ color: accent });
}

export const RESOURCE_EXTRACTION_VISUALS: readonly BuildingVisualDef[] = [
  {
    id: 'mining_rig_electric',
    category: 'resource_extraction',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight },
    drawCore: (h) => drawMiningRigCore(h, P.accentYellow, false),
  },
  {
    id: 'mining_rig_electric_mk2',
    category: 'resource_extraction',
    chassis: { kind: 'x_legs', ringColor: P.accentOrange },
    drawCore: (h) => drawMiningRigCore(h, P.accentOrange, true),
  },
  {
    id: 'mining_rig_hydro',
    category: 'resource_extraction',
    chassis: { kind: 'x_legs', ringColor: P.pipeBase },
    drawCore: (h) => drawMiningRigCore(h, P.pipeArrow, false),
  },
  {
    id: 'pump_fluid',
    category: 'resource_extraction',
    chassis: { kind: 'x_legs', ringColor: P.cornerLight, ringRadius: 34 },
    drawCore: (h) => drawWaterPumpCore(h, false),
  },
  {
    id: 'pump_acid_mk2',
    category: 'resource_extraction',
    chassis: { kind: 'x_legs', ringColor: P.accentOrange, ringRadius: 34 },
    drawCore: (h) => drawWaterPumpCore(h, true),
  },
  {
    id: 'fluid_dumper',
    category: 'resource_extraction',
    chassis: { kind: 'x_legs', ringColor: P.accentOrange, ringRadius: 32 },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      // 东侧向外伸出的排液导槽（视觉外伸探向水体）
      ctx
        .roundRect(x(68), y(38), 52, 20, 4)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .roundRect(x(76), y(43), 40, 10, 2)
        .fill({ color: P.pipeCore, alpha: 0.55 });
      // 主体圆形蓄压排液腔
      ctx
        .circle(x(48), y(48), 28)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.2, color: P.mechStroke });
      ctx
        .roundRect(x(26), y(36), 44, 24, 4)
        .fill({ color: P.armorDark })
        .stroke({ width: 1.05, color: P.mechStroke });
      ctx.roundRect(x(34), y(44), 28, 8, 2).fill({ color: P.accentOrange });
    },
  },
  {
    id: 'pump_gas',
    category: 'resource_extraction',
    chassis: { kind: 'x_legs', ringColor: null },
    drawCore: (h) => {
      const { ctx, x, y } = h;
      // 标志性纯白圆穹顶气泵外壳（还原 pump_gas.webp）
      ctx
        .circle(x(48), y(48), 37)
        .fill({ color: P.armorLight })
        .stroke({ width: 1.25, color: P.mechStroke });
      ctx
        .circle(x(48), y(48), 30)
        .fill({ color: P.chassisInner })
        .stroke({ width: 0.9, color: P.chassisStroke });
      // 左侧散热百叶 + 右侧出气接驳座
      for (let i = 0; i < 4; i++) {
        ctx
          .roundRect(x(16), y(39 + i * 5), 6, 3, 0.8)
          .fill({ color: P.armorDark });
      }
      ctx
        .roundRect(x(66), y(39), 22, 18, 2)
        .fill({ color: P.armorLight })
        .stroke({ width: 1, color: P.mechStroke });
      // 中央深灰圆形负压集气阀
      ctx
        .circle(x(48), y(48), 16.5)
        .fill({ color: P.armorMid })
        .stroke({ width: 1.1, color: P.mechStroke });
      ctx
        .circle(x(48), y(48), 11)
        .fill({ color: P.armorDark })
        .stroke({ width: 1, color: P.mechStroke });
      ctx.circle(x(48), y(48), 3).fill({ color: P.mechDeep });
    },
  },
  {
    id: 'water_purifier_node',
    category: 'resource_extraction',
    chassis: { kind: 'custom' },
    drawCore: (h, def) => {
      const { ctx, x, y } = h;
      // 4 组大型白色滤水舱水平阵列（对齐南侧 4 个端口列 x = 1, 9, 17, 25）
      // 物理占地 27×3 (y: 0..96)，滤水舱向北外伸 5 格 (y: -160..0)
      const bayCols = [1, 9, 17, 25];
      for (const col of bayCols) {
        const bx = (col - 1) * 32;
        // 单个 3×8 巨型滤水舱主体（宽 96，高 256，从 y = -160 延至 y = 96）
        ctx
          .roundRect(x(bx + 4), y(-156), 88, 248, 5)
          .fill({ color: P.chassisFill })
          .stroke({ width: 1.25, color: P.mechStroke });
        ctx
          .roundRect(x(bx + 10), y(-146), 76, 212, 4)
          .fill({ color: P.armorLight })
          .stroke({ width: 1.1, color: P.mechStroke });
        // 居中大型竖向深炭灰过滤滚筒
        ctx
          .roundRect(x(bx + 32), y(-126), 32, 174, 6)
          .fill({ color: P.mechDeep })
          .stroke({ width: 1.2, color: P.mechStroke });
        // 滚筒节段卡环
        for (const ry of [-84, -38, 8]) {
          ctx
            .rect(x(bx + 31), y(ry), 34, 4.5)
            .fill({ color: P.armorMid })
            .stroke({ width: 0.7, color: P.mechStroke });
        }
        // 南端橙色压力阀与底部接口舱
        ctx
          .roundRect(x(bx + 6), y(58), 16, 22, 3)
          .fill({ color: P.accentOrange })
          .stroke({ width: 0.9, color: P.mechStroke });
        ctx
          .roundRect(x(bx + 28), y(56), 40, 34, 3)
          .fill({ color: P.armorMid })
          .stroke({ width: 1, color: P.mechStroke });
      }

      // 南侧 4 个物理管道法兰（3 进 1 出）
      for (const p of def.ports) {
        drawPipeFlange(h, p);
      }
    },
  },
];
