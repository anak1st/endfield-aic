/**
 * 画布图层可见性规则测试：覆盖默认值、地区能力、供电专注与管道专注联动。
 */

import { describe, expect, it } from 'vitest';
import {
  DEFAULT_LAYERS,
  normalizeLayers,
  powerFocusLayers,
  defaultLayersFor,
  toggleLayerVisibility,
} from '../src/domain/layout/layers';

describe('管道专注与图层联动', () => {
  it('默认开启管道、环境气体与明晦投影，只看供电时全部关闭', () => {
    expect(DEFAULT_LAYERS.pipe).toBe(true);
    expect(DEFAULT_LAYERS.gas).toBe(true);
    expect(DEFAULT_LAYERS.formation).toBe(true);
    expect(powerFocusLayers().power).toBe(true);
    expect(powerFocusLayers().pipe).toBe(false);
    expect(powerFocusLayers().gas).toBe(false);
    expect(powerFocusLayers().formation).toBe(false);
  });

  it('四号谷地的默认模式关闭管道、环境气体与明晦投影', () => {
    const layers = defaultLayersFor({
      pipes: false,
      gas: false,
      formation: false,
    });
    expect(layers.ground).toBe(true);
    expect(layers.pipe).toBe(false);
    expect(layers.gas).toBe(false);
    expect(layers.formation).toBe(false);
    expect(layers.pipeFocus).toBe(false);
  });

  it('开启管道专注会同时打开管道层', () => {
    const next = toggleLayerVisibility(
      { ...DEFAULT_LAYERS, pipe: false, pipeFocus: false },
      'pipeFocus',
    );
    expect(next.pipe).toBe(true);
    expect(next.pipeFocus).toBe(true);
  });

  it('关闭管道层会退出管道专注', () => {
    const next = toggleLayerVisibility(
      { ...DEFAULT_LAYERS, pipe: true, pipeFocus: true },
      'pipe',
    );
    expect(next.pipe).toBe(false);
    expect(next.pipeFocus).toBe(false);
  });

  it('写入无管道图层状态时清除管道专注', () => {
    const next = normalizeLayers({
      ...DEFAULT_LAYERS,
      pipe: false,
      pipeFocus: true,
    });
    expect(next.pipeFocus).toBe(false);
  });
});
