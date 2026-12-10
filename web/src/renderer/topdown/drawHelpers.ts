/**
 * PixiJS 8 极简工程俯视图绘制原语（基地底格、建筑方块、传送带、高架管道、端口与链路高亮）。
 */

import { Container, Graphics, Text } from 'pixi.js';
import {
  type ResolvedBaseLayout,
  type ResolvedBuilding,
  type ResolvedPath,
  directionDelta,
} from '@/domain/geometry';
import {
  CANVAS_PALETTE,
  CATEGORY_STYLES,
  shortBuildingName,
} from '@/domain/palette';
import {
  type NodeRefKey,
  type StaticTopology,
  selectionToKey,
  traceConnectedChain,
} from '@/domain/topology';
import type {
  Direction,
  ItemDef,
  PortKind,
  SelectionRef,
} from '@/domain/types';
import type { LayerVisibility } from '@/store/workspaceStore';

/** 单网格逻辑像素尺寸（缩放由外层 worldContainer 统一控制）。 */
export const CELL_SIZE = 32;

function dirEdgeCenter(
  cx: number,
  cy: number,
  dir: Direction,
  half: number,
): [number, number] {
  const [dx, dy] = directionDelta(dir);
  return [cx + dx * half, cy + dy * half];
}

function drawArrowHead(
  g: Graphics,
  cx: number,
  cy: number,
  dir: Direction,
  size: number,
  color: number,
  alpha = 1,
): void {
  const [dx, dy] = directionDelta(dir);
  const px = -dy;
  const py = dx;
  const tipX = cx + dx * size;
  const tipY = cy + dy * size;
  const backX = cx - dx * size * 0.75;
  const backY = cy - dy * size * 0.75;
  const wing = size * 0.85;
  g.poly([
    tipX,
    tipY,
    backX + px * wing,
    backY + py * wing,
    backX - px * wing,
    backY - py * wing,
  ]).fill({ color, alpha });
}

/** 绘制基地底面、1×1/5×5 工程网格、外沿仓库存取线与坐标标尺。 */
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
        g.rect(0, -band - 2, wPx, band).fill({
          color: CANVAS_PALETTE.warehouseBus,
        });
        g.rect(0, -band - 2, wPx, 2).fill({
          color: CANVAS_PALETTE.warehouseBusAccent,
        });
      } else if (edge === 'south') {
        g.rect(0, hPx + 2, wPx, band).fill({
          color: CANVAS_PALETTE.warehouseBus,
        });
        g.rect(0, hPx + band, wPx, 2).fill({
          color: CANVAS_PALETTE.warehouseBusAccent,
        });
      } else if (edge === 'west') {
        g.rect(-band - 2, 0, band, hPx).fill({
          color: CANVAS_PALETTE.warehouseBus,
        });
        g.rect(-band - 2, 0, 2, hPx).fill({
          color: CANVAS_PALETTE.warehouseBusAccent,
        });
      } else if (edge === 'east') {
        g.rect(wPx + 2, 0, band, hPx).fill({
          color: CANVAS_PALETTE.warehouseBus,
        });
        g.rect(wPx + band, 0, 2, hPx).fill({
          color: CANVAS_PALETTE.warehouseBusAccent,
        });
      }
    }
  }

  // 锐利基地外框与四角十字准星刻度
  g.rect(0, 0, wPx, hPx).stroke({
    width: 1.5,
    color: CANVAS_PALETTE.baseBorder,
  });
  container.addChild(g);

  // 顶部与左侧每 5 格坐标数字刻度（2× 字号超采样后缩放，保证高倍缩放依旧锐利）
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

/** 绘制供电覆盖层（薄青蓝透层）。 */
export function buildPowerLayer(layout: ResolvedBaseLayout): Container {
  const container = new Container();
  const g = new Graphics();
  for (const r of layout.powerRanges) {
    const x0 = Math.max(0, r.rect.x);
    const y0 = Math.max(0, r.rect.y);
    const x1 = Math.min(layout.width, r.rect.x + r.rect.width);
    const y1 = Math.min(layout.height, r.rect.y + r.rect.height);
    if (x1 <= x0 || y1 <= y0) continue;
    g.rect(
      x0 * CELL_SIZE,
      y0 * CELL_SIZE,
      (x1 - x0) * CELL_SIZE,
      (y1 - y0) * CELL_SIZE,
    )
      .fill({ color: CANVAS_PALETTE.powerFill, alpha: 0.08 })
      .stroke({ width: 1, color: CANVAS_PALETTE.powerBorder, alpha: 0.35 });
  }
  container.addChild(g);
  return container;
}

