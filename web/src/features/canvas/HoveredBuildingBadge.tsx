/**
 * 画布 HUD 的悬停设备标识：设备图标 + 名称。
 */

import type { ResolvedBuilding } from '@/domain/layout/geometry';
import { BuildingIcon } from '@/ui/BuildingIcon';

export function HoveredBuildingBadge({
  building,
}: {
  building: ResolvedBuilding;
}) {
  return (
    <div
      title={`当前悬浮设备：${building.def.name}`}
      className="pointer-events-auto flex h-7 items-center gap-1.5 rounded-[2px] border border-border bg-card/90 px-2 text-2xs text-foreground shadow-sm backdrop-blur-xs"
    >
      <BuildingIcon
        buildingId={building.def.id}
        className="h-4 w-4 shrink-0"
        fallbackIconClassName="h-3.5 w-3.5"
      />
      <span className="max-w-[220px] truncate">{building.def.name}</span>
    </div>
  );
}
