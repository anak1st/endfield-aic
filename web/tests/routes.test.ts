import { describe, expect, it } from 'vitest';
import {
  GALLERY_PATH,
  GAME_PATH,
  SETTINGS_PATH,
  resolveRouteKey,
} from '../src/shell/routes';

describe('一级页面路径', () => {
  it('路径常量保持稳定', () => {
    expect(GAME_PATH).toBe('/');
    expect(GALLERY_PATH).toBe('/gallery');
    expect(SETTINGS_PATH).toBe('/settings');
  });

  it('路径归类只匹配对应一级页面', () => {
    expect(resolveRouteKey('/')).toBe('game');
    expect(resolveRouteKey('/gallery')).toBe('gallery');
    expect(resolveRouteKey('/gallery/items')).toBe('gallery');
    expect(resolveRouteKey('/galleryx')).toBe('game');
    expect(resolveRouteKey('/settings')).toBe('settings');
    expect(resolveRouteKey('/settings/about')).toBe('settings');
    expect(resolveRouteKey('/settings2')).toBe('game');
  });
});
