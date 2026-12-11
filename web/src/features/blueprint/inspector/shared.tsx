/**
 * 检视面板公共小组件与坐标/实体跳转辅助函数。
 */

import type { ResolvedBaseLayout } from '@/domain/geometry';
import type { SelectionRef } from '@/domain/types';

/** 从校验文本中提取形如 `(x, y)` 或 `[x, y]` 的坐标以便一键跳转。 */
export function extractCoord(msg: string): [number, number] | null {
  const m = msg.match(/[([（]\s*(\d+)\s*,\s*(\d+)\s*[)\]）]/);
  if (!m) return null;
  return [Number(m[1]), Number(m[2])];
}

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
  const seg = layout.pipes[ref.index];
  return `高架管道 #${ref.index} (${seg?.cells.length ?? 0}格)`;
}

/** 检视面板通用键值展示行（可选前置 16×16 物品/设备小图标）。 */
export function KVRow({
  label,
  value,
  mono = false,
  iconSrc,
}: {
  label: string;
  value: string;
  mono?: boolean;
  iconSrc?: string;
}) {
  return (
    <div className="flex items-center justify-between gap-2 py-1 text-xs">
      <span className="shrink-0 text-muted-foreground">{label}</span>
      <span
        className={
          mono
            ? 'font-mono-tech flex items-center justify-end gap-1.5 text-right font-medium text-foreground'
            : 'flex items-center justify-end gap-1.5 text-right font-medium text-foreground'
        }
      >
        {iconSrc && (
          <img
            src={iconSrc}
            alt=""
            className="h-4 w-4 shrink-0 object-contain"
          />
        )}
        <span>{value}</span>
      </span>
    </div>
  );
}
