/**
 * 基地底面、动态自适应多级网格（1×1 / 5×5 / 10×10）、外沿仓库存取线与坐标标尺图层。
 *
 * 网格线宽按 `1 / scale` 动态补偿，确保缩小视角时线条不会变细消失；
 * 缩小至低倍率时自动淡出 1×1 小格，由 5×5 与 10×10 大格接管空间定位基准。
 */

import { Container, Graphics, Text } from 'pixi.js';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import { CANVAS_PALETTE } from '@/domain/view/palette';
import { CELL_SIZE } from './primitives';

export interface GridLayerHandle {
  container: Container;
  /** 根据当前画布缩放倍率动态刷新三级网格线宽、透明度与标尺密度。 */
  updateScale: (scale: number) => void;
}

interface AxisTick {
  value: number;
  label: Text;
}

function clamp01(v: number): number {
  return Math.max(0, Math.min(1, v));
}

export function buildGridLayer(layout: ResolvedBaseLayout): GridLayerHandle {
  const container = new Container();
  const baseG = new Graphics();
  const gridG = new Graphics();
  const wPx = layout.width * CELL_SIZE;
  const hPx = layout.height * CELL_SIZE;

  // 1. 纯白工程图纸底面与界外固定仓库存取线标识带（静态不随缩放重绘）
  baseG.rect(0, 0, wPx, hPx).fill({ color: CANVAS_PALETTE.baseSurface });

  const bus = layout.baseDef.warehouse_bus;
  if (typeof bus === 'object' && 'FixedPerimeter' in bus) {
    const band = 8;
    for (const edge of bus.FixedPerimeter.edges) {
      if (edge === 'north') {
        baseG
          .rect(0, -band - 2, wPx, band)
          .fill({ color: CANVAS_PALETTE.warehouseBus });
        baseG
          .rect(0, -band - 2, wPx, 2)
          .fill({ color: CANVAS_PALETTE.warehouseBusAccent });
      } else if (edge === 'south') {
        baseG
          .rect(0, hPx + 2, wPx, band)
          .fill({ color: CANVAS_PALETTE.warehouseBus });
        baseG
          .rect(0, hPx + band, wPx, 2)
          .fill({ color: CANVAS_PALETTE.warehouseBusAccent });
      } else if (edge === 'west') {
        baseG
          .rect(-band - 2, 0, band, hPx)
          .fill({ color: CANVAS_PALETTE.warehouseBus });
        baseG
          .rect(-band - 2, 0, 2, hPx)
          .fill({ color: CANVAS_PALETTE.warehouseBusAccent });
      } else if (edge === 'east') {
        baseG
          .rect(wPx + 2, 0, band, hPx)
          .fill({ color: CANVAS_PALETTE.warehouseBus });
        baseG
          .rect(wPx + band, 0, 2, hPx)
          .fill({ color: CANVAS_PALETTE.warehouseBusAccent });
      }
    }
  }

  container.addChild(baseG, gridG);

  // 2. 顶部与左侧每 5 格坐标数字刻度（低倍率自动隐藏非 10 倍数刻度避免重叠）
  const textRes = Math.max(2, Math.ceil(window.devicePixelRatio || 1));
  const axisStyle = {
    fontFamily: '"JetBrains Mono", "MiSans VF", sans-serif',
    fontSize: 20,
    fontWeight: '500' as const,
    fill: CANVAS_PALETTE.axisText,
  };
  const ticks: AxisTick[] = [];
  for (let x = 0; x <= layout.width; x += 5) {
    const label = new Text({
      text: String(x),
      style: axisStyle,
      resolution: textRes,
    });
    label.scale.set(0.5);
    label.anchor.set(0.5, 1);
    label.position.set(x * CELL_SIZE, -14);
    container.addChild(label);
    ticks.push({ value: x, label });
  }
  for (let y = 0; y <= layout.height; y += 5) {
    const label = new Text({
      text: String(y),
      style: axisStyle,
      resolution: textRes,
    });
    label.scale.set(0.5);
    label.anchor.set(1, 0.5);
    label.position.set(-14, y * CELL_SIZE);
    container.addChild(label);
    ticks.push({ value: y, label });
  }

  let lastScale = -1;

  const updateScale = (rawScale: number) => {
    const scale = Math.max(0.1, rawScale);
    if (lastScale > 0 && Math.abs(scale - lastScale) / lastScale < 0.025) {
      return;
    }
    lastScale = scale;

    const cellScreenPx = CELL_SIZE * scale;
    const inv = 1 / scale;

    gridG.clear();

    // 层级 1：1×1 小格子（缩放至单格 < 7px 时平滑淡出，避免糊屏与摩尔纹）
    const minorAlpha = clamp01((cellScreenPx - 7) / 10);
    if (minorAlpha > 0.02) {
      for (let x = 1; x < layout.width; x++) {
        if (x % 5 === 0) continue;
        gridG.moveTo(x * CELL_SIZE, 0).lineTo(x * CELL_SIZE, hPx);
      }
      for (let y = 1; y < layout.height; y++) {
        if (y % 5 === 0) continue;
        gridG.moveTo(0, y * CELL_SIZE).lineTo(wPx, y * CELL_SIZE);
      }
      gridG.stroke({
        width: 1.0 * inv,
        color: CANVAS_PALETTE.gridMinor,
        alpha: minorAlpha,
      });
    }

    // 层级 2：5×5 中大格子（非 10 倍数线，中低缩放下保持清晰辅线）
    const major5Alpha = 0.55 + 0.45 * clamp01((cellScreenPx - 4) / 10);
    for (let x = 5; x < layout.width; x += 5) {
      if (x % 10 === 0) continue;
      gridG.moveTo(x * CELL_SIZE, 0).lineTo(x * CELL_SIZE, hPx);
    }
    for (let y = 5; y < layout.height; y += 5) {
      if (y % 10 === 0) continue;
      gridG.moveTo(0, y * CELL_SIZE).lineTo(wPx, y * CELL_SIZE);
    }
    gridG.stroke({
      width: 1.15 * inv,
      color: CANVAS_PALETTE.gridMajor,
      alpha: major5Alpha,
    });

    // 层级 3：10×10 区块大格子（缩小时显眼接管网格视觉基准，始终保持稳定屏幕线宽）
    const superWeight = cellScreenPx < 14 ? 1.55 : 1.3;
    const superAlpha = cellScreenPx < 14 ? 0.95 : 0.8;
    for (let x = 10; x < layout.width; x += 10) {
      gridG.moveTo(x * CELL_SIZE, 0).lineTo(x * CELL_SIZE, hPx);
    }
    for (let y = 10; y < layout.height; y += 10) {
      gridG.moveTo(0, y * CELL_SIZE).lineTo(wPx, y * CELL_SIZE);
    }
    gridG.stroke({
      width: superWeight * inv,
      color: CANVAS_PALETTE.gridSuper,
      alpha: superAlpha,
    });

    // 基地边界外框（恒定约 1.6px 屏幕宽度）
    gridG.rect(0, 0, wPx, hPx).stroke({
      width: 1.6 * inv,
      color: CANVAS_PALETTE.baseBorder,
    });

    // 坐标标尺自适应字号与密度
    const showFiveTicks = cellScreenPx >= 8.5;
    const tickScale = Math.min(0.95, Math.max(0.45, 0.5 / Math.pow(scale, 0.45)));
    for (const tick of ticks) {
      tick.label.visible = showFiveTicks || tick.value % 10 === 0;
      tick.label.scale.set(tickScale);
    }
  };

  updateScale(1);
  return { container, updateScale };
}
