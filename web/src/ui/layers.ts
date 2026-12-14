/**
 * 覆盖层与悬浮控件的统一 z-index 层阶。
 *
 * 按自底向上的展示次序集中声明，避免不同弹窗同时写死 `z-50` 互相遮挡。
 */

export const Z_LAYER = {
  /** 游戏主页与画布内的悬浮按钮或 HUD。 */
  HUD: 'z-20',
  /** 第一层全屏蓝图库悬浮层。 */
  BLUEPRINT_LIBRARY: 'z-30',
  /** 第二层全屏蓝图预览与编辑悬浮层。 */
  BLUEPRINT_EDITOR: 'z-40',
  /** ESC 呼出的全屏主菜单。 */
  MAIN_MENU: 'z-50',
  /** 跨页面全局实体详情弹窗。 */
  ENTITY_DIALOG: 'z-[60]',
  /** 图鉴素材大图对照灯箱。 */
  LIGHTBOX: 'z-[70]',
  /** 轻提示浮层。 */
  TOOLTIP: 'z-[80]',
} as const;
