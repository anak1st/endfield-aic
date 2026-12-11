/**
 * 2D 俯视纯矢量建筑渲染注册表与 `GraphicsContext` 共享缓存。
 *
 * - 已完成独立核心机芯绘制的建筑（当前覆盖四号谷地全量 16 座建筑）直接绘制精绘矢量，不再叠加中文文字；
 * - 尚未绘制独立核心机芯的建筑（如武陵专属设备）自动复用方案 A 参数化冷灰白甲底盘 + 端口，等待后续分批补齐。
 */

import { Graphics, GraphicsContext } from 'pixi.js';
import type { ResolvedBuilding } from '@/domain/geometry';
import { CANVAS_PALETTE, CATEGORY_STYLES } from '@/domain/palette';
import type { BuildingDef, BuildingMode } from '@/domain/types';
import { CELL_SIZE } from '../layers/primitives';
import {
  type SpriteDrawHelper,
  createSpriteHelper,
  drawDisabledSlash,
  drawStandardChassis,
} from './chassis';
import {
  drawFillingUnit,
  drawGearAssemblyUnit,
  drawGrindingUnit,
  drawPackagingUnit,
  drawProtocolCore,
} from './valleyAdvanced';
import {
  drawFittingUnit,
  drawMouldingUnit,
  drawPlantingUnit,
  drawProtocolStash,
  drawRefiningUnit,
  drawRelayTower,
  drawSeedPickingUnit,
  drawShreddingUnit,
  drawThermalBank,
  drawWarehouseLoader,
  drawWarehouseUnloader,
} from './valleyBasic';

type BuildingSpriteDrawer = (
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
) => void;

/** 已完成精绘核心机芯的建筑绘制表（第一阶段覆盖四号谷地全量建筑）。 */
const BUILDING_DRAWERS: Record<string, BuildingSpriteDrawer> = {
  refining_unit: drawRefiningUnit,
  shredding_unit: drawShreddingUnit,
  moulding_unit: drawMouldingUnit,
  fitting_unit: drawFittingUnit,
  protocol_stash: drawProtocolStash,
  thermal_bank: drawThermalBank,
  relay_tower: (h) => drawRelayTower(h),
  warehouse_unloader: (h) => drawWarehouseUnloader(h),
  warehouse_loader: (h) => drawWarehouseLoader(h),
  planting_unit: drawPlantingUnit,
  seed_picking_unit: drawSeedPickingUnit,
  grinding_unit: drawGrindingUnit,
  filling_unit: drawFillingUnit,
  packaging_unit: drawPackagingUnit,
  gear_assembly_unit: drawGearAssemblyUnit,
  protocol_core: (h, def, mode) => drawProtocolCore(h, def, mode, false),
  protocol_core_sub: (h, def, mode) => drawProtocolCore(h, def, mode, true),
};

/** 按 `(buildingId, mode, disabled, unpowered)` 缓存共享 `GraphicsContext`。 */
const buildingContextCache = new Map<string, GraphicsContext>();

/** 判断指定建筑是否已具备独立精绘核心矢量。 */
export function hasCustomBuildingSprite(buildingId: string): boolean {
  return buildingId in BUILDING_DRAWERS;
}

/** 未单独绘制机芯的建筑回退：使用方案 A 参数化底盘 + 极简职能色中心框。 */
function drawFallbackBuilding(
  h: SpriteDrawHelper,
  def: BuildingDef,
  mode: BuildingMode,
): void {
  const style = CATEGORY_STYLES[def.category];
  drawStandardChassis(h, def, mode, { cornerColor: style.accent });
  const { ctx, w, h: height, x, y, disabled } = h;
  const insetX = Math.min(14, w * 0.2);
  const insetY = Math.min(14, height * 0.2);
  ctx
    .roundRect(
      x(insetX),
      y(insetY),
      Math.max(8, w - insetX * 2),
      Math.max(8, height - insetY * 2),
      3,
    )
    .fill({ color: disabled ? 0xe5e7eb : CANVAS_PALETTE.armorLight })
    .stroke({
      width: 1,
      color: disabled ? 0x9ca3af : CANVAS_PALETTE.mechStroke,
      alpha: 0.75,
    });
}

/** 创建建筑矢量共享实例（自动按 `b.rot` 旋转并精准居中至世界网格占位）。 */
export function createBuildingSprite(
  b: ResolvedBuilding,
  alpha: number,
): Graphics {
  const key = `${b.def.id}:${b.mode}:${b.disabled ? 1 : 0}:${b.unpowered ? 1 : 0}`;
  let ctx = buildingContextCache.get(key);
  if (!ctx) {
    ctx = new GraphicsContext();
    const helper = createSpriteHelper(ctx, b.def, b.disabled, b.unpowered);
    const drawer = BUILDING_DRAWERS[b.def.id];
    if (drawer) {
      drawer(helper, b.def, b.mode);
    } else {
      drawFallbackBuilding(helper, b.def, b.mode);
    }
    drawDisabledSlash(helper);
    buildingContextCache.set(key, ctx);
  }

  const g = new Graphics(ctx);
  g.position.set(
    (b.x + b.width / 2) * CELL_SIZE,
    (b.y + b.height / 2) * CELL_SIZE,
  );
  g.rotation = (b.rot * Math.PI) / 180;
  g.alpha = alpha;
  return g;
}
