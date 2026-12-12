/**
 * 2D 俯视画布的网格命中检测与悬停摘要构造。
 *
 * 纯相机变换（平移 / 缩放 / 视图旋转）统一见 `camera.ts`，本模块只处理已换算到网格坐标后的语义。
 */

import type { ResolvedBaseLayout } from '@/domain/geometry';
import type { HoverInfo, LayerVisibility, SelectionRef } from '@/domain/types';

/** 按当前可见图层与管道专注优先级执行单元格命中检测。 */
export function hitTestCell(
  layout: ResolvedBaseLayout,
  layers: LayerVisibility,
  gx: number,
  gy: number,
): SelectionRef | null {
  const flat = gy * layout.width + gx;
  const pipeFit = layout.pipeFittingAt[flat];
  const pipeSeg = layout.pipeSegmentAt[flat];
  const groundB = layout.groundBuildingAt[flat];
  const beltSeg = layout.groundBeltAt[flat];

  if (layers.pipeFocus && layers.pipe) {
    if (pipeFit !== -1) return { type: 'building', index: pipeFit };
    if (pipeSeg !== -1) return { type: 'pipe', index: pipeSeg };
    if (groundB !== -1) return { type: 'building', index: groundB };
    if (beltSeg !== -1) return { type: 'belt', index: beltSeg };
    return null;
  }

  if (layers.pipe && pipeFit !== -1) {
    return { type: 'building', index: pipeFit };
  }
  if (layers.ground && groundB !== -1) {
    return { type: 'building', index: groundB };
  }
  if (layers.pipe && pipeSeg !== -1) {
    return { type: 'pipe', index: pipeSeg };
  }
  if (layers.ground && beltSeg !== -1) {
    return { type: 'belt', index: beltSeg };
  }
  return null;
}

/** 从指定格坐标构造状态栏悬停摘要信息。 */
export function buildHoverInfo(
  layout: ResolvedBaseLayout,
  gx: number,
  gy: number,
): HoverInfo {
  const flat = gy * layout.width + gx;
  const bIdx =
    layout.pipeFittingAt[flat] !== -1
      ? layout.pipeFittingAt[flat]
      : layout.groundBuildingAt[flat];
  return {
    x: gx,
    y: gy,
    buildingIndex: bIdx !== -1 ? bIdx : null,
    beltIndex:
      layout.groundBeltAt[flat] !== -1 ? layout.groundBeltAt[flat] : null,
    pipeIndex:
      layout.pipeSegmentAt[flat] !== -1 ? layout.pipeSegmentAt[flat] : null,
  };
}
