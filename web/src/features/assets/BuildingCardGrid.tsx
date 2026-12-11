/**
 * 建筑图标与参考俯视图双图并排卡片网格。
 */

import { Badge } from '@/components/ui/badge';
import { buildingIconUrl, buildingTopDownRefUrl } from '@/domain/assets';
import { CATEGORY_STYLES, modeZh } from '@/domain/palette';
import type { BuildingDef } from '@/domain/types';
import { AssetImage, CHECKER_BG_STYLE } from './AssetImage';

interface BuildingCardGridProps {
  buildings: BuildingDef[];
  selectedId: string | null;
  onSelect: (building: BuildingDef) => void;
}

export function BuildingCardGrid({
  buildings,
  selectedId,
  onSelect,
}: BuildingCardGridProps) {
  return (
    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5">
      {buildings.map((b) => {
        const catStyle = CATEGORY_STYLES[b.category];
        const active = selectedId === b.id;
        return (
          <button
            key={b.id}
            type="button"
            onClick={() => onSelect(b)}
            className={`flex flex-col border bg-card p-2.5 text-left transition-colors cursor-pointer ${
              active
                ? 'border-foreground ring-1 ring-signal'
                : 'border-border hover:border-foreground/40'
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <div className="flex items-center gap-1.5">
                  <span
                    className="h-2 w-2 shrink-0"
                    style={{ backgroundColor: catStyle.accentCss }}
                  />
                  <span className="truncate text-xs font-semibold text-foreground">
                    {b.name}
                  </span>
                </div>
                <div className="font-mono-tech mt-0.5 truncate text-[10px] text-muted-foreground">
                  {b.id}
                </div>
              </div>
              <Badge
                variant="outline"
                className="shrink-0 font-mono-tech text-[10px]"
              >
                {b.width}×{b.height}
              </Badge>
            </div>

            <div className="mt-2 grid grid-cols-2 gap-2">
              <div className="flex flex-col">
                <div
                  className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 p-1.5"
                  style={CHECKER_BG_STYLE}
                >
                  <AssetImage
                    src={buildingIconUrl(b.id)}
                    alt={`${b.name} UI 图标`}
                    className="h-full w-full object-contain"
                  />
                </div>
                <span className="font-mono-tech mt-1 text-center text-[9px] text-muted-foreground">
                  UI 图标
                </span>
              </div>
              <div className="flex flex-col">
                <div
                  className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 p-1.5"
                  style={CHECKER_BG_STYLE}
                >
                  <AssetImage
                    src={buildingTopDownRefUrl(b.id)}
                    alt={`${b.name} 参考俯视图`}
                    className="h-full w-full object-contain"
                    fallbackText="暂无参考俯视图"
                  />
                </div>
                <span className="font-mono-tech mt-1 text-center text-[9px] text-muted-foreground">
                  参考俯视图
                </span>
              </div>
            </div>

            <div className="mt-2 flex flex-wrap items-center gap-1 border-t border-border/60 pt-1.5 text-[10px] text-muted-foreground">
              <span>{catStyle.label}</span>
              <span>·</span>
              <span>{b.modes.map(modeZh).join('/')}</span>
              <span>·</span>
              <span className="font-mono-tech">{b.ports.length}口</span>
            </div>
          </button>
        );
      })}
    </div>
  );
}
