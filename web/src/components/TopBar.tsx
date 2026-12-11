/**
 * 顶部极窄工程工具栏（地区切换、基地切换、图层开关与视角归位）。
 */

import {
  Crosshair,
  Eye,
  Focus,
  Images,
  Layers,
  Map as MapIcon,
  PanelRightClose,
  PanelRightOpen,
  Plug,
  Sparkles,
  Zap,
} from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { cn } from '@/lib/utils';
import {
  type LayerVisibility,
  useWorkspaceStore,
} from '@/store/workspaceStore';

interface LayerToggleItem {
  key: keyof LayerVisibility;
  label: string;
  tip: string;
  icon: typeof Layers;
}

const LAYER_TOGGLES: LayerToggleItem[] = [
  { key: 'ground', label: '地面', tip: '地面建筑与传送带', icon: Layers },
  { key: 'pipe', label: '管道', tip: '高架管道、管道物流件与暗管配对', icon: Eye },
  { key: 'ports', label: '端口', tip: '物理端口朝向与接通状态', icon: Plug },
  { key: 'power', label: '供电', tip: '供电桩覆盖范围', icon: Zap },
  { key: 'environment', label: '投影', tip: '气体环境与明/晦投影范围', icon: Sparkles },
  {
    key: 'pipeFocus',
    label: '管道专注',
    tip: '压暗无管道地面建筑，专注检视高架管线 (快捷键 P)',
    icon: Focus,
  },
];

function ToolbarDivider() {
  return <span aria-hidden className="h-5 w-px shrink-0 bg-border" />;
}

export function TopBar() {
  const activeView = useWorkspaceStore((s) => s.activeView);
  const setActiveView = useWorkspaceStore((s) => s.setActiveView);
  const availableRegions = useWorkspaceStore((s) => s.availableRegions);
  const regionCache = useWorkspaceStore((s) => s.regionCache);
  const activeRegionId = useWorkspaceStore((s) => s.activeRegionId);
  const activeZone = useWorkspaceStore((s) => s.activeZone);
  const layers = useWorkspaceStore((s) => s.layers);
  const inspectorOpen = useWorkspaceStore((s) => s.inspectorOpen);
  const selectRegion = useWorkspaceStore((s) => s.selectRegion);
  const selectZone = useWorkspaceStore((s) => s.selectZone);
  const toggleLayer = useWorkspaceStore((s) => s.toggleLayer);
  const requestFit = useWorkspaceStore((s) => s.requestFit);
  const setInspectorOpen = useWorkspaceStore((s) => s.setInspectorOpen);

  const activeRegionData = activeRegionId
    ? regionCache[activeRegionId]
    : undefined;
  const activeRegionSummary = availableRegions.find(
    (r) => r.region === activeRegionId,
  );
  const supportsPipes = activeRegionSummary?.supports_pipes ?? true;

  return (
    <header className="flex h-11 shrink-0 items-center justify-between gap-2 overflow-hidden border-b border-border bg-card px-3">
      {/* 左侧：品牌标识 + 地区切换 + 基地切换（窄屏自动横向滚动，绝不遮挡右侧工具） */}
      <div className="flex min-w-0 flex-1 items-center gap-2 overflow-hidden">
        <div className="flex shrink-0 items-center gap-2">
          <span className="h-3.5 w-1.5 bg-signal ring-1 ring-foreground/25" />
          <span className="font-mono-tech text-xs font-semibold tracking-wider text-foreground">
            ENDFIELD // AIC
          </span>
          <Badge
            variant="secondary"
            className="hidden font-mono-tech text-[10px] xl:inline-flex"
          >
            TOP-DOWN
          </Badge>
        </div>

        <ToolbarDivider />

        <div className="flex shrink-0 items-center gap-1">
          <Button
            size="default"
            variant="outline"
            onClick={() => setActiveView('blueprint')}
            className={cn(
              'h-7 px-2 text-[11px]',
              activeView === 'blueprint'
                ? 'border-foreground/40 bg-primary text-primary-foreground hover:bg-primary/90'
                : 'bg-card text-muted-foreground hover:text-foreground',
            )}
          >
            <MapIcon className="h-3.5 w-3.5" />
            <span>蓝图</span>
          </Button>
          <Button
            size="default"
            variant="outline"
            onClick={() => setActiveView('assets')}
            className={cn(
              'h-7 px-2 text-[11px]',
              activeView === 'assets'
                ? 'border-foreground/40 bg-signal text-signal-foreground font-semibold hover:bg-signal/90'
                : 'bg-card text-muted-foreground hover:text-foreground',
            )}
          >
            <Images className="h-3.5 w-3.5" />
            <span>素材图鉴</span>
          </Button>
        </div>

        {activeView === 'blueprint' && availableRegions.length > 0 && activeRegionId && (
          <>
            <ToolbarDivider />
            <Tabs
              className="shrink-0"
              value={activeRegionId}
              onValueChange={(val) => void selectRegion(val)}
            >
              <TabsList className="h-7">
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
                <TabsList className="h-7 w-max">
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

      {/* 右侧：图层显隐控制与视角操作（全部严格统一 h-7 = 28px，仅蓝图视图显示） */}
      {activeView === 'blueprint' && (
      <div className="flex shrink-0 items-center gap-2">
        <div className="flex items-center gap-1">
          {LAYER_TOGGLES.map((item) => {
            const Icon = item.icon;
            const active = layers[item.key];
            const disabled =
              !supportsPipes &&
              (item.key === 'pipe' || item.key === 'pipeFocus');
            return (
              <Tooltip key={item.key}>
                <TooltipTrigger asChild>
                  <Button
                    size="default"
                    variant="outline"
                    disabled={disabled}
                    onClick={() => toggleLayer(item.key)}
                    className={cn(
                      'h-7 px-2 text-[11px]',
                      active
                        ? item.key === 'pipeFocus'
                          ? 'border-foreground/40 bg-signal text-signal-foreground font-semibold hover:bg-signal/90'
                          : 'border-foreground/40 bg-primary text-primary-foreground hover:bg-primary/90'
                        : 'bg-card text-muted-foreground hover:text-foreground',
                    )}
                  >
                    <Icon className="h-3.5 w-3.5" />
                    <span className="hidden xl:inline">{item.label}</span>
                  </Button>
                </TooltipTrigger>
                <TooltipContent>{item.tip}</TooltipContent>
              </Tooltip>
            );
          })}
        </div>

        <ToolbarDivider />

        <div className="flex items-center gap-1">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                size="default"
                variant="outline"
                className="h-7 px-2 text-[11px]"
                onClick={requestFit}
              >
                <Crosshair className="h-3.5 w-3.5" />
                <span className="hidden xl:inline">归位</span>
              </Button>
            </TooltipTrigger>
            <TooltipContent>居中适配完整基地视图 (快捷键 F)</TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                size="icon"
                variant="outline"
                className="h-7 w-7"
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
      </div>
      )}
    </header>
  );
}
