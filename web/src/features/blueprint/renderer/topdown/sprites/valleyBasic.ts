/**
 * 四号谷地基础生产、电力与仓库存取类建筑核心矢量（共 11 座）。
 *
 * 坐标系基准：`CELL_SIZE = 32`，每座建筑均以 `rot = 0°` 绘制。
 */

import { CANVAS_PALETTE } from '@/domain/palette';
import type { BuildingDef, BuildingMode } from '@/domain/types';
import { type SpriteDrawHelper, drawStandardChassis } from './chassis';

const P = CANVAS_PALETTE;

/** 1. 精炼炉 (`refining_unit`, 3×3 = 96×96)：八角护框 + 六边形暖光热炉盖 + 三向熔纹。 */
export function drawRefiningUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y, pts } = h;

  // 八角炉体护框与深色反应腔
  ctx
    .poly(pts([27, 16, 69, 16, 80, 27, 80, 69, 69, 80, 27, 80, 16, 69, 16, 27]))
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .poly(pts([31, 21, 65, 21, 75, 31, 75, 65, 65, 75, 31, 75, 21, 65, 21, 31]))
    .fill({ color: P.mechDeep })
    .stroke({ width: 0.8, color: P.armorMid });

  // 左侧热交换双管支架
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
    .roundRect(x(21), y(43), 10, 10, 1.6)
    .fill({ color: P.armorMid })
    .stroke({ width: 0.9, color: P.mechStroke });

  // 中央六边形发光热熔炉盖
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

  // 右侧橙色温控阀模块
  ctx
    .roundRect(x(70), y(40), 11, 16, 1.8)
    .fill({ color: P.armorDark })
    .stroke({ width: 0.95, color: P.mechStroke });
  ctx.roundRect(x(73.5), y(43), 4.5, 10, 0.8).fill({ color: P.accentOrange });
}

/** 2. 粉碎机 (`shredding_unit`, 3×3 = 96×96)：深腔底座 + 对称倒翼白甲 + 中央竖向粉碎刃槽。 */
export function drawShreddingUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y, pts } = h;

  // 八角深色破碎腔
  ctx
    .poly(pts([24, 21, 72, 21, 80, 29, 80, 69, 72, 77, 24, 77, 16, 69, 16, 29]))
    .fill({ color: P.mechDeep })
    .stroke({ width: 1, color: P.mechStroke });

  // 主体六边框架与下方漏斗
  ctx
    .poly(pts([37, 18, 59, 18, 74, 48, 59, 77, 37, 77, 22, 48]))
    .fill({ color: P.armorMid })
    .stroke({ width: 1.1, color: P.mechStroke });

  // 顶部进料压口
  ctx
    .roundRect(x(40), y(17), 16, 12, 1.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 0.9, color: P.mechStroke });

  // 左右标志性宽翼白色破碎护甲（粉碎机一眼辨识特征）
  ctx
    .poly(pts([44, 28, 16, 51, 22, 62, 40, 62, 44, 54]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.15, color: P.mechStroke, join: 'round' });
  ctx
    .poly(pts([52, 28, 80, 51, 74, 62, 56, 62, 52, 54]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.15, color: P.mechStroke, join: 'round' });

  // 中央竖向粉碎刃轴与小黄标
  ctx
    .roundRect(x(44), y(31), 8, 22, 1.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 0.9, color: P.mechStroke });
  ctx.poly(pts([48, 50, 46, 47, 50, 47])).fill({ color: P.accentYellow });
  ctx
    .poly(pts([41, 62, 55, 62, 51, 71, 45, 71]))
    .fill({ color: P.armorDark })
    .stroke({ width: 0.85, color: P.mechStroke });
}

