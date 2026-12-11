/**
 * 2D 俯视画布纯数学交互辅助：相机适配计算、屏幕坐标↔网格换算与分层命中检测。
 */

import type { Container } from 'pixi.js';
import type { ResolvedBaseLayout } from '@/domain/geometry';
import type { SelectionRef } from '@/domain/types';
import type { HoverInfo, LayerVisibility } from '@/store/workspaceStore';
import { CELL_SIZE } from './layers/primitives';

export const MIN_SCALE = 0.25;
export const MAX_SCALE = 4.5;

/** 计算将完整基地居中适配进视口矩形的目标缩放与平移。 */
export function computeFitCamera(
  viewportW: number,
  viewportH: number,
  layout: ResolvedBaseLayout,
  margin = 56,
): { scale: number; x: number; y: number } {
  const contentW = layout.width * CELL_SIZE;
  const contentH = layout.height * CELL_SIZE;
  const scale = Math.max(
    MIN_SCALE,
    Math.min(
      MAX_SCALE,
      Math.min(
        (viewportW - margin * 2) / contentW,
        (viewportH - margin * 2) / contentH,
      ),
    ),
  );
  return {
    scale,
    x: (viewportW - contentW * scale) / 2,
    y: (viewportH - contentH * scale) / 2,
  };
}

/** 计算聚焦到指定网格坐标中心的目标缩放与平移。 */
export function computeFocusCamera(
  viewportW: number,
  viewportH: number,
  currentScale: number,
  gx: number,
  gy: number,
): { scale: number; x: number; y: number } {
  const scale = Math.max(currentScale, 1.35);
  const cx = (gx + 0.5) * CELL_SIZE;
  const cy = (gy + 0.5) * CELL_SIZE;
  return {
    scale,
    x: viewportW / 2 - cx * scale,
    y: viewportH / 2 - cy * scale,
  };
}

/** 将屏幕指针坐标换算为基地网格坐标（越界返回 null）。 */
export function screenToGridCell(
  clientX: number,
  clientY: number,
  hostRect: DOMRect,
  world: Container,
  layout: ResolvedBaseLayout,
): [number, number] | null {
  const sx = clientX - hostRect.left;
  const sy = clientY - hostRect.top;
  const wx = (sx - world.position.x) / world.scale.x;
  const wy = (sy - world.position.y) / world.scale.y;
  const gx = Math.floor(wx / CELL_SIZE);
  const gy = Math.floor(wy / CELL_SIZE);
  if (gx < 0 || gy < 0 || gx >= layout.width || gy >= layout.height) {
    return null;
  }
  return [gx, gy];
}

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
