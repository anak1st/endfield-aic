/**
 * 地面层建筑主体绘制与可选物理端口诊断刻度层。
 *
 * 常规建筑使用 `sprites/` 提供的方案 A 纯矢量共享 `GraphicsContext`；
 * 已完成独立核心机芯绘制的建筑不再叠加中文名称文字，未绘制建筑暂保留短名过渡。
 */

import { Container, Graphics, Text } from 'pixi.js';
import {
  isPipeControlledBuilding,
  pipeCollisionHeight,
  pipeHeightBand,
  type ResolvedBaseLayout,
} from '@/domain/layout/geometry';
import { CANVAS_PALETTE, shortBuildingName } from '@/domain/view/palette';
import type { StaticTopology } from '@/domain/layout/topology';
import type { LayerVisibility } from '@/domain/model/viewport';
import {
  createBuildingSprite,
  createLogisticsFittingSprite,
  hasCustomBuildingSprite,
} from '../sprites';
import { CELL_SIZE, dirEdgeCenter } from './primitives';

/** 按是否允许高架管道跨越拆开的地面建筑图层。 */
export interface GroundBuildingLayers {
  /** 允许高架管道穿过的地面设备：位于在途物品之上、管道之下。 */
  passThrough: Container;
  /** 其余地面设备：位于管道之上。 */
  blocking: Container;
}

/** 绘制地面层建筑与 1×1 地面物流件，并按高架管道跨越权限分层。 */
export function buildGroundBuildingLayers(
  layout: ResolvedBaseLayout,
  pipeFocus: boolean,
  layers: Pick<LayerVisibility, 'ground' | 'pipe'>,
): GroundBuildingLayers {
  const passThrough = new Container();
  const blocking = new Container();
  const focusOverlays = new Map<Container, Graphics>();
  const pipeHeight = pipeCollisionHeight();

  const focusOverlayFor = (target: Container): Graphics => {
    let overlay = focusOverlays.get(target);
    if (!overlay) {
      overlay = new Graphics();
      focusOverlays.set(target, overlay);
    }
    return overlay;
  };

  for (const b of layout.buildings) {
    if (b.isPipeLayer) continue;
    const pipeControlled = isPipeControlledBuilding(b.def, pipeHeight);
    if (pipeControlled ? !layers.pipe : !layers.ground) continue;
    const target =
      pipeHeightBand(b.def, pipeHeight) === 'below' ? passThrough : blocking;
    const dimmed = pipeFocus && !b.hasPipePort;
    const alpha =
      b.logisticsChannel === 'pipe'
        ? pipeFocus
          ? 1
          : 0.94
        : dimmed
          ? 0.16
          : 1;

    if (b.logisticsKind !== null) {
      target.addChild(
        createLogisticsFittingSprite(
          b,
          b.logisticsChannel === 'pipe',
          alpha,
        ),
      );
      continue;
    }

    target.addChild(createBuildingSprite(b, alpha));

    if (pipeFocus && b.hasPipePort) {
      focusOverlayFor(target)
        .roundRect(
          b.x * CELL_SIZE + 1,
          b.y * CELL_SIZE + 1,
          b.width * CELL_SIZE - 2,
          b.height * CELL_SIZE - 2,
          3,
        )
        .stroke({ width: 1.6, color: CANVAS_PALETTE.pipeArrow, alpha: 0.9 });
    }

    // 已完成精绘核心机芯的建筑取消文字叠加；尚未精绘的建筑暂留短名过渡
    if (
      !dimmed &&
      !hasCustomBuildingSprite(b.def.id) &&
      (b.width >= 2 || b.height >= 2)
    ) {
      const w = b.width * CELL_SIZE - 2;
      const h = b.height * CELL_SIZE - 2;
      const x = b.x * CELL_SIZE + 1;
      const y = b.y * CELL_SIZE + 1;
      const textRes = Math.max(2, Math.ceil(window.devicePixelRatio || 1));
      const minDim = Math.min(w, h);
      const isNarrow = minDim < 40;
      const logicalSize =
        minDim >= 96 ? 12 : minDim >= 60 ? 10.5 : isNarrow ? 8.5 : 9.5;
      const shortName = shortBuildingName(b.def.name);
      const displayTitle =
        b.width === 1 && b.height >= 2 ? shortName.slice(0, 2) : shortName;

      const title = new Text({
        text: displayTitle,
        style: {
          fontFamily:
            '"MiSans VF", "PingFang SC", "Microsoft YaHei", sans-serif',
          fontSize: logicalSize * 2,
          fontWeight: '600',
          fill: b.disabled ? 0x6b7280 : 0x1e293b,
        },
        resolution: textRes,
      });
      title.scale.set(0.5);
      title.anchor.set(0.5, 0.5);
      title.position.set(x + w / 2, y + h / 2);
      target.addChild(title);
    }
  }

  for (const [target, overlay] of focusOverlays) {
    target.addChild(overlay);
  }
  return { passThrough, blocking };
}

/** 绘制可选的物理端口诊断刻度层（区分传送带方口/管道圆口、输入/输出/激活、已接通/悬空）。 */
export function buildPortsLayer(
  layout: ResolvedBaseLayout,
  topology: StaticTopology,
  layers: LayerVisibility,
): Container {
  const container = new Container();
  const g = new Graphics();

  for (const b of layout.buildings) {
    if (b.logisticsKind !== null) continue;
    const pipeControlled = isPipeControlledBuilding(b.def);
    if (pipeControlled && !layers.pipe) continue;
    if (!pipeControlled && !layers.ground) continue;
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