/** 3. 塑形机 (`moulding_unit`, 3×3 = 96×96)：双滑轨压模甲板 + 黄黑导向轨 + 中央圆冲压头。 */
export function drawMouldingUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y, pts } = h;

  // 上下辅助模具压座
  ctx
    .roundRect(x(34), y(19), 28, 58, 4)
    .fill({ color: P.armorMid })
    .stroke({ width: 1.05, color: P.mechStroke });

  // 标志性黄黑竖向压模导轨条
  ctx.rect(x(39), y(28), 18, 40).fill({ color: P.accentYellow, alpha: 0.78 });
  ctx.rect(x(45), y(28), 6, 40).fill({ color: P.mechDeep });

  // 左右对称大型白色冲压滑块
  ctx
    .poly(pts([18, 30, 39, 30, 39, 66, 18, 66, 18, 58, 11, 58, 11, 38, 18, 38]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .poly(pts([78, 30, 57, 30, 57, 66, 78, 66, 78, 58, 85, 58, 85, 38, 78, 38]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });

  // 两侧暗灰夹紧块
  ctx.roundRect(x(14), y(41), 5, 14, 1).fill({ color: P.armorDark });
  ctx.roundRect(x(77), y(41), 5, 14, 1).fill({ color: P.armorDark });

  // 中央圆形精密压模主轴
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
}

/** 4. 配件机 (`fitting_unit`, 3×3 = 96×96)：菱形深灰加工台 + 左右夹持臂 + 中心圆环转轴。 */
export function drawFittingUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y, pts } = h;

  // 四角斜向固定筋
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

  // 十字宽白基座外壳
  ctx
    .poly(
      pts([
        40, 22, 56, 22, 62, 32, 78, 32, 83, 38, 83, 58, 78, 64, 62, 64, 56, 74,
        40, 74, 34, 64, 18, 64, 13, 58, 13, 38, 18, 32, 34, 32,
      ]),
    )
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });

  // 居中深灰八角菱形装配台
  ctx
    .poly(pts([48, 28, 67, 48, 48, 68, 29, 48]))
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });

  // 左右精密送料夹块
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

  // 中心圆形配件加工头 + 四向橙标
  ctx
    .circle(x(48), y(48), 9.5)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.2, color: P.mechStroke });
  ctx
    .circle(x(48), y(48), 5.5)
    .fill({ color: P.glowWarm })
    .stroke({ width: 1.3, color: P.accentOrange });
}

/** 5. 协议储存箱 (`protocol_stash`, 3×3 = 96×96)：四角斜撑 + 中央方箱 + 顶部橙灯条。 */
export function drawProtocolStash(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y } = h;

  // 四角斜向加筋撑杆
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

  // 中央方形储物舱体与亮白护框
  ctx
    .roundRect(x(30), y(30), 36, 36, 4)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.2, color: P.mechStroke });
  ctx
    .roundRect(x(34), y(34), 28, 28, 2.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 0.9, color: P.mechStroke });
  ctx
    .roundRect(x(37), y(40), 22, 19, 1.5)
    .fill({ color: P.armorMid, alpha: 0.55 });

  // 顶部标志性橙光无线上传指示条 + 左下锁扣
  ctx
    .roundRect(x(43), y(28), 14, 5.5, 1.8)
    .fill({ color: P.accentOrange })
    .stroke({ width: 0.9, color: P.mechStroke });
  ctx
    .roundRect(x(35), y(53), 8, 8, 2)
    .fill({ color: P.armorLight })
    .stroke({ width: 0.85, color: P.mechStroke });
}

/** 6. 热能池 (`thermal_bank`, 2×2 = 64×64)：北 2 进槽 + 上下白散热甲 + 中央双极热电芯。 */
export function drawThermalBank(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode, { beltInset: 9.5 });
  const { ctx, x, y, pts } = h;

  // 外方散热护框
  ctx
    .roundRect(x(11), y(15), 42, 42, 3.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });

  // 上下对称亮白散热盖板（各带一枚工业橙指向小三角）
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

  // 中央热能转换核心仓（双圆电极 + 发光白芯）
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
}

/** 7. 供电桩 (`relay_tower`, 2×2 = 64×64)：无大底盘，X 形四支腿 + 标志性暖黄电网光环。 */
export function drawRelayTower(h: SpriteDrawHelper): void {
  const { ctx, x, y, pts, disabled } = h;
  const cx = 32;
  const cy = 32;
  const ringColor = disabled ? 0x9ca3af : P.cornerLight;

  // 物理 2×2 基底轻轮廓框
  ctx
    .roundRect(x(3), y(3), 58, 58, 5)
    .fill({ color: disabled ? P.disabledFill : P.chassisFill })
    .stroke({ width: 1.15, color: P.chassisStroke });

  // X 形四向圆盘支腿
  const legs: [number, number][] = [
    [13, 13],
    [51, 13],
    [13, 51],
    [51, 51],
  ];
  for (const [lx, ly] of legs) {
    ctx
      .moveTo(x(cx), y(cy))
      .lineTo(x(lx), y(ly))
      .stroke({ width: 6.5, color: P.armorLight, cap: 'round' });
    ctx
      .moveTo(x(cx), y(cy))
      .lineTo(x(lx), y(ly))
      .stroke({ width: 4.5, color: P.armorMid, cap: 'round' });
    ctx
      .circle(x(lx), y(ly), 4.6)
      .fill({ color: P.armorLight })
      .stroke({ width: 1, color: P.mechStroke });
    ctx.circle(x(lx), y(ly), 1.8).fill({ color: P.boltFill });
  }

  // 外围标志性暖黄电网光环 + 中心三角塔顶
  ctx
    .circle(x(cx), y(cy), 22.5)
    .stroke({ width: 2.6, color: ringColor });
  ctx
    .circle(x(cx), y(cy), 17.5)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .poly(pts([32, 18, 44, 39, 20, 39]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke, join: 'round' });
  ctx
    .circle(x(cx), y(cy + 1), 4.8)
    .fill({ color: disabled ? 0x9ca3af : P.accentYellow })
    .stroke({ width: 0.95, color: P.mechStroke });
}