/** 绘制气体扩散与明/晦投影范围层。 */
export function buildEnvironmentLayer(layout: ResolvedBaseLayout): Container {
  const container = new Container();
  const g = new Graphics();
  for (const r of layout.environmentRanges) {
    const x = r.rect.x * CELL_SIZE;
    const y = r.rect.y * CELL_SIZE;
    const w = r.rect.width * CELL_SIZE;
    const h = r.rect.height * CELL_SIZE;
    if (r.kind === 'gas') {
      g.rect(x, y, w, h)
        .fill({ color: CANVAS_PALETTE.gasFill, alpha: 0.12 })
        .stroke({ width: 1.2, color: CANVAS_PALETTE.gasBorder, alpha: 0.55 });
    } else if (r.kind === 'projection') {
      const isDark = r.projectionPhase === 'dark';
      const fill = isDark
        ? CANVAS_PALETTE.projectionDarkFill
        : CANVAS_PALETTE.projectionLightFill;
      const border = isDark
        ? CANVAS_PALETTE.projectionDarkBorder
        : CANVAS_PALETTE.projectionLightBorder;
      g.rect(x, y, w, h)
        .fill({ color: fill, alpha: 0.16 })
        .stroke({ width: 1.5, color: border, alpha: 0.75 });
    }
  }
  container.addChild(g);
  return container;
}

/** 绘制 1×1 物流件（分流/汇流/桥接/准入）的精密符号。 */
function drawLogisticsFitting(
  g: Graphics,
  b: ResolvedBuilding,
  isPipe: boolean,
  alpha: number,
): void {
  const x = b.x * CELL_SIZE;
  const y = b.y * CELL_SIZE;
  const cx = x + CELL_SIZE / 2;
  const cy = y + CELL_SIZE / 2;
  const pad = isPipe ? 5 : 3;
  const fill = isPipe ? 0xe0f2fe : 0xf1f5f9;
  const stroke = isPipe ? CANVAS_PALETTE.pipeBase : CANVAS_PALETTE.beltBorder;

  g.rect(x + pad, y + pad, CELL_SIZE - pad * 2, CELL_SIZE - pad * 2)
    .fill({ color: fill, alpha })
    .stroke({ width: 1.4, color: stroke, alpha });

  if (b.logisticsKind === 'connector') {
    // 十字双通道桥接：明显区分 NS 与 EW 两条正交线
    g.moveTo(cx, y + pad)
      .lineTo(cx, y + CELL_SIZE - pad)
      .stroke({ width: 2.5, color: stroke, alpha });
    g.moveTo(x + pad, cy)
      .lineTo(cx - 4, cy)
      .moveTo(cx + 4, cy)
      .lineTo(x + CELL_SIZE - pad, cy)
      .stroke({ width: 2.5, color: stroke, alpha });
    return;
  }

  if (b.logisticsKind === 'admission') {
    // 准入口：门闸菱形 + 方向箭头
    const outPort = b.ports.find((p) => p.flow === 'output');
    g.poly([cx, cy - 7, cx + 7, cy, cx, cy + 7, cx - 7, cy]).stroke({
      width: 1.4,
      color: stroke,
      alpha,
    });
    if (outPort) {
      drawArrowHead(g, cx, cy, outPort.dir, 4.5, stroke, alpha);
    }
    if (b.placement.rate !== undefined || b.placement.item !== undefined) {
      g.circle(x + CELL_SIZE - pad - 3, y + pad + 3, 2.5).fill({
        color: CANVAS_PALETTE.signalYellow,
        alpha,
      });
    }
    return;
  }

  // 分流器 / 汇流器：按真实端口绘制多向箭头
  for (const p of b.ports) {
    const [ex, ey] = dirEdgeCenter(cx, cy, p.dir, CELL_SIZE / 2 - pad - 1);
    g.moveTo(cx, cy)
      .lineTo(ex, ey)
      .stroke({ width: 1.8, color: stroke, alpha });
    if (p.flow === 'output') {
      drawArrowHead(
        g,
        cx + (ex - cx) * 0.58,
        cy + (ey - cy) * 0.58,
        p.dir,
        3.6,
        stroke,
        alpha,
      );
    }
  }
  g.circle(cx, cy, 2.6).fill({ color: stroke, alpha });
}

