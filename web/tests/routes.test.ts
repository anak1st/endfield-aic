import { describe, expect, it } from 'vitest';
import {
  BLUEPRINTS_PATH,
  GALLERY_PATH,
  GAME_PATH,
  PLAN_PATH,
  SETTINGS_PATH,
  blueprintDetailPath,
  resolveRouteKey,
} from '../src/shell/routes';

describe('一级页面路径', () => {
  it('路径常量与详情路径构造保持稳定', () => {
    expect(GAME_PATH).toBe('/');
    expect(BLUEPRINTS_PATH).toBe('/blueprints');
    expect(GALLERY_PATH).toBe('/gallery');
    expect(PLAN_PATH).toBe('/plan');
    expect(SETTINGS_PATH).toBe('/settings');
    expect(blueprintDetailPath('wuling', 'city')).toBe(
      '/blueprints/wuling/city',
    );
  });

  it('路径归类准确区分主页、蓝图库、蓝图详情、图鉴、配方分析与设置', () => {
    expect(resolveRouteKey('/')).toBe('game');
    expect(resolveRouteKey('/blueprints')).toBe('blueprints');
    expect(resolveRouteKey('/blueprints/')).toBe('blueprints');
    expect(resolveRouteKey('/blueprints/wuling/city')).toBe('blueprint_detail');
    expect(resolveRouteKey('/blueprintsx')).toBe('game');
    expect(resolveRouteKey('/gallery')).toBe('gallery');
    expect(resolveRouteKey('/gallery/items')).toBe('gallery');
    expect(resolveRouteKey('/galleryx')).toBe('game');
    expect(resolveRouteKey('/plan')).toBe('plan');
    expect(resolveRouteKey('/plan/wuling')).toBe('plan');
    expect(resolveRouteKey('/planx')).toBe('game');
    expect(resolveRouteKey('/settings')).toBe('settings');
    expect(resolveRouteKey('/settings2')).toBe('game');
  });
});
