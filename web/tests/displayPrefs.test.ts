/**
 * 画布显示偏好：后端配置读取、保存与失败回退的单元测试。
 */

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
  DEFAULT_RENDER_FPS,
  isRenderFps,
  useDisplayPrefs,
} from '@/store/displayPrefsStore';

function jsonResponse(body: unknown, ok = true): Response {
  return {
    ok,
    status: ok ? 200 : 500,
    json: async () => body,
  } as Response;
}

beforeEach(() => {
  useDisplayPrefs.setState({
    renderFps: DEFAULT_RENDER_FPS,
    loaded: false,
    saving: false,
    error: null,
  });
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe('显示偏好', () => {
  it('只接受四档渲染帧率', () => {
    for (const fps of [30, 60, 90, 120]) {
      expect(isRenderFps(fps)).toBe(true);
    }
    expect(isRenderFps(45)).toBe(false);
    expect(isRenderFps('60')).toBe(false);
  });

  it('从后端配置接口读取帧率', async () => {
    const fetchMock = vi.fn().mockResolvedValue(jsonResponse({ render_fps: 90 }));
    vi.stubGlobal('fetch', fetchMock);

    await useDisplayPrefs.getState().load();

    expect(fetchMock).toHaveBeenCalledWith('/api/config', undefined);
    expect(useDisplayPrefs.getState().renderFps).toBe(90);
    expect(useDisplayPrefs.getState().loaded).toBe(true);
    expect(useDisplayPrefs.getState().error).toBeNull();
  });

  it('保存成功后采用后端返回值', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValue(jsonResponse({ render_fps: 120 }));
    vi.stubGlobal('fetch', fetchMock);

    await useDisplayPrefs.getState().setRenderFps(120);

    expect(fetchMock).toHaveBeenCalledWith(
      '/api/config',
      expect.objectContaining({ method: 'PUT' }),
    );
    expect(useDisplayPrefs.getState().renderFps).toBe(120);
    expect(useDisplayPrefs.getState().saving).toBe(false);
    expect(useDisplayPrefs.getState().error).toBeNull();
  });

  it('保存失败时回退到修改前的帧率并给出提示', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => undefined);
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(jsonResponse({ error: '写入失败' }, false)),
    );

    await useDisplayPrefs.getState().setRenderFps(120);

    expect(useDisplayPrefs.getState().renderFps).toBe(DEFAULT_RENDER_FPS);
    expect(useDisplayPrefs.getState().saving).toBe(false);
    expect(useDisplayPrefs.getState().error).toBe(
      '保存画面设置失败，请稍后重试',
    );
  });
});
