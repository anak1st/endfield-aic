/**
 * 终末地集成工业（AIC）单一亮色图纸视觉规范与极简方块色板。
 *
 * 所有颜色与符号均由前端本地维护，不依赖服务端下发任何图片或主题配置。
 * 视觉原则：高克制亮灰纸底 + 锐利直角结构线 + 极细职能色条 + 工业信号黄聚焦点缀。
 */

import type {
  BuildingCategory,
  BuildingMode,
  Direction,
  ItemCategory,
} from '@/domain/model/catalog';

export const CANVAS_PALETTE = {
  /** 画布外围工作台背景（冷静浅灰纸白）。 */
  viewportBg: 0xecedf0,
  /** 基地可建区域纯白图纸底面。 */
  baseSurface: 0xffffff,
  /** 细网格线（1×1）。 */
  gridMinor: 0xe6eaf0,
  /** 中级大格线（5×5）。 */
  gridMajor: 0xcbd2dc,
  /** 区块大格线（10×10，低缩放倍下保持清晰结构基准）。 */
  gridSuper: 0x9aa4b2,
  /** 基地边界外框。 */
  baseBorder: 0x181b20,
  /** 坐标轴刻度文字。 */
  axisText: 0x6b7280,
  /** 界外固定仓库存取线高亮条。 */
  warehouseBus: 0x1f2937,
  warehouseBusAccent: 0xf5c800,

  /** 终末地标志性工业信号黄（选中框、活跃锚点）。 */
  signalYellow: 0xffe100,
  signalStroke: 0x141619,

  /** 地面传送带（还原终末地暖橙光轨 + 通透浅暖带面 + 橙色箭头）。 */
  beltBase: 0xf59e0b,
  beltBorder: 0xd97706,
  beltSurface: 0xfff7ed,
  beltArrow: 0xea580c,

  /** 高架管道静态空管态（极淡冰蓝透明玻璃壁 + 白色镜面高光）。 */
  pipeBase: 0x38bdf8,
  pipeCore: 0xbae6fd,
  pipeHighlight: 0xffffff,
  pipeArrow: 0x0284c7,
  /** 暗管配对虚线弧。 */
  conduitArc: 0x0369a1,

  /** 方案 A · 终末地冷灰白甲建筑矢量核心色板。 */
  chassisFill: 0xd6dce4,
  chassisInner: 0xe7ecf2,
  chassisStroke: 0x64748b,
  cornerLight: 0xeab308,
  cornerCore: 0x22c55e,
  boltFill: 0x475569,
  beltSlotBg: 0x334155,
  beltInBar: 0xf8fafc,
  beltOutBar: 0xfacc15,
  beltArrowSlot: 0xf8fafc,
  armorLight: 0xf8fafc,
  armorMid: 0xcbd5e1,
  armorDark: 0x475569,
  mechDeep: 0x26303d,
  mechStroke: 0x334155,
  accentOrange: 0xf97316,
  accentYellow: 0xeab308,
  glowWarm: 0xfde68a,
  glowCore: 0x86efac,
  foliageDark: 0x3f6212,
  foliageMid: 0x65a30d,
  foliageLight: 0xa3e635,
  soilDark: 0x57534e,

  /** 供电覆盖淡薄层。 */
  powerFill: 0x0ea5e9,
  powerBorder: 0x0284c7,

  /** 气体扩散范围。 */
  gasFill: 0x14b8a6,
  gasBorder: 0x0f766e,

  /** 明 / 晦 / 衡 投影覆盖范围：明为黄、晦为近黑暖灰棕、衡为深蓝绿。 */
  projectionLightFill: 0xfacc15,
  projectionLightBorder: 0xca8a04,
  projectionDarkFill: 0x332b24,
  projectionDarkBorder: 0x171310,
  projectionEquilibriumFill: 0x0f766e,
  projectionEquilibriumBorder: 0x0b4f4a,

  /** 物理端口色彩语义。 */
  portInput: 0x16a34a,
  portOutput: 0xd97706,
  portActivation: 0x0284c7,

  /** 链路追踪高亮（上游青绿、下游琥珀橙）。 */
  traceUpstream: 0x059669,
  traceDownstream: 0xea580c,

  /** 静态异常格与未供电警示红。 */
  errorRed: 0xdc2626,
  disabledFill: 0xe5e7eb,
} as const;

/** 管道流体介质色板（供管道流点与图标采样未就绪时的兜底色使用）。 */
export const FLUID_ITEM_COLORS: Record<string, number> = {
  water_clean: 0x38bdf8,
  water_polluted: 0x64748b,
  acid_precipitation: 0xf59e0b,
  xiranite_liquid: 0x10b981,
  xiranite_heavy_liquid: 0x059669,
  xircon_effluent: 0xa78bfa,
  cuprium_solution: 0xef4444,
  cuprium_red_solution: 0xdc2626,
  inergen: 0x67e8f9,
  xiragen: 0x34d399,
  xiragen_heavy: 0x0d9488,
  cuprium_gas: 0xf97316,
  cuprium_red_gas: 0xea580c,
  cuprium_scorched_gas: 0xb91c1c,
  cuprium_bright_gas_clear: 0xfacc15,
  cuprium_bright_gas_turbid: 0xca8a04,
};

