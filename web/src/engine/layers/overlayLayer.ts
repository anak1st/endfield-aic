/**
 * 覆盖交互层：静态错误格警示、终末地精密战术选中框、悬停准星与上下游链路追踪高亮。
 */

import { Container, Graphics } from 'pixi.js';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import { CANVAS_PALETTE } from '@/domain/view/palette';
import {
  type NodeRefKey,
  type StaticTopology,
  traceConnectedChain,
} from '@/domain/layout/topology';
import type { SelectionRef } from '@/domain/model/viewport';
import { CELL_SIZE, drawPathHighlight } from './primitives';

/** 在矩形外围绘制精密 L 形四角瞄准角标（炭黑衬底 + 信号黄前景，不遮盖建筑本体）。 */
function drawTacticalSelectionBox(
  g: Graphics,
  x: number,
  y: number,
  w: number,
  h: number,
): void {
  const pad = 2.5;
  const x0 = x - pad;
  const y0 = y - pad;
  const x1 = x + w + pad;
  const y1 = y + h + pad;
  const arm = Math.min(14, Math.max(7, Math.min(w, h) * 0.24));

  // 1. 极克制的细外廓框（保持建筑冷灰白甲原色，不再给机身糊发黄遮罩）
  g.roundRect(x0, y0, x1 - x0, y1 - y0, 3.5).stroke({
    width: 1.2,
    color: CANVAS_PALETTE.signalStroke,
    alpha: 0.45,
  });

  // 2. 四角加粗战术瞄准角标（先绘炭黑衬边，再叠终末地信号黄）
  const traceCorners = () => {
    g.moveTo(x0, y0 + arm)
      .lineTo(x0, y0)
      .lineTo(x0 + arm, y0)
      .moveTo(x1 - arm, y0)
      .lineTo(x1, y0)
      .lineTo(x1, y0 + arm)
      .moveTo(x0, y1 - arm)
      .lineTo(x0, y1)
      .lineTo(x0 + arm, y1)
      .moveTo(x1 - arm, y1)
      .lineTo(x1, y1)
      .lineTo(x1, y1 - arm);
  };

  traceCorners();
  g.stroke({
    width: 4.4,
    color: CANVAS_PALETTE.signalStroke,
    alpha: 0.9,
    cap: 'square',
    join: 'miter',
  });

  traceCorners();
  g.stroke({
    width: 2.4,
    color: CANVAS_PALETTE.signalYellow,
    alpha: 1,
    cap: 'square',
    join: 'miter',
  });
}

export function buildOverlayLayer(
  layout: ResolvedBaseLayout,
  topology: StaticTopology,
  selection: SelectionRef | null,
  traceEnabled: boolean,
): Container {
  const container = new Container();
  const g = new Graphics();

  // 1. 静态错误格警示红底
  for (const key of layout.errorCells) {
    const [xs, ys] = key.split(',');
    const x = Number(xs) * CELL_SIZE;
    const y = Number(ys) * CELL_SIZE;
    g.rect(x + 1, y + 1, CELL_SIZE - 2, CELL_SIZE - 2)
      .fill({ color: CANVAS_PALETTE.errorRed, alpha: 0.16 })
      .stroke({ width: 1.4, color: CANVAS_PALETTE.errorRed, alpha: 0.85 });
  }

  // 2. 上下游链路追踪高亮（柔和外晕 + 中心追踪流丝，保留带面与建筑细节）
  if (selection && traceEnabled && selection.type !== 'formation') {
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
          if (seg) drawPathHighlight(g, seg, 'belt', 'trace', color);
        } else if (type === 'pipe') {
          const seg = layout.pipes[idx];
          if (seg) drawPathHighlight(g, seg, 'pipe', 'trace', color);
        } else if (type === 'building') {
          const b = layout.buildings[idx];
          if (b) {
            g.roundRect(
              b.x * CELL_SIZE - 1.5,
              b.y * CELL_SIZE - 1.5,
              b.width * CELL_SIZE + 3,
              b.height * CELL_SIZE + 3,
              3,
            ).stroke({ width: 1.8, color, alpha: 0.85 });
          }
        }
      }
    };
    drawHighlightSet(upstream, CANVAS_PALETTE.traceUpstream);
    drawHighlightSet(downstream, CANVAS_PALETTE.traceDownstream);
  }

  // 3. 当前选中实体：精密战术四角瞄准框 / 发光引导流丝
  if (selection) {
    if (selection.type === 'building') {
      const b = layout.buildings[selection.index];
      if (b) {
        drawTacticalSelectionBox(
          g,
          b.x * CELL_SIZE,
          b.y * CELL_SIZE,
          b.width * CELL_SIZE,
          b.height * CELL_SIZE,
        );
      }
    } else if (selection.type === 'belt') {
      const seg = layout.belts[selection.index];
      if (seg) {
        drawPathHighlight(g, seg, 'belt', 'selected', CANVAS_PALETTE.signalYellow);
        if (selection.cell) {
          drawTacticalSelectionBox(
            g,
            selection.cell[0] * CELL_SIZE,
            selection.cell[1] * CELL_SIZE,
            CELL_SIZE,
            CELL_SIZE,
          );
        }
      }
    } else if (selection.type === 'pipe') {
      const seg = layout.pipes[selection.index];
      if (seg) {
        drawPathHighlight(g, seg, 'pipe', 'selected', CANVAS_PALETTE.signalYellow);
        if (selection.cell) {
          drawTacticalSelectionBox(
            g,
            selection.cell[0] * CELL_SIZE,
            selection.cell[1] * CELL_SIZE,
            CELL_SIZE,
            CELL_SIZE,
          );
        }
      }
    } else if (selection.type === 'formation') {
      const formation = layout.formations[selection.index];
      if (formation) {
        drawTacticalSelectionBox(
          g,
          formation.rect.x * CELL_SIZE,
          formation.rect.y * CELL_SIZE,
          formation.rect.width * CELL_SIZE,
          formation.rect.height * CELL_SIZE,
        );
      }
    }
  }

  container.addChild(g);
  return container;
}

/** 轻量重绘悬停格瞄准框（避免鼠标移动时重建整层覆盖图与重跑链路追踪）。 */
export function drawHoverCell(
  g: Graphics,
  hoverCell: [number, number] | null,
): void {
  g.clear();
  if (!hoverCell) return;
  const [hx, hy] = hoverCell;
  g.roundRect(
    hx * CELL_SIZE + 0.5,
    hy * CELL_SIZE + 0.5,
    CELL_SIZE - 1,
    CELL_SIZE - 1,
    2,
  ).stroke({
    width: 1.15,
    color: CANVAS_PALETTE.signalStroke,
    alpha: 0.45,
  });
}
