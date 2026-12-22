/**
 * 建筑素材双图对照卡片网格：图标与 2D 结构图。
 */

import { Badge } from '@/ui/Badge';
import {
  buildingIconUrl,
  hasBuildingUiIcon,
} from '@/domain/view/catalogDisplay';
import { CATEGORY_STYLES, modeZh } from '@/domain/view/palette';
import type { BuildingDef } from '@/domain/model/catalog';
import { ASSET_STAGE_STYLE, AssetImage } from '@/ui/AssetImage';
import { GALLERY_CARD_HEIGHT_CLASS } from './galleryCardStyle';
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
    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4 xl:grid-cols-5 2xl:grid-cols-6 min-[1800px]:grid-cols-8">
      {buildings.map((b) => {
        const catStyle = CATEGORY_STYLES[b.category];
        const active = selectedId === b.id;
        const buildableIcon = hasBuildingUiIcon(b.id);
        return (
          <button
            key={b.id}
            type="button"
            aria-pressed={active}
            onClick={() => onSelect(b)}
            className={`flex flex-col rounded-[2px] border bg-card p-2 text-left transition-colors cursor-pointer ${GALLERY_CARD_HEIGHT_CLASS} ${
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

            {/* 两块对照：图标 / 结构（统一展台底色，减少内框线噪音） */}
            <div className="mt-2 grid grid-cols-2 gap-2">
              <div className="flex flex-col">
                <div
                  className="flex h-[82px] items-center justify-center overflow-hidden p-1.5"
                  style={ASSET_STAGE_STYLE}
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
                      暂无面板图标
                    </span>
                  )}
                </div>
                <span className="font-mono mt-1 text-center text-3xs text-muted-foreground">
                  图标
                </span>
              </div>

              <div className="flex flex-col">
                <div
                  className="flex h-[82px] items-center justify-center overflow-hidden p-1.5"
                  style={ASSET_STAGE_STYLE}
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
            </div>

            <div className="mt-2 flex flex-wrap items-center gap-1 text-3xs text-muted-foreground">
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