/** 8. 仓库取货口 (`warehouse_unloader`, 3×1 = 96×32)：横向白灰仓口 + 亮橙出货带 + 向下橙三角。 */
export function drawWarehouseUnloader(h: SpriteDrawHelper): void {
  const { ctx, x, y, pts } = h;

  // 外横条模块主体（北贴存取线，南侧 (1,0) S 出货）
  ctx
    .roundRect(x(1.5), y(1.5), 93, 29, 2.5)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.15, color: P.mechStroke });
  // 上半浅灰金属顶盖与锚扣
  ctx.rect(x(2), y(2), 92, 9).fill({ color: P.armorMid });
  ctx
    .roundRect(x(11), y(1), 6, 8, 1)
    .fill({ color: P.armorDark })
    .stroke({ width: 0.7, color: P.mechStroke });
  ctx
    .roundRect(x(79), y(1), 6, 8, 1)
    .fill({ color: P.armorDark })
    .stroke({ width: 0.7, color: P.mechStroke });

  // 下缘标志性亮橙出货色条
  ctx.rect(x(4), y(22.5), 29, 4.2).fill({ color: P.accentOrange, alpha: 0.85 });
  ctx.rect(x(63), y(22.5), 29, 4.2).fill({ color: P.accentOrange, alpha: 0.85 });

  // 居中白色出货闸口壳 + 南侧黑色传送带槽
  ctx
    .poly(pts([35, 29, 35, 11, 41, 6, 55, 6, 61, 11, 61, 29]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .rect(x(37), y(23.5), 22, 7.5)
    .fill({ color: P.beltSlotBg })
    .stroke({ width: 0.8, color: P.mechStroke });
  ctx.rect(x(38.5), y(28.5), 19, 2.2).fill({ color: P.beltOutBar });

  // 标志性发光橙色向下三角（指向南出货口）
  ctx
    .poly(pts([41, 10.5, 55, 10.5, 48, 22]))
    .fill({ color: 0xffedd5 })
    .stroke({ width: 1.8, color: P.accentOrange, join: 'round' });
}

/** 9. 仓库存货口 (`warehouse_loader`, 3×1 = 96×32)：横向白灰仓口 + 北入货槽 + 暖黄入仓三角。 */
export function drawWarehouseLoader(h: SpriteDrawHelper): void {
  const { ctx, x, y, pts } = h;

  // 外横条模块主体（北侧 (1,0) N 入货，南贴存取线）
  ctx
    .roundRect(x(1.5), y(1.5), 93, 29, 2.5)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.15, color: P.mechStroke });
  // 下半浅灰金属底座与锚扣
  ctx.rect(x(2), y(21), 92, 9).fill({ color: P.armorMid });
  ctx
    .roundRect(x(11), y(23), 6, 8, 1)
    .fill({ color: P.armorDark })
    .stroke({ width: 0.7, color: P.mechStroke });
  ctx
    .roundRect(x(79), y(23), 6, 8, 1)
    .fill({ color: P.armorDark })
    .stroke({ width: 0.7, color: P.mechStroke });

  // 居中入货闸壳 + 北侧黑色传送带槽
  ctx
    .poly(pts([35, 3, 35, 21, 41, 26, 55, 26, 61, 21, 61, 3]))
    .fill({ color: P.armorLight })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx
    .rect(x(37), y(1), 22, 7.5)
    .fill({ color: P.beltSlotBg })
    .stroke({ width: 0.8, color: P.mechStroke });
  ctx.rect(x(38.5), y(1.2), 19, 2.2).fill({ color: P.beltInBar });

  // 居中暖黄向下入仓三角（由北口指向南侧仓库）
  ctx
    .poly(pts([41, 11, 55, 11, 48, 22.5]))
    .fill({ color: P.glowWarm })
    .stroke({ width: 1.7, color: P.accentYellow, join: 'round' });
}

