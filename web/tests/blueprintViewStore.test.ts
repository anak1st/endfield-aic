import { beforeEach, describe, expect, it } from 'vitest';
import { DEFAULT_LAYERS } from '../src/domain/layers';
import { useBlueprintViewStore } from '../src/store/blueprintViewStore';

describe('蓝图画布视图状态', () => {
  beforeEach(() => {
    useBlueprintViewStore.getState().resetForBaseChange({
      pipes: true,
      gas: true,
      projection: true,
    });
  });

  it('开启管道专注会联动开启管道层，关闭管道层会联动退出管道专注', () => {
    const store = useBlueprintViewStore.getState();

    store.setLayers({ ...DEFAULT_LAYERS, pipe: false, pipeFocus: false });
    store.toggleLayer('pipeFocus');
    expect(useBlueprintViewStore.getState().layers.pipe).toBe(true);
    expect(useBlueprintViewStore.getState().layers.pipeFocus).toBe(true);

    store.toggleLayer('pipe');
    expect(useBlueprintViewStore.getState().layers.pipe).toBe(false);
    expect(useBlueprintViewStore.getState().layers.pipeFocus).toBe(false);
  });

  it('切换至四号谷地能力时重置选中、视角旋转并关闭三种不支持图层', () => {
    const store = useBlueprintViewStore.getState();
    store.setSelection({ type: 'building', index: 3 });
    store.rotateView(1);
    store.toggleLayer('pipeFocus');

    store.resetForBaseChange({
      pipes: false,
      gas: false,
      projection: false,
    });
    const next = useBlueprintViewStore.getState();
    expect(next.selection).toBeNull();
    expect(next.viewRotation).toBe(0);
    expect(next.layers.pipe).toBe(false);
    expect(next.layers.gas).toBe(false);
    expect(next.layers.projection).toBe(false);
    expect(next.layers.pipeFocus).toBe(false);
  });
});
