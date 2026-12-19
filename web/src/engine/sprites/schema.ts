/**
 * 2D 俯视纯矢量建筑物件定义模型（镜像 `crates/aic-data/src/buildings/schema.rs` 职责）。
 *
 * 将“建筑视觉物件”拆分为声明式元数据（底盘策略、分类归属、是否可建造图标等）与核心机芯绘制器，
 * 底盘、物理端口槽位、显式管道法兰与禁用态均由统一装配流程自动合成。
 */

import type { GraphicsContext } from 'pixi.js';
import type { BuildingCategory, BuildingDef, BuildingMode } from '@/domain/model/catalog';
import { CELL_SIZE } from '../layers/primitives';

/** 建筑矢量绘制辅助上下文（以左上角像素坐标 `0..w, 0..h` 自动换算至建筑中心原点）。 */
export interface SpriteDrawHelper {
  readonly ctx: GraphicsContext;
  /** 建筑 `0°` 基准总宽（逻辑像素）。 */
  readonly w: number;
  /** 建筑 `0°` 基准总高（逻辑像素）。 */
  readonly h: number;
  /** 左上角局部 X (`0..w`) 转中心原点 X (`-w/2..+w/2`)。 */
  readonly x: (lx: number) => number;
  /** 左上角局部 Y (`0..h`) 转中心原点 Y (`-h/2..+h/2`)。 */
  readonly y: (ly: number) => number;
  /** 左上角局部多边形顶点数组 `[x0, y0, ...]` 转中心原点数组。 */
  readonly pts: (coords: number[]) => number[];
  /** 是否处于禁用态。 */
  readonly disabled: boolean;
  /** 是否处于缺电告警态。 */
  readonly unpowered: boolean;
}

/**
 * 建筑底盘构造策略：
 * - `standard`：数据驱动冷灰金属底盘（自动生成传送带槽位、显式管道法兰、四角灯条与螺栓）；
 * - `x_legs`：X 形四角圆盘支撑脚骨架（自动在对应边界生成显式管道法兰，适用于泵/罐/暗管/废料处理机等）；
 * - `custom`：完全自定义外轮廓（适用于 3×1 存/取货口、存取线基段、净水节点、1×1 虚拟阵列等）。
 */
export type ChassisSpec =
  | {
      readonly kind: 'standard';
      /** 四角折角灯条颜色（默认信号暖黄）。 */
      readonly cornerColor?: number;
      /** 存在传送带接口一侧的内缩像素（默认 9.5）。 */
      readonly beltInset?: number;
    }
  | {
      readonly kind: 'x_legs';
      /** 支腿外环光圈颜色（`null` 表示不绘外光环）。 */
      readonly ringColor?: number | null;
      /** 中心圆环半径（默认按 min(w,h) 推导）。 */
      readonly ringRadius?: number;
    }
  | {
      readonly kind: 'custom';
    };

/** 单个建筑的纯矢量视觉物件声明。 */
export interface BuildingVisualDef {
  /** 对应 `aic-data` 内部 `snake_case` 建筑 ID。 */
  readonly id: string;
  /** 游戏内官方建筑分类（用于目录内聚与自检对齐）。 */
  readonly category: BuildingCategory;
  /** 底盘构造策略。 */
  readonly chassis: ChassisSpec;
  /** 仅负责绘制底盘之上的核心机芯（`custom` 底盘时绘制完整外形）。 */
  readonly drawCore: (
    h: SpriteDrawHelper,
    def: BuildingDef,
    mode: BuildingMode,
  ) => void;
}

/** 构造以建筑几何中心为原点的绘制辅助器。 */
export function createSpriteHelper(
  ctx: GraphicsContext,
  def: BuildingDef,
  disabled: boolean,
  unpowered: boolean,
): SpriteDrawHelper {
  const w = def.width * CELL_SIZE;
  const h = def.height * CELL_SIZE;
  const hw = w / 2;
  const hh = h / 2;
  return {
    ctx,
    w,
    h,
    x: (lx: number) => lx - hw,
    y: (ly: number) => ly - hh,
    pts: (coords: number[]) =>
      coords.map((v, idx) => (idx % 2 === 0 ? v - hw : v - hh)),
    disabled,
    unpowered,
  };
}
