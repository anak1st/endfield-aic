/**
 * 建筑素材三图对照卡片网格：图标、原始俯视图、2D 矢量重绘图。
 */

import { Badge } from '@/components/ui/badge';
import {
  buildingIconUrl,
  buildingTopDownRefUrl,
  hasBuildingUiIcon,
} from '@/domain/assets';
import { CATEGORY_STYLES, modeZh } from '@/domain/palette';
import type { BuildingDef } from '@/domain/types';
import { AssetImage, CHECKER_BG_STYLE } from './AssetImage';
import { VectorPreviewImage } from './VectorPreviewImage';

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
    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-4">
      {buildings.map((b) => {
        const catStyle = CATEGORY_STYLES[b.category];
        const active = selectedId === b.id;
        const buildableIcon = hasBuildingUiIcon(b.id);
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

            {/* 三块对照：图标 / 俯视图 / 重绘图 */}
            <div className="mt-2 grid grid-cols-3 gap-1.5">
              <div className="flex flex-col">
                <div
                  className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 p-1"
                  style={CHECKER_BG_STYLE}
                >
                  {buildableIcon ? (
                    <AssetImage
                      src={buildingIconUrl(b.id)}
                      alt={`${b.name} 图标`}
                      className="h-full w-full object-contain"
                      fallbackText="无图标"
                    />
                  ) : (
                    <span className="font-mono-tech text-center text-[9px] text-muted-foreground">
                      不可建造
                    </span>
                  )}
                </div>
                <span className="font-mono-tech mt-1 text-center text-[9px] text-muted-foreground">
                  图标
                </span>
              </div>

              <div className="flex flex-col">
                <div
                  className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 p-1"
                  style={CHECKER_BG_STYLE}
                >
                  <AssetImage
                    src={buildingTopDownRefUrl(b.id)}
                    alt={`${b.name} 俯视图`}
                    className="h-full w-full object-contain"
                    fallbackText="暂无"
                  />
                </div>
                <span className="font-mono-tech mt-1 text-center text-[9px] text-muted-foreground">
                  俯视图
                </span>
              </div>

              <div className="flex flex-col">
                <div
                  className="flex aspect-square items-center justify-center overflow-hidden border border-border/80 bg-white p-1"
                >
                  <VectorPreviewImage
                    building={b}
                    className="h-full w-full object-contain"
                  />
                </div>
                <span className="font-mono-tech mt-1 text-center text-[9px] text-muted-foreground">
                  重绘图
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
