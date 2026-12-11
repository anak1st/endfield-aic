/**
 * 基地底面、1×1 / 5×5 工程网格、外沿仓库存取线与坐标标尺图层。
 */

import { Container, Graphics, Text } from 'pixi.js';
import type { ResolvedBaseLayout } from '@/domain/geometry';
import { CANVAS_PALETTE } from '@/domain/palette';
import { CELL_SIZE } from './primitives';

export function buildGridLayer(layout: ResolvedBaseLayout): Container {
  const container = new Container();
  const g = new Graphics();
  const wPx = layout.width * CELL_SIZE;
  const hPx = layout.height * CELL_SIZE;

  // 纯白工程图纸底面
  g.rect(0, 0, wPx, hPx).fill({ color: CANVAS_PALETTE.baseSurface });

  // 1×1 细网格
  for (let x = 1; x < layout.width; x++) {
    if (x % 5 === 0) continue;
    g.moveTo(x * CELL_SIZE, 0).lineTo(x * CELL_SIZE, hPx);
  }
  for (let y = 1; y < layout.height; y++) {
    if (y % 5 === 0) continue;
    g.moveTo(0, y * CELL_SIZE).lineTo(wPx, y * CELL_SIZE);
  }
  g.stroke({ width: 1, color: CANVAS_PALETTE.gridMinor });

  // 5×5 主辅助线
  for (let x = 5; x < layout.width; x += 5) {
    g.moveTo(x * CELL_SIZE, 0).lineTo(x * CELL_SIZE, hPx);
  }
  for (let y = 5; y < layout.height; y += 5) {
    g.moveTo(0, y * CELL_SIZE).lineTo(wPx, y * CELL_SIZE);
  }
  g.stroke({ width: 1, color: CANVAS_PALETTE.gridMajor });

  // 四号谷地界外固定仓库存取线标识带
  const bus = layout.baseDef.warehouse_bus;
  if ('FixedPerimeter' in bus) {
    const band = 8;
    for (const edge of bus.FixedPerimeter.edges) {
      if (edge === 'north') {
        g.rect(0, -band - 2, wPx, band).fill({ color: CANVAS_PALETTE.warehouseBus });
        g.rect(0, -band - 2, wPx, 2).fill({ color: CANVAS_PALETTE.warehouseBusAccent });
      } else if (edge === 'south') {
        g.rect(0, hPx + 2, wPx, band).fill({ color: CANVAS_PALETTE.warehouseBus });
        g.rect(0, hPx + band, wPx, 2).fill({ color: CANVAS_PALETTE.warehouseBusAccent });
      } else if (edge === 'west') {
        g.rect(-band - 2, 0, band, hPx).fill({ color: CANVAS_PALETTE.warehouseBus });
        g.rect(-band - 2, 0, 2, hPx).fill({ color: CANVAS_PALETTE.warehouseBusAccent });
      } else if (edge === 'east') {
        g.rect(wPx + 2, 0, band, hPx).fill({ color: CANVAS_PALETTE.warehouseBus });
        g.rect(wPx + band, 0, 2, hPx).fill({ color: CANVAS_PALETTE.warehouseBusAccent });
      }
    }
  }

  g.rect(0, 0, wPx, hPx).stroke({
    width: 1.5,
    color: CANVAS_PALETTE.baseBorder,
  });
  container.addChild(g);

  // 顶部与左侧每 5 格坐标数字刻度
  const textRes = Math.max(2, Math.ceil(window.devicePixelRatio || 1));
  const axisStyle = {
    fontFamily: 'JetBrains Mono, ui-monospace, monospace',
    fontSize: 20,
    fontWeight: '500' as const,
    fill: CANVAS_PALETTE.axisText,
  };
  for (let x = 0; x <= layout.width; x += 5) {
    const label = new Text({ text: String(x), style: axisStyle, resolution: textRes });
    label.scale.set(0.5);
    label.anchor.set(0.5, 1);
    label.position.set(x * CELL_SIZE, -14);
    container.addChild(label);
  }
  for (let y = 0; y <= layout.height; y += 5) {
    const label = new Text({ text: String(y), style: axisStyle, resolution: textRes });
    label.scale.set(0.5);
    label.anchor.set(1, 0.5);
    label.position.set(-14, y * CELL_SIZE);
    container.addChild(label);
  }

  return container;
}
