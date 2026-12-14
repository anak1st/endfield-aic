import { describe, expect, it } from 'vitest';
import {
  GALLERY_PATH,
  HOME_PATH,
  isGalleryPath,
} from '../src/shell/routes';

describe('一级页面路径', () => {
  it('路径常量保持稳定', () => {
    expect(HOME_PATH).toBe('/');
    expect(GALLERY_PATH).toBe('/gallery');
  });

  it('页面判定只匹配自身', () => {
    expect(isGalleryPath('/gallery')).toBe(true);
    expect(isGalleryPath('/galleryx')).toBe(false);
    expect(isGalleryPath('/')).toBe(false);
  });
});
