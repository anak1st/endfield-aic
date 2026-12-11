/**
 * 顶部极简全局导航栏：品牌标识、一级视图切换、地区与基地定位，以及右侧检视面板开关。
 *
 * 画布内的图层显隐、管道专注与视角归位已下沉至画布悬浮 HUD（`ViewportHud`），
 * 保持顶栏克制清爽，且全部交互控件严格统一为 `h-7`（28px）与 `text-xs`。
 */

import {
  Images,
  Map as MapIcon,
  PanelRightClose,
  PanelRightOpen,
} from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import {
  type WorkspaceView,
  useWorkspaceStore,
} from '@/store/workspaceStore';

function ToolbarDivider() {
  return <span aria-hidden className="h-4 w-px shrink-0 bg-border" />;
}

export function TopBar() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const setActiveView = useWorkspaceStore((s) => s.setActiveView);
  const availableRegions = useWorkspaceStore((s) => s.availableRegions);
  const regionCache = useWorkspaceStore((s) => s.regionCache);
  const activeRegionId = useWorkspaceStore((s) => s.activeRegionId);
  const activeZone = useWorkspaceStore((s) => s.activeZone);
  const inspectorOpen = useWorkspaceStore((s) => s.inspectorOpen);
  const selectRegion = useWorkspaceStore((s) => s.selectRegion);
  const selectZone = useWorkspaceStore((s) => s.selectZone);
  const setInspectorOpen = useWorkspaceStore((s) => s.setInspectorOpen);

  const activeRegionData = activeRegionId
    ? regionCache[activeRegionId]
    : undefined;

  return (
    <header className="flex h-11 shrink-0 items-center justify-between gap-3 overflow-hidden border-b border-border bg-card px-3">
      {/* 左侧：品牌 + 一级视图 + 地区/基地定位 */}
      <div className="flex min-w-0 flex-1 items-center gap-2.5 overflow-hidden">
        <div className="flex shrink-0 items-center gap-2">
          <span className="h-3.5 w-1.5 bg-signal ring-1 ring-foreground/25" />
          <span className="font-mono-tech text-xs font-semibold tracking-wider text-foreground">
            ENDFIELD // AIC
          </span>
        </div>

        <ToolbarDivider />

        {/* 一级模块导航（与其他导航栏共用同一套 h-7 Tabs 视觉语言） */}
        <Tabs
          className="shrink-0"
          value={activeView}
          onValueChange={(val) => setActiveView(val as WorkspaceView)}
        >
          <TabsList>
            <TabsTrigger value="blueprint" className="gap-1.5">
              <MapIcon className="h-3.5 w-3.5" />
              <span>蓝图</span>
            </TabsTrigger>
            <TabsTrigger value="assets" className="gap-1.5">
              <Images className="h-3.5 w-3.5" />
              <span>素材图鉴</span>
            </TabsTrigger>
          </TabsList>
        </Tabs>

        {activeView === 'blueprint' &&
          availableRegions.length > 0 &&
          activeRegionId && (
            <>
              <ToolbarDivider />
              <Tabs
                className="shrink-0"
                value={activeRegionId}
                onValueChange={(val) => void selectRegion(val)}
              >
                <TabsList>
                  {availableRegions.map((r) => (
                    <TabsTrigger key={r.region} value={r.region}>
                      {r.name}
                    </TabsTrigger>
                  ))}
                </TabsList>
              </Tabs>
            </>
          )}

        {activeView === 'blueprint' && activeRegionData && activeZone && (
          <>
            <ToolbarDivider />
            <div className="flex min-w-0 flex-1 items-center overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
              <Tabs value={activeZone} onValueChange={selectZone}>
                <TabsList className="w-max">
                  {activeRegionData.validations.map((v) => (
                    <TabsTrigger
                      key={v.zone}
                      value={v.zone}
                      className="gap-1.5"
                    >
                      <span>{v.zone_name}</span>
                      <span className="hidden font-mono-tech text-[10px] text-muted-foreground lg:inline">
                        {v.width}×{v.height}
                      </span>
                      {v.errors.length > 0 && (
                        <span className="h-1.5 w-1.5 rounded-full bg-destructive" />
                      )}
                    </TabsTrigger>
                  ))}
                </TabsList>
              </Tabs>
            </div>
          </>
        )}
      </div>

      {/* 右侧：仅保留右侧检视面板展开/收起按钮 */}
      {activeView === 'blueprint' && (
        <div className="flex shrink-0 items-center">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                size="icon"
                variant="outline"
                onClick={() => setInspectorOpen(!inspectorOpen)}
              >
                {inspectorOpen ? (
                  <PanelRightClose className="h-3.5 w-3.5" />
                ) : (
                  <PanelRightOpen className="h-3.5 w-3.5" />
                )}
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {inspectorOpen ? '收起右侧检视面板' : '展开右侧检视面板'}
            </TooltipContent>
          </Tooltip>
        </div>
      )}
    </header>
  );
}
