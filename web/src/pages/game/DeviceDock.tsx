/**
 * 底部居中建造栏：
 *
 * - 底部常驻快捷条采用 `ControlGroup` 与左下角图层按钮严格等高（`h-7`）：
 *   「传送带 (1)」「管道 (2)」为图标+快捷键按钮，与自适应宽度的设备栏入口连成一体；
 *   选中普通设备后再次点击该设备按钮即可取消选中，最右侧为展开/收起按钮，所有表面均不透明；
 * - 展开面板位于常驻快捷条正上方，固定两排正方形卡片高度，按游戏官方分类切换并按地区/基地自动过滤。
 */

import { Boxes, ChevronDown, ChevronUp, X } from 'lucide-react';
import { useMemo, useState } from 'react';
import {
  BUILDING_MAP,
  BUILDINGS,
  REGION_MAP,
} from '@/domain/catalog/data';
import type { BuildingCategory, PortKind } from '@/domain/model/catalog';
import {
  type BuildTool,
  getAvailablePathTools,
  getDockBuildingGroups,
  isSameBuildTool,
} from '@/domain/view/buildCatalog';
import { useGameStore } from '@/store/gameStore';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { ControlGroup } from '@/ui/ControlGroup';
import { ScrollArea } from '@/ui/ScrollArea';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { cn } from '@/ui/cn';

interface DeviceDockProps {
  /** 当前选中的建造工具；`null` 表示未处于建造模式。 */
  activeTool: BuildTool | null;
  /** 选中或取消选中建造工具。 */
  onSelectTool: (tool: BuildTool | null) => void;
}

/** 线路工具对应的单键快捷键展示。 */
const PATH_HOTKEY: Record<PortKind, string> = {
  belt: '1',
  pipe: '2',
};

/** 亮色不透明选中态：实心浅蓝底 + 清晰细蓝边，并在连体控件组中置顶边框。 */
const ACTIVE_ITEM_CLASS = 'z-10 border-sky-600 bg-sky-50 text-foreground';

