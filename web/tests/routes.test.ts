import { describe, expect, it } from 'vitest';
import {
  BLUEPRINTS_PATH,
  GALLERY_PATH,
  GAME_PATH,
  PLAN_PATH,
  SAVES_PATH,
  SETTINGS_PATH,
  blueprintDetailPath,
  resolveRouteKey,
} from '../src/shell/routes';
import { shouldReturnToMenu } from '../src/store/overlayStore';

describe('一级页面路径', () => {
  it('路径常量与详情路径构造保持稳定', () => {
    expect(GAME_PATH).toBe('/');
    expect(SAVES_PATH).toBe('/saves');
    expect(BLUEPRINTS_PATH).toBe('/blueprints');
    expect(GALLERY_PATH).toBe('/gallery');
    expect(PLAN_PATH).toBe('/plan');
    expect(SETTINGS_PATH).toBe('/settings');
    expect(blueprintDetailPath('builtin', 'wuling_city')).toBe(
      '/blueprints/builtin/wuling_city',
    );
  });

  it('路径归类准确区分主页、存档管理、蓝图库、蓝图详情、图鉴、配方分析与设置', () => {
    expect(resolveRouteKey('/')).toBe('game');
    expect(resolveRouteKey('/saves')).toBe('saves');
    expect(resolveRouteKey('/saves/')).toBe('saves');
    expect(resolveRouteKey('/savesx')).toBe('game');
    expect(resolveRouteKey('/blueprints')).toBe('blueprints');
    expect(resolveRouteKey('/blueprints/')).toBe('blueprints');
    expect(resolveRouteKey('/blueprints/builtin/wuling_city')).toBe(
      'blueprint_detail',
    );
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

  it('页面返回目标严格区分从主菜单进入与从游戏主舞台进入', () => {
    expect(shouldReturnToMenu('saves', 'menu')).toBe(true);
    expect(shouldReturnToMenu('saves', 'game')).toBe(false);
    expect(shouldReturnToMenu('saves', null)).toBe(true);
    expect(shouldReturnToMenu('blueprints', 'menu')).toBe(true);
    expect(shouldReturnToMenu('blueprints', 'game')).toBe(false);
    expect(shouldReturnToMenu('blueprints', null)).toBe(false);
    expect(shouldReturnToMenu('gallery', 'menu')).toBe(true);
    expect(shouldReturnToMenu('gallery', null)).toBe(true);
    expect(shouldReturnToMenu('plan', 'menu')).toBe(true);
    expect(shouldReturnToMenu('plan', 'game')).toBe(false);
    expect(shouldReturnToMenu('settings', null)).toBe(true);
  });
});
