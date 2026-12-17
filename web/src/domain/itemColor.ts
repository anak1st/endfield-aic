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
