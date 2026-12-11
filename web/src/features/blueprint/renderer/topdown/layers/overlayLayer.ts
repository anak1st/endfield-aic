/**
 * 覆盖交互层：静态错误格警示、选中工业黄标尺框、悬停框与上下游链路追踪高亮。
 */

import { Container, Graphics } from 'pixi.js';
import type { ResolvedBaseLayout } from '@/domain/geometry';
import { CANVAS_PALETTE } from '@/domain/palette';
import {
  type NodeRefKey,
  type StaticTopology,
  traceConnectedChain,
} from '@/domain/topology';
import type { SelectionRef } from '@/domain/types';
import { CELL_SIZE, drawPathSegment } from './primitives';

export function buildOverlayLayer(
  layout: ResolvedBaseLayout,
  topology: StaticTopology,
  selection: SelectionRef | null,
  traceEnabled: boolean,
  hoverCell: [number, number] | null,
): Container {
  const container = new Container();
  const g = new Graphics();

  // 1. 静态错误格警示红底
  for (const key of layout.errorCells) {
    const [xs, ys] = key.split(',');
    const x = Number(xs) * CELL_SIZE;
    const y = Number(ys) * CELL_SIZE;
    g.rect(x + 1, y + 1, CELL_SIZE - 2, CELL_SIZE - 2)
      .fill({ color: CANVAS_PALETTE.errorRed, alpha: 0.2 })
      .stroke({ width: 1.5, color: CANVAS_PALETTE.errorRed, alpha: 0.9 });
  }

  // 2. 上下游链路追踪高亮
  if (selection && traceEnabled) {
    const { upstream, downstream } = traceConnectedChain(
      layout,
      topology,
      selection,
    );
    const drawHighlightSet = (keys: Set<NodeRefKey>, color: number) => {
      for (const k of keys) {
        const [type, idxStr] = k.split(':');
        const idx = Number(idxStr);
        if (type === 'belt') {
          const seg = layout.belts[idx];
          if (seg) drawPathSegment(g, seg, 'belt', 0.95, color, 2);
        } else if (type === 'pipe') {
          const seg = layout.pipes[idx];
          if (seg) drawPathSegment(g, seg, 'pipe', 0.95, color, 2);
        } else if (type === 'building') {
          const b = layout.buildings[idx];
          if (b) {
            g.rect(
              b.x * CELL_SIZE - 1,
              b.y * CELL_SIZE - 1,
              b.width * CELL_SIZE + 2,
              b.height * CELL_SIZE + 2,
            ).stroke({ width: 2.2, color, alpha: 0.95 });
          }
        }
      }
    };
    drawHighlightSet(upstream, CANVAS_PALETTE.traceUpstream);
    drawHighlightSet(downstream, CANVAS_PALETTE.traceDownstream);
  }

  // 3. 当前选中实体：终末地工业信号黄 + 碳黑外框
  if (selection) {
    if (selection.type === 'building') {
      const b = layout.buildings[selection.index];
      if (b) {
        const x = b.x * CELL_SIZE;
        const y = b.y * CELL_SIZE;
        const w = b.width * CELL_SIZE;
        const h = b.height * CELL_SIZE;
        g.rect(x - 2, y - 2, w + 4, h + 4)
          .fill({ color: CANVAS_PALETTE.signalYellow, alpha: 0.14 })
          .stroke({ width: 3, color: CANVAS_PALETTE.signalYellow });
        g.rect(x - 3.5, y - 3.5, w + 7, h + 7).stroke({
          width: 1.2,
          color: CANVAS_PALETTE.signalStroke,
        });
      }
    } else if (selection.type === 'belt') {
      const seg = layout.belts[selection.index];
      if (seg) {
        drawPathSegment(g, seg, 'belt', 1, CANVAS_PALETTE.signalStroke, 5);
        drawPathSegment(g, seg, 'belt', 1, CANVAS_PALETTE.signalYellow, 1);
      }
    } else if (selection.type === 'pipe') {
      const seg = layout.pipes[selection.index];
      if (seg) {
        drawPathSegment(g, seg, 'pipe', 1, CANVAS_PALETTE.signalStroke, 5);
        drawPathSegment(g, seg, 'pipe', 1, CANVAS_PALETTE.signalYellow, 1);
      }
    }
  }

  // 4. 悬停格极细十字准星框
  if (hoverCell) {
    const [hx, hy] = hoverCell;
    g.rect(
      hx * CELL_SIZE + 0.5,
      hy * CELL_SIZE + 0.5,
      CELL_SIZE - 1,
      CELL_SIZE - 1,
    ).stroke({
      width: 1.2,
      color: CANVAS_PALETTE.signalStroke,
      alpha: 0.55,
    });
  }

  container.addChild(g);
  return container;
}
