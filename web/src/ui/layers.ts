/**
 * 覆盖层与悬浮控件的统一 z-index 层阶。
 *
 * 按自底向上的展示次序集中声明，避免不同弹层同时写死 `z-50` 互相遮挡。
 */

export const Z_LAYER = {
  /** 游戏主页与画布内的悬浮按钮或 HUD。 */
  HUD: 'z-20',
  /** ESC 呼出的全屏磁贴主菜单。 */
  MAIN_MENU: 'z-40',
  /** 跨页面全局实体详情弹窗。 */
  ENTITY_DIALOG: 'z-50',
  /** 图鉴素材大图对照灯箱。 */
  LIGHTBOX: 'z-[60]',
  /** 轻提示浮层。 */
  TOOLTIP: 'z-[70]',
} as const;
