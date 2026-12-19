/**
 * 物品图标采样色：将 RGBA 像素按 alpha 加权平均为不透明 RGB 色值。
 */

/** 忽略近乎透明的抗锯齿边缘，避免采样色被 icon 的透明背景冲淡。 */
const MIN_ALPHA = 64;

/**
 * 计算 RGBA 像素数组的加权平均颜色，返回 `0xRRGGBB`。
 * 没有任何达到透明度阈值的像素时返回 `null`，由调用方回退到分类色。
 */
export function averageSampledColor(pixels: ArrayLike<number>): number | null {
  let r = 0;
  let g = 0;
  let b = 0;
  let weight = 0;
  for (let i = 0; i + 3 < pixels.length; i += 4) {
    const alpha = pixels[i + 3];
    if (alpha < MIN_ALPHA) continue;
    const w = alpha / 255;
    r += pixels[i] * w;
    g += pixels[i + 1] * w;
    b += pixels[i + 2] * w;
    weight += w;
  }
  if (weight <= 0) return null;
  const channel = (value: number) =>
    Math.max(0, Math.min(255, Math.round(value / weight)));
  return (channel(r) << 16) | (channel(g) << 8) | channel(b);
}

/** 物品近景底色：将基础色与白色等量混合（默认 50% 白 / 50% 基础色）。 */
export function mixColorWithWhite(color: number, whiteRatio = 0.5): number {
  const ratio = Math.max(0, Math.min(1, whiteRatio));
  const mix = (channel: number) =>
    Math.round(channel * (1 - ratio) + 255 * ratio);
  return (
    (mix((color >> 16) & 0xff) << 16) |
    (mix((color >> 8) & 0xff) << 8) |
    mix(color & 0xff)
  );
}


/** 物品描边色：将黑色与基础色等量叠加（默认 50% 黑 / 50% 基础色）。 */
export function mixColorWithBlack(color: number, blackRatio = 0.5): number {
  const ratio = Math.max(0, Math.min(1, blackRatio));
  const keep = 1 - ratio;
  const mix = (channel: number) => Math.round(channel * keep);
  return (
    (mix((color >> 16) & 0xff) << 16) |
    (mix((color >> 8) & 0xff) << 8) |
    mix(color & 0xff)
  );
}
