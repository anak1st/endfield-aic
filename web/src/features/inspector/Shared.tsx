/**
 * 检视面板坐标聚焦与实体摘要辅助函数。
 */

import { formationBuildingTitle } from '@/domain/production/formations';
import type { ResolvedBaseLayout } from '@/domain/layout/geometry';
import type { SelectionRef } from '@/domain/model/viewport';

/** 计算选中引用对应的基地聚焦格坐标。 */
export function getSelectionFocusCell(
  layout: ResolvedBaseLayout,
  ref: SelectionRef,
): [number, number] | null {
  if (ref.type === 'building') {
    const b = layout.buildings[ref.index];
    return b
      ? [b.x + Math.floor(b.width / 2), b.y + Math.floor(b.height / 2)]
      : null;
  }
  if (ref.type === 'formation') {
    const formation = layout.formations[ref.index];
    return formation
      ? [
          formation.rect.x + Math.floor(formation.rect.width / 2),
          formation.rect.y + Math.floor(formation.rect.height / 2),
        ]
      : null;
  }
  const seg =
    ref.type === 'belt' ? layout.belts[ref.index] : layout.pipes[ref.index];
  const mid = seg?.cells[Math.floor(seg.cells.length / 2)];
  return mid ? [mid.x, mid.y] : null;
}

/** 生成选中引用的简短中文描述文案。 */
export function describeSelectionRef(
  layout: ResolvedBaseLayout,
  ref: SelectionRef,
): string {
  if (ref.type === 'building') {
    const b = layout.buildings[ref.index];
    return b ? `${b.def.name} (${b.x},${b.y})` : `建筑 #${ref.index}`;
  }
  if (ref.type === 'belt') {
    const seg = layout.belts[ref.index];
    return `传送带 #${ref.index} (${seg?.cells.length ?? 0}格)`;
  }
  if (ref.type === 'formation') {
    const formation = layout.formations[ref.index];
    return formation
      ? formationBuildingTitle(
          formation.theoreticalKind,
          formation.theoreticalLayers,
        )
      : `阵列区 #${ref.index}`;
  }
  const seg = layout.pipes[ref.index];
  return `高架管道 #${ref.index} (${seg?.cells.length ?? 0}格)`;
}
