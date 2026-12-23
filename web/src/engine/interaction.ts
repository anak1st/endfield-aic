/**
 * 2D 俯视画布的网格命中检测与悬停摘要构造。
 *
 * 纯相机变换（平移 / 缩放 / 视图旋转）统一见 `camera.ts`，本模块只处理已换算到网格坐标后的语义。
 */

import {
  isPipeControlledBuilding,
  type ResolvedBaseLayout,
  type ResolvedBuilding,
} from '@/domain/layout/geometry';
import type {
  HoverInfo,
  LayerVisibility,
  SelectionRef,
} from '@/domain/model/viewport';

/** 暗管端点与带支架管道物流件归管道图层控制，其余地面建筑归地面图层控制。 */
function groundBuildingVisible(
  layout: ResolvedBaseLayout,
  layers: LayerVisibility,
  buildingIndex: number,
): boolean {
  const def = layout.buildings[buildingIndex]?.def;
  return def && isPipeControlledBuilding(def) ? layers.pipe : layers.ground;
}

/** 按当前可见图层与管道专注优先级执行单元格命中检测。 */
export function hitTestCell(
  layout: ResolvedBaseLayout,
  layers: LayerVisibility,
  gx: number,
  gy: number,
  includeFormation = true,
): SelectionRef | null {
  const flat = gy * layout.width + gx;
  const pipeFit = layout.pipeFittingAt[flat];
  const pipeSeg = layout.pipeSegmentAt[flat];
  const groundB = layout.groundBuildingAt[flat];
  const beltSeg = layout.groundBeltAt[flat];

  if (layers.pipeFocus && layers.pipe) {
    if (pipeFit !== -1) return { type: 'building', index: pipeFit };
    if (pipeSeg !== -1) return { type: 'pipe', index: pipeSeg, cell: [gx, gy] };
    if (groundB !== -1 && groundBuildingVisible(layout, layers, groundB)) {
      return { type: 'building', index: groundB };
    }
    if (layers.ground && beltSeg !== -1) {
      return { type: 'belt', index: beltSeg, cell: [gx, gy] };
    }
    const formation =
      includeFormation && layers.formation ? layout.formationAt[flat] : -1;
    if (formation !== -1) return { type: 'formation', index: formation };
    return null;
  }

  if (layers.pipe && pipeFit !== -1) {
    return { type: 'building', index: pipeFit };
  }
  if (groundB !== -1 && groundBuildingVisible(layout, layers, groundB)) {
    return { type: 'building', index: groundB };
  }
  if (layers.pipe && pipeSeg !== -1) {
    return { type: 'pipe', index: pipeSeg, cell: [gx, gy] };
  }
  if (layers.ground && beltSeg !== -1) {
    return { type: 'belt', index: beltSeg, cell: [gx, gy] };
  }
  if (includeFormation && layers.formation) {
    const formation = layout.formationAt[flat];
    if (formation !== -1) return { type: 'formation', index: formation };
  }
  return null;
}

/**
 * 按当前可见图层列出该格的全部可选对象（用于同格多设备时的选择弹窗）。
 * 顺序从上到下：高架管道层（物流件 → 管道段）→ 地面层（建筑 → 传送带段），去重后返回。
 */
export function hitTestCandidates(
  layout: ResolvedBaseLayout,
  layers: LayerVisibility,
  gx: number,
  gy: number,
  includeFormation = true,
): SelectionRef[] {
  if (gx < 0 || gy < 0 || gx >= layout.width || gy >= layout.height) return [];
  const flat = gy * layout.width + gx;
  const result: SelectionRef[] = [];
  const seen = new Set<string>();
  const add = (ref: SelectionRef): void => {
    const key = `${ref.type}:${ref.index}`;
    if (seen.has(key)) return;
    seen.add(key);
    result.push(ref);
  };

  if (layers.pipe) {
    const pipeFit = layout.pipeFittingAt[flat];
    if (pipeFit !== -1) add({ type: 'building', index: pipeFit });
    const pipeSeg = layout.pipeSegmentAt[flat];
    if (pipeSeg !== -1) add({ type: 'pipe', index: pipeSeg, cell: [gx, gy] });
  }
  const groundB = layout.groundBuildingAt[flat];
  if (groundB !== -1 && groundBuildingVisible(layout, layers, groundB)) {
    add({ type: 'building', index: groundB });
  }
  if (layers.ground) {
    const beltSeg = layout.groundBeltAt[flat];
    if (beltSeg !== -1) add({ type: 'belt', index: beltSeg, cell: [gx, gy] });
  }
  if (includeFormation && layers.formation) {
    const formation = layout.formationAt[flat];
    if (formation !== -1) add({ type: 'formation', index: formation });
  }
  return result;
}

/** 从指定格坐标构造画布悬停格命中摘要。 */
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

/** 当前悬停格命中的建筑；传送带、管道与空地返回 null。 */
export function hoveredBuilding(
  layout: ResolvedBaseLayout,
  layers: LayerVisibility,
  hover: HoverInfo | null,
): ResolvedBuilding | null {
  if (
    !hover ||
    hover.x < 0 ||
    hover.y < 0 ||
    hover.x >= layout.width ||
    hover.y >= layout.height
  ) {
    return null;
  }
  const hit = hitTestCell(layout, layers, hover.x, hover.y);
  if (!hit || hit.type !== 'building') return null;
  return layout.buildings[hit.index] ?? null;
}
