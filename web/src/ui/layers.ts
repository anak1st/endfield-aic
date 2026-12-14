/**
 * 覆盖层与悬浮控件的统一 z-index 层阶。
 *
 * 按自底向上的展示次序集中声明，避免不同弹层同时写死 `z-50` 互相遮挡。
 */

export const Z_LAYER = {
  /** 表格内吸顶表头，高于普通行内控件但低于 HUD 与弹层。 */
  STICKY_HEADER: 'z-10',
  /** 游戏主页与画布内的悬浮按钮或 HUD。 */
  HUD: 'z-20',
  /** 页面内下拉选择与工具面板 Popover。 */
  POPOVER: 'z-30',
  /** ESC 呼出的全屏磁贴主菜单。 */
  MAIN_MENU: 'z-40',
  /** 跨页面全局统一实体弹窗（承载物品、配方、设备与横向合成树）。 */
  ENTITY_DIALOG: 'z-50',
  /** 弹窗内部弹出的子 Popover（如合成树节点的配方切换面板）。 */
  DIALOG_POPOVER: 'z-[55]',
  /** 图鉴素材大图对照灯箱。 */
  LIGHTBOX: 'z-[60]',
  /** 轻提示浮层。 */
  TOOLTIP: 'z-[70]',
  /** 最小视口守卫。 */
  VIEWPORT_GUARD: 'z-[80]',
} as const;
