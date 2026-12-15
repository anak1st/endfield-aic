/**
 * 页面级路径常量、构造器与路由键判定。
 */

/** 游戏主页路径。 */
export const GAME_PATH = '/';

/** 蓝图库全屏页路径。 */
export const BLUEPRINTS_PATH = '/blueprints';

/** 图鉴全屏页路径。 */
export const GALLERY_PATH = '/gallery';

/** 配方分析全屏页路径。 */
export const PLAN_PATH = '/plan';

/** 设置全屏页路径。 */
export const SETTINGS_PATH = '/settings';

/** 构造指定蓝图预览与编辑页路径（按 `builtin | user` 来源与文件 ID 定位）。 */
export function blueprintDetailPath(source: string, id: string): string {
  return `${BLUEPRINTS_PATH}/${encodeURIComponent(source)}/${encodeURIComponent(id)}`;
}

/** 一级路由视图键。 */
export type RouteKey =
  | 'game'
  | 'blueprints'
  | 'blueprint_detail'
  | 'gallery'
  | 'plan'
  | 'settings';

/** 将当前路径归类到对应的视图键。 */
export function resolveRouteKey(pathname: string): RouteKey {
  if (pathname === BLUEPRINTS_PATH || pathname === `${BLUEPRINTS_PATH}/`) {
    return 'blueprints';
  }
  if (pathname.startsWith(`${BLUEPRINTS_PATH}/`)) {
    return 'blueprint_detail';
  }
  if (pathname === GALLERY_PATH || pathname.startsWith(`${GALLERY_PATH}/`)) {
    return 'gallery';
  }
  if (pathname === PLAN_PATH || pathname.startsWith(`${PLAN_PATH}/`)) {
    return 'plan';
  }
  if (pathname === SETTINGS_PATH || pathname.startsWith(`${SETTINGS_PATH}/`)) {
    return 'settings';
  }
  return 'game';
}
