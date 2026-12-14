import { beforeEach, describe, expect, it } from 'vitest';
import { useOverlayStore } from '../src/store/overlayStore';

describe('覆盖层状态流转', () => {
  beforeEach(() => {
    useOverlayStore.getState().closeAllOverlays();
  });

  it('蓝图库打开后点击图标选中，进入预览与编辑再退出时保留蓝图库与选中项', () => {
    const store = useOverlayStore.getState();

    store.openBlueprintLibrary();
    expect(useOverlayStore.getState().blueprintLibraryOpen).toBe(true);
    expect(useOverlayStore.getState().selectedBlueprint).toBeNull();

    store.selectBlueprint({ region: 'wuling', zone: 'city' });
    expect(useOverlayStore.getState().selectedBlueprint).toEqual({
      region: 'wuling',
      zone: 'city',
    });

    store.openBlueprintEditor();
    expect(useOverlayStore.getState().blueprintEditorOpen).toBe(true);

    store.closeBlueprintEditor();
    expect(useOverlayStore.getState().blueprintEditorOpen).toBe(false);
    expect(useOverlayStore.getState().blueprintLibraryOpen).toBe(true);
    expect(useOverlayStore.getState().selectedBlueprint).toEqual({
      region: 'wuling',
      zone: 'city',
    });

    store.closeBlueprintLibrary();
    expect(useOverlayStore.getState().blueprintLibraryOpen).toBe(false);
    expect(useOverlayStore.getState().selectedBlueprint).toBeNull();
  });

  it('未选中蓝图且未传目标时，不打开第二层蓝图预览与编辑', () => {
    useOverlayStore.getState().openBlueprintLibrary();
    useOverlayStore.getState().openBlueprintEditor();
    expect(useOverlayStore.getState().blueprintEditorOpen).toBe(false);
  });

  it('直接传目标打开蓝图预览与编辑会同步打开蓝图库并关闭主菜单', () => {
    useOverlayStore.getState().openMenu();
    useOverlayStore
      .getState()
      .openBlueprintEditor({ region: 'wuling', zone: 'city' });
    const state = useOverlayStore.getState();
    expect(state.menuOpen).toBe(false);
    expect(state.blueprintLibraryOpen).toBe(true);
    expect(state.blueprintEditorOpen).toBe(true);
    expect(state.selectedBlueprint).toEqual({ region: 'wuling', zone: 'city' });
  });
});
