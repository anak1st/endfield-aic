/**
 * 画布图层开关的初始值与快捷预设。
 *
 * 预设只描述「一次点击打开了哪些层」，不限制用户之后单独开关。
 */

import type { LayerVisibility } from '@/domain/model/viewport';

/** 当前地区或蓝图预览是否具备对应的环境图层能力。 */
export interface LayerCapabilities {
  pipes: boolean;
  gas: boolean;
  formation: boolean;
}

/** 进入基地时的默认图层：地面、高架、环境与阵列区可见，其余按需打开。 */
export const DEFAULT_LAYERS: LayerVisibility = {
  ground: true,
  pipe: true,
  ports: false,
  power: false,
  gas: true,
  formation: true,
  pipeFocus: false,
};

/** 按地区能力生成默认图层；不支持的环境选项保持关闭（界面同时隐藏）。 */
export function defaultLayersFor(capabilities: LayerCapabilities): LayerVisibility {
  return {
    ...DEFAULT_LAYERS,
    pipe: capabilities.pipes,
    gas: capabilities.gas,
    formation: capabilities.formation,
  };
}

/** 只看供电：关闭管道、环境与阵列区，减少遮挡。 */
export function powerFocusLayers(): LayerVisibility {
  return {
    ...DEFAULT_LAYERS,
    pipe: false,
    power: true,
    gas: false,
    formation: false,
  };
}

/** 约束管道专注与管道图层：管道层关闭时同时关闭管道专注。 */
export function normalizeLayers(layers: LayerVisibility): LayerVisibility {
  return layers.pipe ? layers : { ...layers, pipeFocus: false };
}

/** 切换单项图层，并保持管道专注与管道层的依赖关系。 */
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
