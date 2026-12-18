/**
 * 画布显示偏好：渲染帧率上限保存在浏览器本地存储中，不进入游戏存档与会话。
 *
 * 读取到非法值时回退默认 60 FPS。
 */

import { create } from 'zustand';

/** 设置页可选的渲染帧率档位。 */
export const RENDER_FPS_OPTIONS = [30, 60, 90, 120] as const;

export type RenderFps = (typeof RENDER_FPS_OPTIONS)[number];

/** 未设置过偏好时的默认渲染帧率。 */
export const DEFAULT_RENDER_FPS: RenderFps = 60;

const STORAGE_KEY = 'endfield-aic.render-fps';

/** 判断任意值是否为允许的渲染帧率档位。 */
export function isRenderFps(value: unknown): value is RenderFps {
  return (
    typeof value === 'number' &&
    (RENDER_FPS_OPTIONS as readonly number[]).includes(value)
  );
}

function readStoredRenderFps(): RenderFps {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    const parsed = raw === null ? Number.NaN : Number(raw);
    return isRenderFps(parsed) ? parsed : DEFAULT_RENDER_FPS;
  } catch {
    return DEFAULT_RENDER_FPS;
  }
}

function writeStoredRenderFps(fps: RenderFps): void {
  try {
    localStorage.setItem(STORAGE_KEY, String(fps));
  } catch {
    // 本地存储不可用时只在本会话生效
  }
}

interface DisplayPrefsState {
  /** 画布 ticker 的渲染帧率上限。 */
  renderFps: RenderFps;
  setRenderFps: (fps: RenderFps) => void;
}

export const useDisplayPrefs = create<DisplayPrefsState>((set) => ({
  renderFps: readStoredRenderFps(),
  setRenderFps: (fps) => {
    writeStoredRenderFps(fps);
    set({ renderFps: fps });
  },
}));
