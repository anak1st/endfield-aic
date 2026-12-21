/**
 * 画布显示偏好：由后端配置接口读写，持久化在 `<data_dir>/config.json`。
 */

import { create } from 'zustand';
import { fetchAppConfig, updateAppConfig } from '@/services/http/system';

/** 设置页可选的渲染帧率档位。 */
export const RENDER_FPS_OPTIONS = [30, 60, 90, 120] as const;

export type RenderFps = (typeof RENDER_FPS_OPTIONS)[number];

/** 未设置过偏好时的默认渲染帧率。 */
export const DEFAULT_RENDER_FPS: RenderFps = 60;

/** 判断任意值是否为允许的渲染帧率档位。 */
export function isRenderFps(value: unknown): value is RenderFps {
  return (
    typeof value === 'number' &&
    (RENDER_FPS_OPTIONS as readonly number[]).includes(value)
  );
}

interface DisplayPrefsState {
  /** 画布 ticker 的渲染帧率上限。 */
  renderFps: RenderFps;
  /** 是否已完成首次读取。 */
  loaded: boolean;
  /** 是否正在保存到后端。 */
  saving: boolean;
  /** 最近一次读取或保存的错误。 */
  error: string | null;
  /** 从后端读取配置；读取失败时保留默认值并记录错误。 */
  load: () => Promise<void>;
  /** 保存渲染帧率到后端；失败时回退到修改前的值。 */
  setRenderFps: (fps: RenderFps) => Promise<void>;
}

export const useDisplayPrefsStore = create<DisplayPrefsState>((set, get) => ({
  renderFps: DEFAULT_RENDER_FPS,
  loaded: false,
  saving: false,
  error: null,
  load: async () => {
    try {
      const config = await fetchAppConfig();
      if (isRenderFps(config.render_fps)) {
        set({ renderFps: config.render_fps, loaded: true, error: null });
      } else {
        set({
          renderFps: DEFAULT_RENDER_FPS,
          loaded: true,
          error: '画面设置无效，已恢复默认值',
        });
      }
    } catch (err) {
      console.error('读取画面设置失败:', err);
      set({
        loaded: true,
        error: '读取画面设置失败，请稍后重试',
      });
    }
  },
  setRenderFps: async (fps) => {
    const previous = get().renderFps;
    set({ renderFps: fps, saving: true, error: null });
    try {
      const config = await updateAppConfig({ render_fps: fps });
      set({
        renderFps: isRenderFps(config.render_fps) ? config.render_fps : fps,
        saving: false,
      });
    } catch (err) {
      console.error('保存画面设置失败:', err);
      set({
        renderFps: previous,
        saving: false,
        error: '保存画面设置失败，请稍后重试',
      });
    }
  },
}));
