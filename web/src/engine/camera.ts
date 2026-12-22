/**
 * 2D 俯视相机：以「视图中心 + 缩放 + 视图旋转」三项状态统一描述视角，
 * 并提供屏幕 / 世界 / 网格三级坐标的正逆变换、平移与锚点缩放。
 *
 * 旋转轴心始终是**当前视图中心**（默认适配态下即为基地几何中心），
 * 因此平移、缩放之后转动视图时，画面绕用户正在看的位置旋转，而不会绕屏幕外的固定点甩动。
 *
 * 渲染层次：`world`（平移 + 缩放）→ `rotator`（轴心 = 视图中心，旋转）→ 各几何图层；
 * 几何图层始终按网格坐标绘制、对视图旋转无感知。
 */

import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import { CELL_SIZE } from './layers/primitives';

/** 相机状态：`center` 为视口中心对应的世界坐标，也是旋转轴心。 */
export interface Camera {
  centerX: number;
  centerY: number;
  scale: number;
  /** 视图旋转角（度，顺时针为正）。 */
  rotation: number;
}

/** 相机缩放下限。 */
export const MIN_SCALE = 0.25;
/** 相机缩放上限。 */
export const MAX_SCALE = 4.5;

const RAD = Math.PI / 180;

/** 基地几何中心（世界像素坐标），适配与聚焦的默认中心。 */
export function layoutCenter(layout: ResolvedBaseLayout): [number, number] {
  return [(layout.width * CELL_SIZE) / 2, (layout.height * CELL_SIZE) / 2];
}

/** 按角度旋转二维向量。 */
function rotateVec(
  x: number,
  y: number,
  rotation: number,
): [number, number] {
  if (rotation === 0) return [x, y];
  const rad = rotation * RAD;
  const cos = Math.cos(rad);
  const sin = Math.sin(rad);
  return [x * cos - y * sin, x * sin + y * cos];
}

/** 计算基地矩形绕中心旋转后的世界外接框。 */
export function rotatedBounds(
  layout: ResolvedBaseLayout,
  rotation: number,
): { width: number; height: number } {
  if (rotation % 180 === 0) {
    return {
      width: layout.width * CELL_SIZE,
      height: layout.height * CELL_SIZE,
    };
  }
  return {
    width: layout.height * CELL_SIZE,
    height: layout.width * CELL_SIZE,
  };
}

/** 由相机状态推导 `world` 容器平移量：使 `camera.center` 落在视口中心。 */
export function worldPosition(
  camera: Camera,
  viewportW: number,
  viewportH: number,
): [number, number] {
  return [
    viewportW / 2 - camera.scale * camera.centerX,
    viewportH / 2 - camera.scale * camera.centerY,
  ];
}

/** 屏幕坐标换算为世界坐标（含逆旋转）。 */
export function screenToLocal(
  screenX: number,
  screenY: number,
  viewportW: number,
  viewportH: number,
  camera: Camera,
): [number, number] {
  const [rx, ry] = rotateVec(
    (screenX - viewportW / 2) / camera.scale,
    (screenY - viewportH / 2) / camera.scale,
    -camera.rotation,
  );
  return [camera.centerX + rx, camera.centerY + ry];
}

/** 计算将完整基地（含指定视图角度）居中适配进视口矩形的相机。 */
export function fitCamera(
  viewportW: number,
  viewportH: number,
  layout: ResolvedBaseLayout,
  rotation: number,
  margin = 56,
): Camera {
  const bounds = rotatedBounds(layout, rotation);
  const scale = Math.max(
    MIN_SCALE,
    Math.min(
      MAX_SCALE,
      Math.min(
        (viewportW - margin * 2) / bounds.width,
        (viewportH - margin * 2) / bounds.height,
      ),
    ),
  );
  const [centerX, centerY] = layoutCenter(layout);
  return { centerX, centerY, scale, rotation };
}

/** 计算把指定网格坐标置于视口中心、缩放不低于 135% 的相机。 */
export function focusCamera(
  currentScale: number,
  gx: number,
  gy: number,
  rotation: number,
): Camera {
  return {
    centerX: (gx + 0.5) * CELL_SIZE,
    centerY: (gy + 0.5) * CELL_SIZE,
    scale: Math.max(currentScale, 1.35),
    rotation,
  };
}

/** 按屏幕位移平移相机（保持旋转角不变）。 */
export function panCamera(
  camera: Camera,
  dxScreen: number,
  dyScreen: number,
): Camera {
  const [dx, dy] = rotateVec(dxScreen, dyScreen, -camera.rotation);
  return {
    ...camera,
    centerX: camera.centerX - dx / camera.scale,
    centerY: camera.centerY - dy / camera.scale,
  };
}

/** 以指定屏幕点为锚点缩放到目标倍率（锚点下的世界坐标保持不动）。 */
export function zoomCameraAt(
  camera: Camera,
  screenX: number,
  screenY: number,
  viewportW: number,
  viewportH: number,
  nextScale: number,
): Camera {
  const [localX, localY] = screenToLocal(
    screenX,
    screenY,
    viewportW,
    viewportH,
    camera,
  );
  const [rx, ry] = rotateVec(
    (screenX - viewportW / 2) / nextScale,
    (screenY - viewportH / 2) / nextScale,
    -camera.rotation,
  );
  return {
    ...camera,
    scale: nextScale,
    centerX: localX - rx,
    centerY: localY - ry,
  };
}

/** 将屏幕指针坐标换算为基地网格坐标（越界返回 null）。 */
export function screenToGrid(
  clientX: number,
  clientY: number,
  hostRect: DOMRect,
  camera: Camera,
  layout: ResolvedBaseLayout,
): [number, number] | null {
  const [lx, ly] = screenToLocal(
    clientX - hostRect.left,
    clientY - hostRect.top,
    hostRect.width,
    hostRect.height,
    camera,
  );
  const gx = Math.floor(lx / CELL_SIZE);
  const gy = Math.floor(ly / CELL_SIZE);
  if (gx < 0 || gy < 0 || gx >= layout.width || gy >= layout.height) {
    return null;
  }
  return [gx, gy];
}

/** 将基地网格中心坐标换算为浏览器视口内的客户端坐标。 */
export function gridToScreen(
  gx: number,
  gy: number,
  hostRect: DOMRect,
  camera: Camera,
): [number, number] {
  const worldX = (gx + 0.5) * CELL_SIZE;
  const worldY = (gy + 0.5) * CELL_SIZE;
  const [rx, ry] = rotateVec(
    worldX - camera.centerX,
    worldY - camera.centerY,
    camera.rotation,
  );
  return [
    hostRect.left + hostRect.width / 2 + rx * camera.scale,
    hostRect.top + hostRect.height / 2 + ry * camera.scale,
  ];
}

/** 计算两个任意角（弧度）之间绝对角度最小的转向差。 */
export function shortestAngleDelta(from: number, to: number): number {
  const twoPi = Math.PI * 2;
  let delta = ((to - from) % twoPi + twoPi) % twoPi;
  if (delta > Math.PI) delta -= twoPi;
  return delta;
}
