/**
 * 在途物品的图标纹理按需缓存与低分辨率平均色采样器。
 */

import { Assets, type Texture } from 'pixi.js';
import { ITEM_MAP } from '@/domain/catalog/data';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import {
  averageSampledColor,
  mixColorWithBlack,
  mixColorWithWhite,
} from '@/domain/view/itemColor';
import { resolveItemDotColor } from '@/domain/view/palette';

/** 近景底色与描边的混合比例：各 50% 白 / 黑 + 50% 基础色。 */
const ITEM_SURFACE_WHITE_RATIO = 0.5;
const ITEM_BORDER_BLACK_RATIO = 0.5;

type TextureCacheEntry = Texture | 'loading' | 'failed';
const textureCache = new Map<string, TextureCacheEntry>();
let textureRevision = 0;

const sampledItemColors = new Map<string, number>();
const sampledItemFailed = new Set<string>();
const samplingItem = new Set<string>();
let sampleRevision = 0;

/** 返回当前图标纹理缓存版本号（每张纹理加载完成时递增）。 */
export function getItemTextureRevision(): number {
  return textureRevision;
}

/** 返回当前图标颜色采样版本号（每次采样完成时递增）。 */
export function getItemSampleRevision(): number {
  return sampleRevision;
}

/** 推导物品的画布兜底色（结合静态目录分类）。 */
export function resolveCatalogItemDotColor(itemId: string): number {
  return resolveItemDotColor(itemId, ITEM_MAP.get(itemId)?.category);
}

/** 异步按需预加载物品图标纹理；尚未就绪时返回 `null` 由调用方回退色块。 */
export function acquireItemTexture(itemId: string): Texture | null {
  const entry = textureCache.get(itemId);
  if (entry === 'loading' || entry === 'failed') return null;
  if (entry) return entry;

  textureCache.set(itemId, 'loading');
  void Assets.load<Texture>(itemIconUrl(itemId))
    .then((tex) => {
      textureCache.set(itemId, tex);
      textureRevision += 1;
    })
    .catch(() => {
      textureCache.set(itemId, 'failed');
    });
  return null;
}

/** 将已加载的物品图标压到 32×32 后采样 alpha 加权平均色。 */
function beginItemColorSample(itemId: string): void {
  if (
    sampledItemColors.has(itemId) ||
    sampledItemFailed.has(itemId) ||
    samplingItem.has(itemId) ||
    typeof Image === 'undefined'
  ) {
    return;
  }
  samplingItem.add(itemId);
  const image = new Image();
  image.decoding = 'async';
  image.onload = () => {
    try {
      const size = 32;
      const canvas = document.createElement('canvas');
      canvas.width = size;
      canvas.height = size;
      const ctx = canvas.getContext('2d', { willReadFrequently: true });
      if (!ctx) throw new Error('无法创建采样画布');
      ctx.drawImage(image, 0, 0, size, size);
      const pixels = ctx.getImageData(0, 0, size, size).data;
      const color = averageSampledColor(pixels);
      if (color === null) sampledItemFailed.add(itemId);
      else sampledItemColors.set(itemId, color);
    } catch {
      sampledItemFailed.add(itemId);
    } finally {
      samplingItem.delete(itemId);
      sampleRevision += 1;
    }
  };
  image.onerror = () => {
    samplingItem.delete(itemId);
    sampledItemFailed.add(itemId);
    sampleRevision += 1;
  };
  image.src = itemIconUrl(itemId);
}

/** 取物品八边形底托的远景 / 近景填充色与统一描边色。 */
export function resolveItemTileColors(itemId: string): {
  farFill: number;
  nearFill: number;
  border: number;
} {
  let base = sampledItemColors.get(itemId);
  if (base === undefined) {
    beginItemColorSample(itemId);
    base = resolveCatalogItemDotColor(itemId);
  }
  return {
    farFill: base,
    nearFill: mixColorWithWhite(base, ITEM_SURFACE_WHITE_RATIO),
    border: mixColorWithBlack(base, ITEM_BORDER_BLACK_RATIO),
  };
}