export function DeviceDock({ activeTool, onSelectTool }: DeviceDockProps) {
  const viewRegion = useGameStore((s) => s.viewRegion);
  const viewZone = useGameStore((s) => s.viewZone);

  const [expanded, setExpanded] = useState(false);
  const [selectedCategory, setSelectedCategory] =
    useState<BuildingCategory | null>(null);

  const regionDef = viewRegion ? REGION_MAP.get(viewRegion) : undefined;
  const baseDef = useMemo(
    () => regionDef?.bases.find((b) => b.zone === viewZone),
    [regionDef, viewZone],
  );

  const pathTools = useMemo(
    () => getAvailablePathTools(regionDef),
    [regionDef],
  );
  const groups = useMemo(
    () => getDockBuildingGroups(regionDef, baseDef, BUILDINGS),
    [regionDef, baseDef],
  );

  const activeCategory: BuildingCategory | null = useMemo(() => {
    if (groups.length === 0) return null;
    if (
      selectedCategory &&
      groups.some((group) => group.category === selectedCategory)
    ) {
      return selectedCategory;
    }
    return groups[0].category;
  }, [groups, selectedCategory]);

  const currentGroup = useMemo(
    () => groups.find((group) => group.category === activeCategory) ?? null,
    [groups, activeCategory],
  );

  const activeBuildingDef =
    activeTool?.kind === 'building'
      ? (BUILDING_MAP.get(activeTool.buildingId) ?? null)
      : null;

  const togglePathTool = (channel: PortKind) => {
    const next: BuildTool = { kind: 'path', channel };
    onSelectTool(isSameBuildTool(activeTool, next) ? null : next);
  };

  const toggleBuildingTool = (buildingId: string) => {
    const next: BuildTool = { kind: 'building', buildingId };
    onSelectTool(isSameBuildTool(activeTool, next) ? null : next);
  };

  // 以默认态连体条宽度的一半锚定左起点：未选设备时视觉严格居中，
  // 选中设备后设备栏变宽并出现取消按钮时仅向右延展，传送带/管道/设备栏左起点纹丝不动。
  const barAnchorOffsetPx = pathTools.length > 1 ? 88 : 66;

  return (
    <div className="pointer-events-none flex w-full flex-col">
      {/* 展开态：普通设备分类面板悬浮在常驻快捷条正上方，固定两排正方形卡片高度，实心不透明 */}
      {expanded && groups.length > 0 && (
        <div
          role="region"
          aria-label="设备建造面板"
          className="aic-popover-in pointer-events-auto mb-1.5 w-full origin-bottom rounded-[2px] border border-border bg-card shadow-lg"
        >
          {/* 顶部分类标签栏与收起按钮 */}
          <div className="flex items-stretch justify-between gap-2 border-b border-border bg-muted pr-1">
            <div
              role="tablist"
              aria-label="设备分类"
              className="flex min-w-0 flex-1 items-stretch overflow-x-auto"
            >
              {groups.map((group) => {
                const isCurrent = group.category === activeCategory;
                return (
                  <button
                    key={group.category}
                    type="button"
                    role="tab"
                    aria-selected={isCurrent}
                    onClick={() => setSelectedCategory(group.category)}
                    className={cn(
                      'relative flex h-8 shrink-0 cursor-pointer items-center px-2.5 text-xs font-medium transition-colors',
                      isCurrent
                        ? 'bg-card text-foreground'
                        : 'text-muted-foreground hover:bg-secondary hover:text-foreground',
                    )}
                  >
                    <span>{group.label}</span>
                    {isCurrent && (
                      <span
                        aria-hidden
                        className="absolute inset-x-0 bottom-0 h-[2px] bg-sky-600"
                      />
                    )}
                  </button>
                );
              })}
            </div>
            <div className="flex shrink-0 items-center">
              <button
                type="button"
                aria-label="收起设备栏"
                title="收起设备栏"
                onClick={() => setExpanded(false)}
                className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-[2px] text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>

          {/* 固定两排正方形设备网格（2 × 78px + 6px 间距 + 16px 上下内边距 = 178px） */}
          {currentGroup && (
            <ScrollArea
              className="h-[178px]"
              viewportClassName="[&>div]:!block"
            >
              <div
                role="tabpanel"
                aria-label={currentGroup.label}
                className="grid grid-cols-4 gap-1.5 p-2 pr-3 sm:grid-cols-5 md:grid-cols-6"
              >
                {currentGroup.buildings.map((def) => {
                  const isActive =
                    activeTool?.kind === 'building' &&
                    activeTool.buildingId === def.id;
                  return (
                    <button
                      key={def.id}
                      type="button"
                      aria-pressed={isActive}
                      title={`${def.name} · ${def.width}×${def.height}`}
                      onClick={() => toggleBuildingTool(def.id)}
                      className={cn(
                        'group relative flex h-[78px] w-full cursor-pointer flex-col items-center justify-center gap-1 rounded-[2px] border px-1.5 pt-2 pb-1 text-center transition-colors',
                        isActive
                          ? ACTIVE_ITEM_CLASS
                          : 'border-border bg-background text-foreground hover:border-muted-foreground hover:bg-accent',
                      )}
                    >
                      <span className="font-mono absolute right-1 top-1 text-[9px] leading-none text-muted-foreground">
                        {def.width}×{def.height}
                      </span>
                      <BuildingIcon
                        buildingId={def.id}
                        alt=""
                        className="h-9 w-9 shrink-0"
                        fallbackIconClassName="h-4 w-4"
                      />
                      <span className="w-full truncate text-3xs font-medium leading-tight">
                        {def.name}
                      </span>
                    </button>
                  );
                })}
              </div>
            </ScrollArea>
          )}
        </div>
      )}

      {/* 底部居中连体快捷条：传送带(1) + 管道(2) + 设备栏/取消(×)/展开收起，与图层按钮等高(h-7) */}
      <div
        className="w-fit"
        style={{
          marginLeft: `max(0px, calc(50% - ${barAnchorOffsetPx}px))`,
        }}
      >
        <ControlGroup className="pointer-events-auto shadow-sm">
          {pathTools.map((channel) => {
            const def = BUILDING_MAP.get(channel);
            const label = def?.name ?? (channel === 'pipe' ? '管道' : '传送带');
            const hotkey = PATH_HOTKEY[channel];
            const isActive =
              activeTool?.kind === 'path' && activeTool.channel === channel;
            return (
              <Tooltip key={channel}>
                <TooltipTrigger asChild>
                  <button
                    type="button"
                    aria-label={`${label} (${hotkey})`}
                    aria-pressed={isActive}
                    onClick={() => togglePathTool(channel)}
                    className={cn(
                      'relative inline-flex h-7 shrink-0 cursor-pointer items-center gap-1 border px-2 text-xs font-medium transition-colors',
                      isActive
                        ? ACTIVE_ITEM_CLASS
                        : 'border-border bg-card text-foreground hover:bg-accent',
                    )}
                  >
                    <BuildingIcon
                      buildingId={channel}
                      alt=""
                      className="h-4 w-4 shrink-0"
                      fallbackIconClassName="h-3.5 w-3.5"
                    />
                    <span className="font-mono text-3xs leading-none text-muted-foreground">
                      {hotkey}
                    </span>
                  </button>
                </TooltipTrigger>
                <TooltipContent>
                  {isActive
                    ? `取消铺设${label} (${hotkey})`
                    : `铺设${label} (${hotkey})`}
                </TooltipContent>
              </Tooltip>
            );
          })}

          {activeBuildingDef ? (
            <>
              <Tooltip>
                <TooltipTrigger asChild>
                  <button
                    type="button"
                    aria-pressed
                    onClick={() => onSelectTool(null)}
                    className={cn(
                      'relative inline-flex h-7 shrink-0 cursor-pointer items-center gap-1.5 border px-2.5 text-xs font-medium whitespace-nowrap transition-colors',
                      ACTIVE_ITEM_CLASS,
                    )}
                  >
                    <BuildingIcon
                      buildingId={activeBuildingDef.id}
                      alt=""
                      className="h-4 w-4 shrink-0"
                      fallbackIconClassName="h-3.5 w-3.5"
                    />
                    <span>{activeBuildingDef.name}</span>
                  </button>
                </TooltipTrigger>
                <TooltipContent>
                  再次点击取消选中「{activeBuildingDef.name}」(Esc)
                </TooltipContent>
              </Tooltip>

              <Tooltip>
                <TooltipTrigger asChild>
                  <button
                    type="button"
                    aria-label={expanded ? '收起设备栏' : '展开设备栏'}
                    aria-expanded={expanded}
                    onClick={() => setExpanded((open) => !open)}
                    className={cn(
                      'inline-flex h-7 w-7 shrink-0 cursor-pointer items-center justify-center border border-border text-muted-foreground transition-colors hover:bg-accent hover:text-foreground',
                      expanded ? 'bg-accent text-foreground' : 'bg-card',
                    )}
                  >
                    {expanded ? (
                      <ChevronDown className="h-3.5 w-3.5" />
                    ) : (
                      <ChevronUp className="h-3.5 w-3.5" />
                    )}
                  </button>
                </TooltipTrigger>
                <TooltipContent>
                  {expanded ? '收起设备栏' : '展开设备栏'}
                </TooltipContent>
              </Tooltip>
            </>
          ) : (
            <button
              type="button"
              aria-expanded={expanded}
              title={expanded ? '收起设备栏' : '展开设备栏'}
              onClick={() => setExpanded((open) => !open)}
              className={cn(
                'relative inline-flex h-7 shrink-0 cursor-pointer items-center gap-1.5 border border-border px-2.5 text-xs font-medium whitespace-nowrap transition-colors',
                expanded
                  ? 'bg-accent text-foreground'
                  : 'bg-card text-foreground hover:bg-accent',
              )}
            >
              <Boxes className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              <span>设备栏</span>
              {expanded ? (
                <ChevronDown className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              ) : (
                <ChevronUp className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              )}
            </button>
          )}
        </ControlGroup>
      </div>
    </div>
  );
}
