/**
 * 一级页面路径与判定。
 */

/** 主界面路径。 */
export const HOME_PATH = '/';

/** 素材图鉴路径。 */
export const GALLERY_PATH = '/gallery';

/** 判断当前路径是否属于图鉴。 */
export function isGalleryPath(pathname: string): boolean {
  return pathname === GALLERY_PATH || pathname.startsWith(`${GALLERY_PATH}/`);
}
