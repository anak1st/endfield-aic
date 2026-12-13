/**
 * 画布图层开关的初始值与快捷预设。
 *
 * 预设只描述「一次点击打开了哪些层」，不限制用户之后单独开关。
 */

import type { LayerVisibility } from './types';

/** 进入基地时的默认图层：地面与高架可见，其余按需打开。 */
export const DEFAULT_LAYERS: LayerVisibility = {
  ground: true,
  pipe: true,
  ports: false,
  power: false,
  environment: false,
  pipeFocus: false,
};

/** 只看管道：保留地面作为参照，并打开端口与管道专注。 */
export function pipeFocusLayers(): LayerVisibility {
  return {
    ...DEFAULT_LAYERS,
    pipe: true,
    ports: true,
    pipeFocus: true,
  };
}

/** 只看供电：关闭管道层以减少遮挡。 */
export function powerFocusLayers(): LayerVisibility {
  return {
    ...DEFAULT_LAYERS,
    pipe: false,
    power: true,
  };
}