/** 绘制地面层全部建筑与 1×1 地面物流件（极简方块风格）。 */
export function buildGroundBuildingsLayer(
  layout: ResolvedBaseLayout,
  itemMap: Map<string, ItemDef>,
  pipeFocus: boolean,
): Container {
  const container = new Container();
  const g = new Graphics();

  for (const b of layout.buildings) {
    if (b.isPipeLayer) continue;

    const dimmed = pipeFocus && !b.hasPipePort;
    const alpha = dimmed ? 0.16 : 1;

    if (b.logisticsKind !== null) {
      drawLogisticsFitting(g, b, false, alpha);
      continue;
    }

    const style = CATEGORY_STYLES[b.def.category];
    const x = b.x * CELL_SIZE + 1;
    const y = b.y * CELL_SIZE + 1;
    const w = b.width * CELL_SIZE - 2;
    const h = b.height * CELL_SIZE - 2;

    const fillColor = b.disabled ? CANVAS_PALETTE.disabledFill : style.fill;
    const strokeColor = b.unpowered
      ? CANVAS_PALETTE.errorRed
      : pipeFocus && b.hasPipePort
        ? CANVAS_PALETTE.pipeBase
        : style.stroke;

    // 极简白灰锐利方块主体
    g.rect(x, y, w, h)
      .fill({ color: fillColor, alpha })
      .stroke({ width: b.unpowered ? 2 : 1.2, color: strokeColor, alpha });

    // 顶部 3px 极细职能识别色条（克制传达建筑大类）
    g.rect(x + 0.5, y + 0.5, w - 1, 3).fill({
      color: b.disabled ? 0x9ca3af : style.accent,
      alpha,
    });

    // 朝向微标识：在旋转后的“前向（北基准旋转）”边角画极简刻度点
    const orientDir = (['north', 'east', 'south', 'west'] as Direction[])[
      (((b.rot / 90) % 4) + 4) % 4
    ];
    const [odx, ody] = directionDelta(orientDir);
    const mkX = x + w / 2 + odx * (w / 2 - 4);
    const mkY = y + h / 2 + ody * (h / 2 - 4);
    g.circle(mkX, mkY, 1.8).fill({ color: strokeColor, alpha: alpha * 0.6 });

    // 停用建筑斜向虚感灰线
    if (b.disabled) {
      g.moveTo(x + 2, y + h - 2)
        .lineTo(x + w - 2, y + 2)
        .stroke({ width: 1, color: 0x9ca3af, alpha: alpha * 0.7 });
    }

    // 建筑短名（2× 超采样纹理 + 0.5 缩放，任意倍率下保持清晰锐利）
    if (!dimmed && (b.width >= 2 || b.height >= 2)) {
      const textRes = Math.max(2, Math.ceil(window.devicePixelRatio || 1));
      const minDim = Math.min(w, h);
      const isNarrow = minDim < 40;
      const logicalSize =
        minDim >= 96 ? 12.5 : minDim >= 60 ? 11 : isNarrow ? 8.5 : 9.5;
      const shortName = shortBuildingName(b.def.name);
      const displayTitle =
        b.width === 1 && b.height >= 2
          ? shortName.slice(0, 2)
          : shortName;
      const itemLabel = b.placement.item
        ? itemMap.get(b.placement.item)?.name ?? b.placement.item
        : null;
      const showSub = Boolean(itemLabel && h >= 54 && w >= 54);

      const title = new Text({
        text: displayTitle,
        style: {
          fontFamily: 'Inter, PingFang SC, Microsoft YaHei, sans-serif',
          fontSize: logicalSize * 2,
          fontWeight: '600',
          fill: b.disabled ? 0x6b7280 : 0x141619,
        },
        resolution: textRes,
      });
      title.scale.set(0.5);
      title.anchor.set(0.5, 0.5);
      title.position.set(x + w / 2, y + h / 2 - (showSub ? 6.5 : 0));
      container.addChild(title);

      if (showSub && itemLabel) {
        const sub = new Text({
          text: itemLabel.slice(0, 6),
          style: {
            fontFamily: 'Inter, PingFang SC, Microsoft YaHei, sans-serif',
            fontSize: 17,
            fontWeight: '500',
            fill: 0x4b5563,
          },
          resolution: textRes,
        });
        sub.scale.set(0.5);
        sub.anchor.set(0.5, 0.5);
        sub.position.set(x + w / 2, y + h / 2 + 8);
        container.addChild(sub);
      }
    }
  }

  container.addChildAt(g, 0);
  return container;
}

