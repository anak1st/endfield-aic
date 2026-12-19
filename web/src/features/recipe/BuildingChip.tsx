/**
 * 可点击设备条：图标 + 名称，是配方卡与配方视图的统一设备单元。
 */

import type { BuildingDef } from '@/domain/model/catalog';
import { BuildingIcon } from '@/ui/BuildingIcon';

interface BuildingChipProps {
  buildingId: string;
  building: BuildingDef | undefined;
  /** 点击回调；未提供时渲染为静态标签。 */
  onPick?: (buildingId: string) => void;
  /** 底色语义：卡片内的设备用 `muted`，详情区用 `card`。 */
  tone?: 'card' | 'muted';
}

export function BuildingChip({
  buildingId,
  building,
  onPick,
  tone = 'card',
}: BuildingChipProps) {
  const label = building?.name ?? buildingId;
  const className = `inline-flex h-6 min-w-0 items-center gap-1 rounded-[2px] border border-border px-1.5 text-3xs text-foreground transition-colors hover:bg-accent ${
    tone === 'muted' ? 'bg-background/70' : 'bg-card'
  } ${
    onPick ? 'cursor-pointer' : ''
  }`;

  const content = (
    <>
      <BuildingIcon
        buildingId={buildingId}
        className="h-4 w-4 shrink-0"
        fallbackIconClassName="h-3 w-3"
      />
      <span className="max-w-[140px] truncate">{label}</span>
    </>
  );

  if (!onPick) {
    return (
      <span className={className} title={label}>
        {content}
      </span>
    );
  }

  return (
    <button
      type="button"
      onClick={() => onPick(buildingId)}
      className={className}
      title={`查看设备：${label}`}
    >
      {content}
    </button>
  );
}
