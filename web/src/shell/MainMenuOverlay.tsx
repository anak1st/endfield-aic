/**
 * ESC 全屏主菜单：基于 Radix Dialog 实现焦点管理，地平线风格磁贴框格布局。
 *
 * 半透明覆盖在游戏主舞台之上；后端仿真持续运行，不因打开菜单暂停。
 */

import { Dialog } from 'radix-ui';
import {
  ArrowUpRight,
  BookOpen,
  Compass,
  Database,
  Layers,
  RefreshCw,
  Settings,
} from 'lucide-react';
import { type CSSProperties, useState } from 'react';
import { useNavigate } from 'react-router';
import { BUILDINGS, ITEMS, RECIPES, REGIONS } from '@/domain/catalogData';
import {
  BLUEPRINTS_PATH,
  GALLERY_PATH,
  PLAN_PATH,
  SETTINGS_PATH,
} from '@/shell/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { useOverlayStore } from '@/store/overlayStore';
import { PageHeader } from '@/ui/PageHeader';
import { Z_LAYER } from '@/ui/layers';

/** 工业细网格底纹：用于主视觉磁贴。 */
const TILE_GRID_STYLE: CSSProperties = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.045) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.045) 1px, transparent 1px)',
  backgroundSize: '20px 20px',
};

function tileDelay(ms: number): CSSProperties {
  return { '--tile-delay': `${ms}ms` } as CSSProperties;
}

