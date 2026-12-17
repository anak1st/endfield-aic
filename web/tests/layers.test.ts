import { describe, expect, it } from 'vitest';
import {
  DEFAULT_LAYERS,
  normalizeLayers,
  powerFocusLayers,
  toggleLayerVisibility,
} from '../src/domain/layers';

describe('管道模式与图层联动', () => {
  it('默认开启明晦投影，只看供电时关闭投影', () => {
    expect(DEFAULT_LAYERS.environment).toBe(true);
    expect(powerFocusLayers().power).toBe(true);
    expect(powerFocusLayers().pipe).toBe(false);
    expect(powerFocusLayers().environment).toBe(false);
  });

  it('开启管道模式会同时打开管道层', () => {
    const next = toggleLayerVisibility(
      { ...DEFAULT_LAYERS, pipe: false, pipeFocus: false },
      'pipeFocus',
    );
    expect(next.pipe).toBe(true);
    expect(next.pipeFocus).toBe(true);
  });

  it('关闭管道层会退出管道模式', () => {
    const next = toggleLayerVisibility(
      { ...DEFAULT_LAYERS, pipe: true, pipeFocus: true },
      'pipe',
    );
    expect(next.pipe).toBe(false);
    expect(next.pipeFocus).toBe(false);
  });

  it('写入无管道图层状态时清除管道模式', () => {
    const next = normalizeLayers({
      ...DEFAULT_LAYERS,
      pipe: false,
      pipeFocus: true,
    });
    expect(next.pipeFocus).toBe(false);
  });
});
