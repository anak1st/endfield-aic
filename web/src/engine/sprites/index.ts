/**
 * 2D 俯视纯矢量建筑与 1×1 物流功能件渲染统一注册表及 `GraphicsContext` 共享缓存。
 *
 * 按游戏内官方建筑大类解耦组织，完整覆盖全部 53 座地面/固定建筑与 8 项 1×1 物流功能件
 * （其余 2 项连续通道传送带与管道由 `layers/primitives.ts` 渲染，合计 63/63 全量覆盖）。
 */

export { createLogisticsFittingSprite } from './logistics';

import { Graphics, GraphicsContext } from 'pixi.js';
import type { ResolvedBuilding } from '@/domain/layout/geometry';
import { CANVAS_PALETTE, CATEGORY_STYLES } from '@/domain/view/palette';
import { CELL_SIZE } from '../layers/primitives';
import { ADVANCED_MANUFACTURING_VISUALS } from './advancedManufacturing';
import { BASIC_PRODUCTION_VISUALS } from './basicProduction';
import { FUNCTIONAL_VISUALS } from './functional';
import { POWER_VISUALS } from './power';
import {
  applyChassisPreset,
  drawDisabledSlash,
  drawStandardChassis,
} from './presets';
import { RESOURCE_EXTRACTION_VISUALS } from './resourceExtraction';
import { type BuildingVisualDef, createSpriteHelper } from './schema';
import { WAREHOUSE_VISUALS } from './warehouse';

/** 全量建筑视觉定义分组表（按官方大类汇总）。 */
const BUILDING_VISUAL_GROUPS: readonly (readonly BuildingVisualDef[])[] = [
  RESOURCE_EXTRACTION_VISUALS,
  WAREHOUSE_VISUALS,
  BASIC_PRODUCTION_VISUALS,
  ADVANCED_MANUFACTURING_VISUALS,
  POWER_VISUALS,
  FUNCTIONAL_VISUALS,
];

/** 按内部 ID 建立的只读视觉定义查找表。 */
const VISUAL_MAP = new Map<string, BuildingVisualDef>(
  BUILDING_VISUAL_GROUPS.flat().map((v) => [v.id, v]),
);

/** 按 `(buildingId, mode, disabled, unpowered)` 缓存共享 `GraphicsContext`。 */
const buildingContextCache = new Map<string, GraphicsContext>();

/** 判断指定建筑是否具备独立精绘纯矢量定义。 */
export function hasCustomBuildingSprite(buildingId: string): boolean {
  return VISUAL_MAP.has(buildingId);
}

/** 创建建筑纯矢量共享实例（自动按 `b.rot` 旋转并精准居中至世界网格占位）。 */
export function createBuildingSprite(
  b: ResolvedBuilding,
  alpha: number,
): Graphics {
  const key = `${b.def.id}:${b.mode}:${b.disabled ? 1 : 0}:${b.unpowered ? 1 : 0}`;
  let ctx = buildingContextCache.get(key);
  if (!ctx) {
    ctx = new GraphicsContext();
    const helper = createSpriteHelper(ctx, b.def, b.disabled, b.unpowered);
    const visual = VISUAL_MAP.get(b.def.id);
    if (visual) {
      applyChassisPreset(helper, b.def, b.mode, visual.chassis);
      visual.drawCore(helper, b.def, b.mode);
    } else {
      const style = CATEGORY_STYLES[b.def.category];
      drawStandardChassis(helper, b.def, b.mode, style.accent);
      const insetX = Math.min(14, helper.w * 0.2);
      const insetY = Math.min(14, helper.h * 0.2);
      ctx
        .roundRect(
          helper.x(insetX),
          helper.y(insetY),
          Math.max(8, helper.w - insetX * 2),
          Math.max(8, helper.h - insetY * 2),
          3,
        )
        .fill({ color: b.disabled ? 0xe5e7eb : CANVAS_PALETTE.armorLight })
        .stroke({ width: 1, color: CANVAS_PALETTE.mechStroke, alpha: 0.75 });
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