/** 固态物品按官方 4 大分类映射的兜底色。 */
export const CATEGORY_DOT_COLORS: Record<ItemCategory, number> = {
  natural_resource: 0xd97706,
  industrial_product: 0x3b82f6,
  usable_item: 0x16a34a,
  functional_item: 0xeab308,
};

/** 推导任意物品的兜底色（流体按介质色，固体按官方分类色）。 */
export function resolveItemDotColor(
  itemId: string,
  category?: ItemCategory,
): number {
  const fluid = FLUID_ITEM_COLORS[itemId];
  if (fluid !== undefined) return fluid;
  if (category) return CATEGORY_DOT_COLORS[category];
  return CANVAS_PALETTE.signalYellow;
}

/**
 * 生产报表的统一三色：生产用蓝、消耗用黄、消耗超过生产（不足）用橙。
 *
 * 历史曲线在同一坐标系实心叠放两种产耗面积；填充用低饱和纯色加细纹理，
 * 线条和数字用同色系深色，避免大面积高饱和色过于刺眼。
 */
export const PRODUCTION_FLOW_COLORS = {
  production: '#245f93',
  productionFill: '#6da8d8',
  productionText: '#1d4c78',
  consumption: '#876500',
  consumptionFill: '#efcf62',
  consumptionText: '#755a00',
  deficit: '#a1521f',
  deficitFill: '#e78a4d',
  deficitText: '#8e3f14',
} as const;

/** 将画布色板的 `0xRRGGBB` 数值转换为 CSS 十六进制色值，供 DOM 图例与色块复用。 */
export function cssHex(value: number): string {
  return `#${value.toString(16).padStart(6, '0')}`;
}

export interface CategoryStyle {
  label: string;
  /** 极简方块主体浅底色。 */
  fill: number;
  /** 方块描边色。 */
  stroke: number;
  /** 顶部/左侧极细职能识别色条（保持克制、拒绝花哨色块）。 */
  accent: number;
  /** CSS 十六进制，用于右侧图例与微标签。 */
  accentCss: string;
}

export const CATEGORY_STYLES: Record<BuildingCategory, CategoryStyle> = {
  logistics: {
    label: '物流设备',
    fill: 0xf4f5f7,
    stroke: 0x64748b,
    accent: 0x475569,
    accentCss: '#475569',
  },
  resource_extraction: {
    label: '资源开采',
    fill: 0xfafaf9,
    stroke: 0x57534e,
    accent: 0x78716c,
    accentCss: '#78716c',
  },
  warehouse: {
    label: '仓库存取',
    fill: 0xf8fafc,
    stroke: 0x1e293b,
    accent: 0x181b20,
    accentCss: '#181b20',
  },
  basic_production: {
    label: '基础生产',
    fill: 0xfcfcfd,
    stroke: 0x4b5563,
    accent: 0x2563eb,
    accentCss: '#2563eb',
  },
  advanced_manufacturing: {
    label: '合成制造',
    fill: 0xfcfcfd,
    stroke: 0x4b5563,
    accent: 0xd97706,
    accentCss: '#d97706',
  },
  power: {
    label: '电力供应',
    fill: 0xfffef5,
    stroke: 0x4b5563,
    accent: 0xeab308,
    accentCss: '#eab308',
  },
  functional: {
    label: '功能设备',
    fill: 0xf9fafb,
    stroke: 0x4b5563,
    accent: 0x0d9488,
    accentCss: '#0d9488',
  },
  combat_support: {
    label: '战斗辅助',
    fill: 0xf9fafb,
    stroke: 0x6b7280,
    accent: 0x6b7280,
    accentCss: '#6b7280',
  },
};

export function directionZh(dir: Direction): string {
  switch (dir) {
    case 'north':
      return '北 (N)';
    case 'east':
      return '东 (E)';
    case 'south':
      return '南 (S)';
    case 'west':
      return '西 (W)';
  }
}

export function modeZh(mode: BuildingMode): string {
  switch (mode) {
    case 'normal':
      return '基础';
    case 'solid':
      return '固体';
    case 'liquid':
      return '液体';
    case 'gas':
      return '气体';
  }
}

/** 提炼极简方块内展示的紧凑中文短名，保证小尺寸方块也清晰可读。 */
export function shortBuildingName(name: string): string {
  if (name.length <= 4) return name;
  return name
    .replace(/^仓库存取线/, '存取')
    .replace(/^协议/, '')
    .replace(/^管道/, '管')
    .replace(/^物品/, '')
    .replace(/设备$/, '')
    .slice(0, 5);
}