export function MainMenuOverlay() {
  const open = useOverlayStore((s) => s.menuOpen);
  const closeMenu = useOverlayStore((s) => s.closeMenu);
  const enterFromMenu = useOverlayStore((s) => s.enterFromMenu);

  const availableRegions = useBlueprintStore((s) => s.availableRegions);
  const loading = useBlueprintStore((s) => s.regionsLoading);
  const regionsError = useBlueprintStore((s) => s.regionsError);
  const loadRegions = useBlueprintStore((s) => s.loadRegions);
  const [reloadStatus, setReloadStatus] = useState<'idle' | 'ok' | 'err'>(
    'idle',
  );
  const navigate = useNavigate();

  const go = (path: string) => {
    enterFromMenu();
    navigate(path);
  };

  const handleReload = async () => {
    const ok = await loadRegions(true);
    setReloadStatus(ok ? 'ok' : 'err');
  };

  const baseCount = availableRegions.reduce(
    (sum, region) => sum + region.bases.length,
    0,
  );

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) closeMenu();
      }}
    >
      <Dialog.Portal>
        <Dialog.Content
          aria-describedby={undefined}
          className={`fixed inset-0 ${Z_LAYER.MAIN_MENU} aic-menu-in flex flex-col bg-background/94 backdrop-blur-sm focus-visible:outline-none`}
        >
          <Dialog.Title className="sr-only">主菜单</Dialog.Title>

          {/* 与所有全屏页共用 PageHeader：返回游戏按钮固定在左上角同一位置 */}
          <PageHeader
            backLabel="返回游戏"
            backTitle="返回游戏 (ESC)"
            onBack={closeMenu}
            title="主菜单"
            subtitle="ENDFIELD // AIC"
            actions={
              <span className="font-mono inline-flex h-7 items-center border border-border bg-background px-2 text-3xs text-muted-foreground">
                ESC
              </span>
            }
          />

          {/* 主体：上下分块（主磁贴区 2 行定高 + 底部紧凑工具条），交错轻入场 */}
          <div className="flex min-h-0 flex-1 items-center justify-center overflow-y-auto py-8">
            <nav
              aria-label="主菜单功能磁贴"
              className="mx-auto w-full max-w-5xl px-6"
            >
              <div className="grid grid-cols-12 gap-3 md:grid-rows-[168px_168px]">
                {/* 1. 左侧跨两行大框：图鉴 */}
                <button
                  type="button"
                  onClick={() => go(GALLERY_PATH)}
                  style={{ ...TILE_GRID_STYLE, ...tileDelay(20) }}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-5 md:row-span-2 cursor-pointer"
                >
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="flex items-center justify-between">
                    <span className="flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/50">
                      <BookOpen className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-wider text-muted-foreground group-hover:text-foreground">
                      ENCYCLOPEDIA
                      <ArrowUpRight className="h-3.5 w-3.5" />
                    </span>
                  </div>

                  <div className="mt-6">
                    <div className="text-base font-semibold tracking-tight text-foreground">
                      图鉴
                    </div>
                    <p className="mt-1 text-xs text-muted-foreground">
                      浏览全量设备、物品与配方，支持跨实体连续跳转。
                    </p>

                    <div className="mt-5 grid grid-cols-3 gap-2 border-t border-border pt-4 font-mono">
                      <div>
                        <div className="text-sm font-semibold text-foreground">
                          {BUILDINGS.length}
                        </div>
                        <div className="mt-0.5 text-3xs text-muted-foreground">
                          设备
                        </div>
                      </div>
                      <div>
                        <div className="text-sm font-semibold text-foreground">
                          {ITEMS.length}
                        </div>
                        <div className="mt-0.5 text-3xs text-muted-foreground">
                          物品
                        </div>
                      </div>
                      <div>
                        <div className="text-sm font-semibold text-foreground">
                          {RECIPES.length}
                        </div>
                        <div className="mt-0.5 text-3xs text-muted-foreground">
                          配方
                        </div>
                      </div>
                    </div>
                  </div>
                </button>

                {/* 2. 右上宽框：蓝图库 */}
                <button
                  type="button"
                  onClick={() => go(BLUEPRINTS_PATH)}
                  style={tileDelay(50)}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-7 cursor-pointer"
                >
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="flex items-center justify-between">
                    <span className="flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/50">
                      <Layers className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-wider text-muted-foreground group-hover:text-foreground">
                      BLUEPRINTS
                      <ArrowUpRight className="h-3.5 w-3.5" />
                    </span>
                  </div>

                  <div className="mt-4 flex items-end justify-between gap-4">
                    <div>
                      <div className="text-base font-semibold text-foreground">
                        蓝图库
                      </div>
                      <p className="mt-1 text-xs text-muted-foreground">
                        按地区查看现有蓝图，进入全屏预览与编辑工作区。
                      </p>
                    </div>
                    <span className="font-mono shrink-0 text-2xs text-muted-foreground">
                      {baseCount > 0
                        ? `${availableRegions.length} 地区 · ${baseCount} 蓝图`
                        : `${REGIONS.length} 个地区预设`}
                    </span>
                  </div>
                </button>

                {/* 3. 右下中框：配方分析 */}
                <button
                  type="button"
                  onClick={() => go(PLAN_PATH)}
                  style={tileDelay(80)}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-4 cursor-pointer"
                >
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="flex items-center justify-between">
                    <span className="flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/50">
                      <Compass className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-wider text-muted-foreground group-hover:text-foreground">
                      ANALYSIS
                      <ArrowUpRight className="h-3.5 w-3.5" />
                    </span>
                  </div>

                  <div className="mt-4">
                    <div className="text-base font-semibold text-foreground">
                      配方分析
                    </div>
                    <p className="mt-1 text-xs text-muted-foreground">
                      目标产速求解、配平树、设备 BOM 与资源配额分析。
                    </p>
                  </div>
                </button>

                {/* 4. 右下角框：设置 */}
                <button
                  type="button"
                  onClick={() => go(SETTINGS_PATH)}
                  style={tileDelay(105)}
                  className="aic-tile-in group relative col-span-12 flex flex-col justify-between border border-border bg-card p-5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground md:col-span-3 cursor-pointer"
                >
                  <span className="absolute inset-x-0 top-0 h-[3px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="flex items-center justify-between">
                    <span className="flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground transition-colors group-hover:border-foreground/50">
                      <Settings className="h-4.5 w-4.5" />
                    </span>
                    <span className="font-mono inline-flex items-center gap-1 text-3xs tracking-wider text-muted-foreground group-hover:text-foreground">
                      SETTINGS
                      <ArrowUpRight className="h-3.5 w-3.5" />
                    </span>
                  </div>

                  <div className="mt-4">
                    <div className="text-base font-semibold text-foreground">
                      设置
                    </div>
                    <p className="mt-1 text-xs text-muted-foreground">
                      数据刷新与系统选项。
                    </p>
                  </div>
                </button>
              </div>

              {/* 底部紧凑工具行：自然单行高度，与上方 12 列网格精确对齐 */}
              <div className="mt-3 grid grid-cols-12 gap-3">
                <button
                  type="button"
                  disabled={loading}
                  onClick={() => void handleReload()}
                  style={tileDelay(130)}
                  className="aic-tile-in group relative col-span-12 flex items-center justify-between gap-4 border border-border bg-card px-5 py-3.5 text-left transition-colors hover:border-foreground focus-visible:outline-none focus-visible:border-foreground disabled:opacity-55 md:col-span-5 cursor-pointer"
                >
                  <span className="absolute inset-x-0 top-0 h-[2px] bg-transparent transition-colors group-hover:bg-signal group-focus-visible:bg-signal" />
                  <div className="flex min-w-0 items-center gap-3">
                    <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-foreground">
                      <RefreshCw
                        className={`h-4 w-4 ${loading ? 'animate-spin' : ''}`}
                      />
                    </span>
                    <div className="min-w-0">
                      <div className="truncate text-xs font-semibold text-foreground">
                        {loading ? '正在刷新本地蓝图...' : '刷新本地蓝图'}
                      </div>
                      <div
                        className={`mt-0.5 truncate text-3xs ${
                          reloadStatus === 'err'
                            ? 'text-destructive'
                            : 'text-muted-foreground'
                        }`}
                      >
                        {reloadStatus === 'err'
                          ? (regionsError ?? '刷新失败，请检查本地服务')
                          : reloadStatus === 'ok'
                            ? '已更新本地蓝图缓存'
                            : '重新扫描数据目录并更新缓存'}
                      </div>
                    </div>
                  </div>
                  <span className="font-mono shrink-0 text-3xs text-muted-foreground group-hover:text-foreground">
                    RELOAD
                  </span>
                </button>

                <div
                  style={tileDelay(155)}
                  className="aic-tile-in col-span-12 flex items-center justify-between gap-4 border border-border bg-card/75 px-5 py-3.5 md:col-span-7"
                >
                  <div className="flex min-w-0 items-center gap-3">
                    <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-muted-foreground">
                      <Database className="h-4 w-4" />
                    </span>
                    <div className="min-w-0">
                      <div className="truncate text-xs font-semibold text-foreground">
                        后端服务持续运行
                      </div>
                      <div className="mt-0.5 truncate text-3xs text-muted-foreground">
                        切换任意界面不暂停仿真 · 内置 {REGIONS.length} 个地区预设
                      </div>
                    </div>
                  </div>
                  <span className="font-mono inline-flex shrink-0 items-center gap-1.5 text-3xs text-muted-foreground">
                    <span className="h-1.5 w-1.5 rounded-full bg-emerald-600" />
                    LIVE
                  </span>
                </div>
              </div>
            </nav>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