/** 绘制一条连续传送带或高架管道路径（逐格连贯折线 + 精确流向箭头）。 */
function drawPathSegment(
  g: Graphics,
  seg: ResolvedPath,
  channel: PortKind,
  alpha: number,
  overrideColor?: number,
  extraWidth = 0,
): void {
  if (seg.cells.length === 0) return;

  const isPipe = channel === 'pipe';
  const baseColor =
    overrideColor ??
    (isPipe ? CANVAS_PALETTE.pipeBase : CANVAS_PALETTE.beltBase);
  const coreColor =
    overrideColor ??
    (isPipe ? CANVAS_PALETTE.pipeCore : CANVAS_PALETTE.beltBase);
  const lineWidth = (isPipe ? 9 : 13) + extraWidth;
  const half = CELL_SIZE / 2;

  // 构建完整折线点：首格入边 → 各格中心 → 尾格出边
  const pts: [number, number][] = [];
  const first = seg.cells[0];
  const fcx = first.x * CELL_SIZE + half;
  const fcy = first.y * CELL_SIZE + half;
  pts.push(dirEdgeCenter(fcx, fcy, first.dirIn, half));

  for (const c of seg.cells) {
    pts.push([c.x * CELL_SIZE + half, c.y * CELL_SIZE + half]);
  }

  const last = seg.cells[seg.cells.length - 1];
  const lcx = last.x * CELL_SIZE + half;
  const lcy = last.y * CELL_SIZE + half;
  pts.push(dirEdgeCenter(lcx, lcy, last.dirOut, half));

  // 底衬外边
  g.moveTo(pts[0][0], pts[0][1]);
  for (let i = 1; i < pts.length; i++) {
    g.lineTo(pts[i][0], pts[i][1]);
  }
  g.stroke({
    width: lineWidth,
    color: baseColor,
    alpha,
    join: 'miter',
    cap: 'butt',
  });

  // 高架管道加亮细芯，强化架空管感
  if (isPipe && overrideColor === undefined) {
    g.moveTo(pts[0][0], pts[0][1]);
    for (let i = 1; i < pts.length; i++) {
      g.lineTo(pts[i][0], pts[i][1]);
    }
    g.stroke({
      width: 3.5,
      color: coreColor,
      alpha: alpha * 0.9,
      join: 'miter',
      cap: 'butt',
    });
  }

  // 每格绘制小方向箭头（长直线每 2 格一个、拐角与首尾格必画，干净不杂乱）
  for (let i = 0; i < seg.cells.length; i++) {
    const c = seg.cells[i];
    const isCorner =
      c.dirIn !==
      (c.dirOut === 'north'
        ? 'south'
        : c.dirOut === 'south'
          ? 'north'
          : c.dirOut === 'east'
            ? 'west'
            : 'east');
    const shouldDraw =
      seg.cells.length <= 3 ||
      i === 0 ||
      i === seg.cells.length - 1 ||
      isCorner ||
      i % 2 === 0;
    if (!shouldDraw) continue;

    const cx = c.x * CELL_SIZE + half;
    const cy = c.y * CELL_SIZE + half;
    drawArrowHead(
      g,
      cx,
      cy,
      c.dirOut,
      isPipe ? 3.2 : 3.8,
      CANVAS_PALETTE.beltArrow,
      alpha * 0.95,
    );
  }
}

/** 绘制地面传送带层。 */
export function buildBeltsLayer(
  layout: ResolvedBaseLayout,
  pipeFocus: boolean,
): Container {
  const container = new Container();
  const g = new Graphics();
  const alpha = pipeFocus ? 0.14 : 0.92;
  for (const seg of layout.belts) {
    drawPathSegment(g, seg, 'belt', alpha);
  }
  container.addChild(g);
  return container;
}

