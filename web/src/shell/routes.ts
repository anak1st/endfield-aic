/**
 * 页面级路径常量与路由键判定。
 */

/** 游戏主页路径。 */
export const GAME_PATH = '/';

/** 图鉴全屏页路径。 */
export const GALLERY_PATH = '/gallery';

/** 设置全屏页路径。 */
export const SETTINGS_PATH = '/settings';

/** 一级路由视图键。 */
export type RouteKey = 'game' | 'gallery' | 'settings';

/** 将当前路径归类到对应的一级视图键。 */
export function resolveRouteKey(pathname: string): RouteKey {
  if (pathname === GALLERY_PATH || pathname.startsWith(`${GALLERY_PATH}/`)) {
    return 'gallery';
  }
  if (pathname === SETTINGS_PATH || pathname.startsWith(`${SETTINGS_PATH}/`)) {
    return 'settings';
  }
  return 'game';
}
