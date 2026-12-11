/**
 * 地面层建筑主体绘制与物理端口刻度层。
 *
 * 后续接入自研重绘俯视矢量/贴图表现时，主要在此文件内演进。
 */

import { Container, Graphics, Text } from 'pixi.js';
import { type ResolvedBaseLayout, directionDelta } from '@/domain/geometry';
import {
  CANVAS_PALETTE,
  CATEGORY_STYLES,
  shortBuildingName,
} from '@/domain/palette';
import type { StaticTopology } from '@/domain/topology';
import type { Direction, ItemDef } from '@/domain/types';
import type { LayerVisibility } from '@/store/workspaceStore';
import { CELL_SIZE, dirEdgeCenter, drawLogisticsFitting } from './primitives';

/** 绘制地面层全部建筑与 1×1 地面物流件。 */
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

    g.rect(x, y, w, h)
      .fill({ color: fillColor, alpha })
      .stroke({ width: b.unpowered ? 2 : 1.2, color: strokeColor, alpha });

    // 顶部 3px 极细职能识别色条
    g.rect(x + 0.5, y + 0.5, w - 1, 3).fill({
      color: b.disabled ? 0x9ca3af : style.accent,
      alpha,
    });

    // 朝向微标识
    const orientDir = (['north', 'east', 'south', 'west'] as Direction[])[
      (((b.rot / 90) % 4) + 4) % 4
    ];
    const [odx, ody] = directionDelta(orientDir);
    g.circle(
      x + w / 2 + odx * (w / 2 - 4),
      y + h / 2 + ody * (h / 2 - 4),
      1.8,
    ).fill({ color: strokeColor, alpha: alpha * 0.6 });

    if (b.disabled) {
      g.moveTo(x + 2, y + h - 2)
        .lineTo(x + w - 2, y + 2)
        .stroke({ width: 1, color: 0x9ca3af, alpha: alpha * 0.7 });
    }

    if (!dimmed && (b.width >= 2 || b.height >= 2)) {
      const textRes = Math.max(2, Math.ceil(window.devicePixelRatio || 1));
      const minDim = Math.min(w, h);
      const isNarrow = minDim < 40;
      const logicalSize =
        minDim >= 96 ? 12.5 : minDim >= 60 ? 11 : isNarrow ? 8.5 : 9.5;
      const shortName = shortBuildingName(b.def.name);
      const displayTitle =
        b.width === 1 && b.height >= 2 ? shortName.slice(0, 2) : shortName;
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

/** 绘制物理端口刻度层（区分传送带方口/管道圆口、输入/输出/激活、已接通/悬空）。 */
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

      const connected = connList[idx]?.connected ?? false;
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