/** 10. 种植机 (`planting_unit`, 5×5 = 160×160)：双排绿植育苗槽 + 中央白灌溉导轨 + 跨桥机械臂。 */
export function drawPlantingUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y } = h;

  // 外围培养机架暗槽
  ctx
    .roundRect(x(18), y(22), 124, 116, 4)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.15, color: P.mechStroke });

  // 上下两排双联育苗槽（深褐基质 + 清晰绿植冠簇）
  const beds: [number, number, number, number][] = [
    [28, 36, 48, 28],
    [82, 36, 48, 28],
    [28, 96, 48, 28],
    [82, 96, 48, 28],
  ];
  for (const [bx, by, bw, bh] of beds) {
    ctx
      .roundRect(x(bx), y(by), bw, bh, 3)
      .fill({ color: P.soilDark })
      .stroke({ width: 1, color: P.mechStroke });
    // 每槽两簇精致几何绿植
    for (const px of [bx + 14, bx + 34]) {
      const py = by + bh / 2;
      ctx.circle(x(px), y(py), 8.2).fill({ color: P.foliageDark });
      ctx.circle(x(px - 2), y(py - 2), 5.6).fill({ color: P.foliageMid });
      ctx.circle(x(px + 2.5), y(py + 1.5), 4.6).fill({ color: P.foliageMid });
      ctx.circle(x(px), y(py), 3.2).fill({ color: P.foliageLight });
    }
  }

  // 中央亮白灌溉光带导轨
  ctx
    .roundRect(x(22), y(70), 116, 20, 3)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.15, color: P.mechStroke });
  ctx
    .roundRect(x(34), y(74.5), 68, 11, 2)
    .fill({ color: P.chassisInner })
    .stroke({ width: 0.85, color: P.chassisStroke });

  // 右侧跨槽移动机械臂 + 左侧圆泵阀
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
}

/** 11. 采种机 (`seed_picking_unit`, 5×5 = 160×160)：上方白脱粒主舱 + 下方 4 排绿植筛选槽 + 右履带。 */
export function drawSeedPickingUnit(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  drawStandardChassis(h, def, mode);
  const { ctx, x, y, pts } = h;

  // 下方 4 排作物品检筛选舱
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
    // 筛选带上的作物嫩芽点阵
    for (let j = 0; j < 5; j++) {
      ctx
        .circle(x(37 + j * 14.5), y(ry + 4.8), 3.1)
        .fill({ color: P.foliageMid });
      ctx
        .circle(x(38 + j * 14.5), y(ry + 4.2), 1.6)
        .fill({ color: P.foliageLight });
    }
  }

  // 右侧竖向黑色传动链条与铭牌板
  ctx
    .roundRect(x(118), y(68), 24, 68, 2.5)
    .fill({ color: P.mechDeep })
    .stroke({ width: 1, color: P.mechStroke });
  ctx.roundRect(x(127), y(76), 7, 46, 1.5).fill({ color: P.accentYellow });

  // 底部荧光黄张紧压臂
  ctx
    .roundRect(x(18), y(134), 96, 6, 2)
    .fill({ color: P.accentYellow })
    .stroke({ width: 0.85, color: 0x854d0e });

  // 上方标志性大型白色横向滚筒脱粒主舱
  ctx
    .roundRect(x(18), y(20), 94, 48, 8)
    .fill({ color: P.armorLight })
    .stroke({ width: 1.25, color: P.mechStroke });
  // 右侧深色驱动电机组
  ctx
    .roundRect(x(108), y(24), 34, 40, 4)
    .fill({ color: P.armorDark })
    .stroke({ width: 1.1, color: P.mechStroke });
  ctx.rect(x(118), y(24), 6, 40).fill({ color: P.mechDeep });
  // 主舱警示黄竖带与橙色检验三角
  ctx.roundRect(x(88), y(26), 5.5, 34, 1.2).fill({ color: P.accentYellow });
  ctx
    .roundRect(x(24), y(34), 28, 20, 4)
    .fill({ color: P.chassisInner })
    .stroke({ width: 0.9, color: P.chassisStroke });
  ctx
    .poly(pts([43, 44, 48, 40, 48, 48]))
    .stroke({ width: 1.4, color: P.accentOrange, join: 'round' });
}
