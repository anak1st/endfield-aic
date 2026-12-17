/**
 * 画布图层开关的初始值与快捷预设。
 *
 * 预设只描述「一次点击打开了哪些层」，不限制用户之后单独开关。
 */

import type { LayerVisibility } from './types';

/** 进入基地时的默认图层：地面、高架与明晦投影可见，其余按需打开。 */
export const DEFAULT_LAYERS: LayerVisibility = {
  ground: true,
  pipe: true,
  ports: false,
  power: false,
  environment: true,
  pipeFocus: false,
};

/** 只看供电：关闭管道层与明晦投影，减少遮挡。 */
export function powerFocusLayers(): LayerVisibility {
  return {
    ...DEFAULT_LAYERS,
    pipe: false,
    power: true,
    environment: false,
  };
}

/** 约束管道模式与管道图层：管道层关闭时同时关闭管道模式。 */
export function normalizeLayers(layers: LayerVisibility): LayerVisibility {
  return layers.pipe ? layers : { ...layers, pipeFocus: false };
}

/** 切换单项图层，并保持管道模式与管道层的依赖关系。 */
export function toggleLayerVisibility(
  layers: LayerVisibility,
  key: keyof LayerVisibility,
): LayerVisibility {
  const next = { ...layers, [key]: !layers[key] };
  if (key === 'pipeFocus' && next.pipeFocus) {
    next.pipe = true;
  }
  return normalizeLayers(next);
}
