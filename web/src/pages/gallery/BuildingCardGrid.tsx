/**
 * 建筑素材三图对照卡片网格：图标、2D 结构图、原始俯视图参考。
 */

import { Badge } from '@/ui/Badge';
import {
  buildingIconUrl,
  buildingTopDownRefUrl,
  hasBuildingUiIcon,
} from '@/domain/catalog';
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
            className={`flex flex-col border bg-card p-2 text-left transition-colors cursor-pointer ${
              active
                ? 'border-foreground shadow-[inset_0_0_0_1.5px_var(--signal)]'
                : 'border-border hover:border-foreground/40'
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <div className="flex items-center gap-2">
                  <span
                    className="h-2 w-2 shrink-0"
                    style={{ backgroundColor: catStyle.accentCss }}
                  />
                  <span className="truncate text-2xs font-semibold text-foreground">
                    {b.name}
                  </span>
                </div>
                <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                  {b.id}
                </div>
              </div>
              <Badge
                variant="outline"
                className="shrink-0 font-mono text-2xs"
              >
                {b.width}×{b.height}
              </Badge>
            </div>

            {/* 三块对照：图标 / 结构 / 俯视图参考 */}
            <div className="mt-2 grid grid-cols-3 gap-2">
              <div className="flex flex-col">
                <div
                  className="flex h-24 items-center justify-center overflow-hidden border border-border/80 bg-white p-1"
                >
                  {buildableIcon ? (
                    <AssetImage
                      src={buildingIconUrl(b.id)}
                      alt={`${b.name} 图标`}
                      className="h-full w-full object-contain"
                      fallbackText="无图标"
                    />
                  ) : (
                    <span className="font-mono text-center text-3xs text-muted-foreground">
                      不可建造
                    </span>
                  )}
                </div>
                <span className="font-mono mt-1 text-center text-3xs text-muted-foreground">
                  图标
                </span>
              </div>

              <div className="flex flex-col">
                <div
                  className="flex h-24 items-center justify-center overflow-hidden border border-border/80 p-1"
                  style={CHECKER_BG_STYLE}
                >
                  <VectorPreviewImage
                    building={b}
                    className="h-full w-full object-contain"
                  />
                </div>
                <span className="font-mono mt-1 text-center text-3xs text-muted-foreground">
                  结构
                </span>
              </div>

              <div className="flex flex-col">
                <div
                  className="flex h-24 items-center justify-center overflow-hidden border border-border/80 p-1"
                  style={CHECKER_BG_STYLE}
                >
                  <AssetImage
                    src={buildingTopDownRefUrl(b.id)}
                    alt={`${b.name} 俯视图`}
                    className="h-full w-full object-contain"
                    fallbackText="暂无"
                  />
                </div>
                <span className="font-mono mt-1 text-center text-3xs text-muted-foreground">
                  俯视图参考
                </span>
              </div>
            </div>

            <div className="mt-2 flex flex-wrap items-center gap-1 border-t border-border/60 pt-2 text-3xs text-muted-foreground">
              <span className="font-mono uppercase tracking-wider">BUILDING</span>
              <span>·</span>
              <span>{catStyle.label}</span>
              <span>·</span>
              <span>{b.modes.map(modeZh).join('/')}</span>
              <span>·</span>
              <span className="font-mono">{b.ports.length}口</span>
            </div>
          </button>
        );
      })}
    </div>
  );
}
