import { beforeEach, describe, expect, it } from 'vitest';
import { useOverlayStore } from '../src/store/overlayStore';

describe('主菜单覆盖层状态', () => {
  beforeEach(() => {
    useOverlayStore.getState().closeMenu();
  });

  it('支持打开、关闭与切换主菜单', () => {
    expect(useOverlayStore.getState().menuOpen).toBe(false);

    useOverlayStore.getState().openMenu();
    expect(useOverlayStore.getState().menuOpen).toBe(true);

    useOverlayStore.getState().toggleMenu();
    expect(useOverlayStore.getState().menuOpen).toBe(false);

    useOverlayStore.getState().toggleMenu();
    expect(useOverlayStore.getState().menuOpen).toBe(true);

    useOverlayStore.getState().closeMenu();
    expect(useOverlayStore.getState().menuOpen).toBe(false);
  });
});
