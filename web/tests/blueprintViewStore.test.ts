/**
 * 蓝图画布视图状态测试：验证切换基地能力时对选中、旋转与图层的整体重置。
 */

import { beforeEach, describe, expect, it } from 'vitest';
import { useBlueprintViewStore } from '../src/store/blueprintViewStore';

describe('蓝图画布视图状态', () => {
  beforeEach(() => {
    useBlueprintViewStore.getState().resetForBaseChange({
      pipes: true,
      gas: true,
      formation: true,
    });
  });

  it('切换至四号谷地能力时重置选中、视角旋转并关闭三种不支持图层', () => {
    const store = useBlueprintViewStore.getState();
    store.setSelection({ type: 'building', index: 3 });
    store.rotateView(1);
    store.toggleLayer('pipeFocus');

    store.resetForBaseChange({
      pipes: false,
      gas: false,
      formation: false,
    });
    const next = useBlueprintViewStore.getState();
    expect(next.selection).toBeNull();
    expect(next.viewRotation).toBe(0);
    expect(next.layers.pipe).toBe(false);
    expect(next.layers.gas).toBe(false);
    expect(next.layers.formation).toBe(false);
    expect(next.layers.pipeFocus).toBe(false);
  });
});