/** 绘制高架管道层、1×1 管道物流件及基地内部暗管配对弧线。 */
export function buildPipesLayer(
  layout: ResolvedBaseLayout,
  pipeFocus: boolean,
): Container {
  const container = new Container();
  const g = new Graphics();
  const alpha = pipeFocus ? 1 : 0.88;

  // 1. 高架管道折线
  for (const seg of layout.pipes) {
    drawPathSegment(g, seg, 'pipe', alpha);
  }

  // 2. 高架管道 1×1 物流件
  for (const b of layout.buildings) {
    if (!b.isPipeLayer) continue;
    drawLogisticsFitting(g, b, true, alpha);
  }

  // 3. 暗管配对轻虚线弧（视觉一眼确认入口→出口配对）
  for (const pair of layout.conduits) {
    const x0 = pair.from[0] * CELL_SIZE + CELL_SIZE / 2;
    const y0 = pair.from[1] * CELL_SIZE + CELL_SIZE / 2;
    const x1 = pair.to[0] * CELL_SIZE + CELL_SIZE / 2;
    const y1 = pair.to[1] * CELL_SIZE + CELL_SIZE / 2;
    const dx = x1 - x0;
    const dy = y1 - y0;
    const dist = Math.hypot(dx, dy);
    const bend = Math.min(48, dist * 0.18);
    const mx = (x0 + x1) / 2 - (dy / (dist || 1)) * bend;
    const my = (y0 + y1) / 2 + (dx / (dist || 1)) * bend;

    const steps = Math.max(8, Math.floor(dist / 14));
    for (let i = 0; i < steps; i += 2) {
      const t0 = i / steps;
      const t1 = Math.min(1, (i + 1) / steps);
      const qx0 = (1 - t0) * (1 - t0) * x0 + 2 * (1 - t0) * t0 * mx + t0 * t0 * x1;
      const qy0 = (1 - t0) * (1 - t0) * y0 + 2 * (1 - t0) * t0 * my + t0 * t0 * y1;
      const qx1 = (1 - t1) * (1 - t1) * x0 + 2 * (1 - t1) * t1 * mx + t1 * t1 * x1;
      const qy1 = (1 - t1) * (1 - t1) * y0 + 2 * (1 - t1) * t1 * my + t1 * t1 * y1;
      g.moveTo(qx0, qy0).lineTo(qx1, qy1);
    }
    g.stroke({ width: 1.5, color: CANVAS_PALETTE.conduitArc, alpha: 0.75 });
    g.circle(x0, y0, 4).fill({ color: CANVAS_PALETTE.conduitArc, alpha: 0.9 });
    g.circle(x1, y1, 4)
      .fill({ color: 0xffffff, alpha: 1 })
      .stroke({ width: 1.8, color: CANVAS_PALETTE.conduitArc, alpha: 0.95 });
  }

  container.addChild(g);
  return container;
}

/** 绘制物理端口刻度层（明确区分传送带方口/管道圆口、输入/输出/激活、已接通/悬空）。 */
export function buildPortsLayer(
  layout: ResolvedBaseLayout,
  topology: StaticTopology,
  layers: LayerVisibility,
): Container {
  const container = new Container();
  const g = new Graphics();

  for (const b of layout.buildings) {
    if (b.logisticsKind !== null) continue;
    if (b.isPipeLayer && !layers.pipe) continue;
    if (!b.isPipeLayer && !layers.ground) continue;
    if (layers.pipeFocus && !b.hasPipePort) continue;

    const connList = topology.buildingPorts.get(b.index) ?? [];
    b.ports.forEach((p, idx) => {
      if (p.kind === 'pipe' && !layers.pipe) return;
      if (p.kind === 'belt' && layers.pipeFocus) return;

      const conn = connList[idx];
      const connected = conn?.connected ?? false;
      const cx = p.x * CELL_SIZE + CELL_SIZE / 2;
      const cy = p.y * CELL_SIZE + CELL_SIZE / 2;
      const [ex, ey] = dirEdgeCenter(cx, cy, p.dir, CELL_SIZE / 2 - 2);

      const color =
        p.flow === 'input'
          ? CANVAS_PALETTE.portInput
          : p.flow === 'activation_input'
            ? CANVAS_PALETTE.portActivation
            : CANVAS_PALETTE.portOutput;

      if (p.kind === 'pipe') {
        if (connected) {
          g.circle(ex, ey, 4)
            .fill({ color })
            .stroke({ width: 1, color: 0xffffff });
        } else {
          g.circle(ex, ey, 4)
            .fill({ color: 0xffffff })
            .stroke({ width: 1.5, color });
        }
      } else {
        const isHoriz = p.dir === 'east' || p.dir === 'west';
        const rw = isHoriz ? 5 : 9;
        const rh = isHoriz ? 9 : 5;
        if (connected) {
          g.rect(ex - rw / 2, ey - rh / 2, rw, rh)
            .fill({ color })
            .stroke({ width: 1, color: 0xffffff });
        } else {
          g.rect(ex - rw / 2, ey - rh / 2, rw, rh)
            .fill({ color: 0xffffff })
            .stroke({ width: 1.5, color });
        }
      }
    });
  }

  container.addChild(g);
  return container;
}

/** 绘制静态错误格、选中工业黄标尺框、悬停框及上下游链路追踪高亮。 */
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

  // 3. 当前选中实体：终末地工业信号黄 + 碳黑精密外框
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
    const x = hx * CELL_SIZE;
    const y = hy * CELL_SIZE;
    const selectedKey = selection ? selectionToKey(selection) : null;
    void selectedKey;
    g.rect(x + 0.5, y + 0.5, CELL_SIZE - 1, CELL_SIZE - 1).stroke({
      width: 1.2,
      color: CANVAS_PALETTE.signalStroke,
      alpha: 0.55,
    });
  }

  container.addChild(g);
  return container;
}
