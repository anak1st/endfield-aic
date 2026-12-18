/**
 * 入口路径归类和二级页面返回策略测试。
 */

import { describe, expect, it } from 'vitest';
import {
  blueprintDetailPath,
  resolveRouteKey,
} from '../src/shell/routes';
import { shouldReturnToMenu } from '../src/store/overlayStore';

const ROUTE_CASES = [
  ['/', 'game'],
  ['/saves', 'saves'],
  ['/saves/', 'saves'],
  ['/savesx', 'game'],
  ['/blueprints', 'blueprints'],
  ['/blueprints/', 'blueprints'],
  ['/blueprints/builtin/wuling_city', 'blueprint_detail'],
  ['/blueprintsx', 'game'],
  ['/gallery', 'gallery'],
  ['/gallery/items', 'gallery'],
  ['/galleryx', 'game'],
  ['/plan', 'plan'],
  ['/plan/wuling', 'plan'],
  ['/planx', 'game'],
  ['/settings', 'settings'],
  ['/settings2', 'game'],
] as const;

const RETURN_CASES = [
  ['saves', 'menu', true],
  ['saves', 'game', false],
  ['saves', null, true],
  ['blueprints', 'menu', true],
  ['blueprints', 'game', false],
  ['blueprints', null, false],
  ['gallery', 'menu', true],
  ['gallery', null, true],
  ['plan', 'menu', true],
  ['plan', 'game', false],
  ['settings', null, true],
] as const;

describe('路径与返回策略', () => {
  it('蓝图详情路径按来源和蓝图 ID 构造', () => {
    expect(blueprintDetailPath('builtin', 'wuling_city')).toBe(
      '/blueprints/builtin/wuling_city',
    );
  });

  it('按前缀边界归类全部入口路径', () => {
    for (const [path, expected] of ROUTE_CASES) {
      expect(resolveRouteKey(path), path).toBe(expected);
    }
  });

  it('按进入来源决定二级页面返回主菜单还是主舞台', () => {
    for (const [page, entryOrigin, expected] of RETURN_CASES) {
      expect(
        shouldReturnToMenu(page, entryOrigin),
        `${page} <- ${entryOrigin}`,
      ).toBe(expected);
    }
  });
});
