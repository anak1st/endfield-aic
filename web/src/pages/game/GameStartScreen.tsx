/**
 * 游戏开始界面（未加载活跃存档时于 `/` 全屏呈现）：
 *
 * 工业机能主标题画面：提供继续游戏、开始新游戏、存档管理与四项工具快捷入口；
 * 右侧展示最近一条存档与工业地区概览，辅以克制的大写英文点缀。
 */

import {
  Archive,
  ArrowUpRight,
  BookOpen,
  Clock,
  Compass,
  FolderPlus,
  Layers,
  Play,
  Settings,
} from 'lucide-react';
import { type CSSProperties, useState } from 'react';
import { useNavigate } from 'react-router';
import { buildingIconUrl, itemIconUrl } from '@/domain/catalog';
import { BUILDING_MAP, ITEM_MAP, REGIONS } from '@/domain/catalogData';
import type { SaveSeedMode } from '@/domain/gameTypes';
import { ASSET_STAGE_STYLE } from '@/pages/gallery/AssetImage';
import {
  BLUEPRINTS_PATH,
  GALLERY_PATH,
  PLAN_PATH,
  SAVES_PATH,
  SETTINGS_PATH,
} from '@/shell/routes';
import { formatWorldClock, useGameStore } from '@/store/gameStore';
import { useOverlayStore } from '@/store/overlayStore';
import { Button } from '@/ui/Button';
import { Select, type SelectOption } from '@/ui/Select';
import { cn } from '@/ui/cn';

/** 开始界面极简工程网格底纹。 */
const START_GRID_STYLE: CSSProperties = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.045) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.045) 1px, transparent 1px)',
  backgroundSize: '32px 32px',
};

/** 展柜代表性设备与物品图标。 */
const SHOWCASE_ITEMS = [
  { kind: 'building' as const, id: 'forge_of_the_sky' },
  { kind: 'building' as const, id: 'reactor_crucible' },
  { kind: 'item' as const, id: 'xiranite' },
  { kind: 'item' as const, id: 'battery_wuling_hc' },
];

const SEED_OPTIONS: SelectOption[] = [
  { value: 'blueprint', label: '内置蓝图开局' },
  { value: 'blank', label: '空白基地开局' },
];

/** 开始界面背景装饰性产线图纸线框。 */
function TitleSchematicBackdrop() {
  return (
    <svg
      aria-hidden
      viewBox="0 0 640 360"
      fill="none"
      className="pointer-events-none absolute -right-12 top-10 h-[360px] w-[640px] text-foreground/[0.05]"
    >
      <rect
        x="40"
        y="36"
        width="110"
        height="72"
        stroke="currentColor"
        strokeWidth="1.5"
      />
      <rect
        x="50"
        y="46"
        width="90"
        height="52"
        stroke="currentColor"
        strokeWidth="0.9"
        strokeDasharray="4 3"
      />
      <rect
        x="240"
        y="24"
        width="150"
        height="96"
        stroke="currentColor"
        strokeWidth="1.5"
      />
      <rect
        x="460"
        y="64"
        width="116"
        height="84"
        stroke="currentColor"
        strokeWidth="1.5"
      />
      <rect
        x="130"
        y="190"
        width="128"
        height="88"
        stroke="currentColor"
        strokeWidth="1.5"
      />
      <rect
        x="332"
        y="210"
        width="176"
        height="92"
        stroke="currentColor"
        strokeWidth="1.5"
      />

      <path d="M150 72 H240" stroke="currentColor" strokeWidth="1.5" />
      <path d="M390 72 H430 V106 H460" stroke="currentColor" strokeWidth="1.5" />
      <path d="M315 120 V168 H194 V190" stroke="currentColor" strokeWidth="1.5" />
      <path d="M258 234 H332" stroke="currentColor" strokeWidth="1.5" />
      <path d="M518 148 V256 H508" stroke="currentColor" strokeWidth="1.5" />

      <circle cx="150" cy="72" r="3.5" fill="currentColor" />
      <circle cx="240" cy="72" r="3.5" fill="currentColor" />
      <circle cx="460" cy="106" r="3.5" fill="currentColor" />
      <circle cx="258" cy="234" r="3.5" fill="currentColor" />
      <circle cx="332" cy="234" r="3.5" fill="currentColor" />
      <rect x="382" y="18" width="10" height="10" className="fill-signal/40" />
    </svg>
  );
}

function formatSavedTime(ms: number): string {
  if (!ms) return '';
  return new Date(ms).toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  });
}

export function GameStartScreen() {
  const navigate = useNavigate();
  const enterFromGame = useOverlayStore((s) => s.enterFromGame);

  const saves = useGameStore((s) => s.saves);
  const savesLoading = useGameStore((s) => s.savesLoading);
  const actionBusy = useGameStore((s) => s.actionBusy);
  const wsStatus = useGameStore((s) => s.wsStatus);

  const openSave = useGameStore((s) => s.openSave);
  const createAndOpenSave = useGameStore((s) => s.createAndOpenSave);

  const [newGameOpen, setNewGameOpen] = useState(false);
  const [newName, setNewName] = useState('');
  const [valleySeed, setValleySeed] = useState<SaveSeedMode>('blueprint');
  const [wulingSeed, setWulingSeed] = useState<SaveSeedMode>('blank');

  const healthySaves = saves.filter((s) => s.valid);
  const latestSave = healthySaves[0] ?? null;

  const go = (path: string) => {
    enterFromGame();
    navigate(path);
  };

  const handleCreateGame = async () => {
    await createAndOpenSave({
      name:
        newName.trim() ||
        (valleySeed === 'blueprint' ? '四号谷地开局' : '空白开局'),
      active_region: 'valley_iv',
      seed: 'blank',
      region_seeds: {
        valley_iv: valleySeed,
        wuling: wulingSeed,
      },
      load: true,
      paused: false,
    });
  };

  return (
    <div
      style={START_GRID_STYLE}
      className="relative flex h-full w-full flex-col overflow-y-auto bg-background"
    >
      <TitleSchematicBackdrop />

      {/* 顶部极简状态栏 */}
      <header className="relative z-10 flex h-12 shrink-0 items-center justify-between border-b border-border/70 bg-background/80 px-6 backdrop-blur-xs">
        <div className="flex items-center gap-2.5">
          <span className="h-3.5 w-1 bg-signal ring-1 ring-foreground/20" />
          <span className="font-mono text-xs font-semibold tracking-[0.2em] text-foreground">
            ENDFIELD // AIC
          </span>
        </div>

        <span className="inline-flex items-center gap-1.5 font-mono text-3xs tracking-wider text-muted-foreground">
          <span
            className={cn(
              'h-1.5 w-1.5 rounded-full',
              wsStatus === 'connected' ? 'bg-emerald-600' : 'bg-amber-500',
            )}
          />
          {wsStatus === 'connected' ? 'ONLINE' : 'SYNCING'}
        </span>
      </header>

      {/* 中央主内容区 */}
      <div className="relative z-10 mx-auto flex w-full max-w-5xl flex-1 items-center px-6 py-10">
        <div className="grid w-full grid-cols-12 gap-6">
          {/* 左侧主操作区（7 列） */}
          <div className="col-span-12 flex flex-col justify-between gap-6 md:col-span-7">
            <div>
              <div className="inline-flex items-center gap-2 font-mono text-3xs tracking-[0.22em] text-muted-foreground">
                <span className="h-1.5 w-1.5 bg-signal" />
                <span>AIC // AUTOMATED INDUSTRY</span>
              </div>
              <h1 className="mt-2.5 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                终末地集成工业
              </h1>
            </div>

            {/* 核心开局按钮列 */}
            <div className="space-y-2.5">
              {latestSave && (
                <button
                  type="button"
                  disabled={actionBusy}
                  onClick={() => void openSave(latestSave.id)}
                  className="group relative flex w-full items-center justify-between gap-4 border border-foreground bg-foreground px-5 py-4 text-left text-background transition-colors hover:bg-foreground/92 disabled:opacity-55 cursor-pointer"
                >
                  <span className="absolute inset-y-0 left-0 w-1 bg-signal" />
                  <div className="flex min-w-0 items-center gap-3.5">
                    <span className="flex h-10 w-10 shrink-0 items-center justify-center bg-signal text-foreground">
                      <Play className="h-4.5 w-4.5 fill-current" />
                    </span>
                    <div className="min-w-0">
                      <div className="text-sm font-semibold tracking-wide">
                        继续游戏
                      </div>
                      <div className="mt-0.5 flex items-center gap-2 font-mono text-2xs text-background/75">
                        <span className="truncate">{latestSave.name}</span>
                        {latestSave.latest && (
                          <>
                            <span>·</span>
                            <span>
                              {formatWorldClock(latestSave.latest.world_secs)}
                            </span>
                          </>
                        )}
                      </div>
                    </div>
                  </div>
                  <span className="font-mono inline-flex shrink-0 items-center gap-1 text-3xs tracking-[0.16em] text-background/70 transition-colors group-hover:text-signal">
                    <span>CONTINUE</span>
                    <ArrowUpRight className="h-3.5 w-3.5" />
                  </span>
                </button>
              )}

              {/* 开始新游戏 */}
              <div className="border border-border bg-card">
                <button
                  type="button"
                  disabled={actionBusy}
                  onClick={() => setNewGameOpen((v) => !v)}
                  className="group relative flex w-full items-center justify-between gap-4 px-5 py-3.5 text-left transition-colors hover:bg-accent/50 cursor-pointer"
                >
                  <span
                    className={cn(
                      'absolute inset-y-0 left-0 w-[3px] transition-colors',
                      newGameOpen || !latestSave
                        ? 'bg-signal'
                        : 'bg-transparent group-hover:bg-signal',
                    )}
                  />
                  <div className="flex items-center gap-3.5">
                    <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-foreground">
                      <FolderPlus className="h-4 w-4" />
                    </span>
                    <span className="text-sm font-semibold text-foreground">
                      开始新游戏
                    </span>
                  </div>
                  <span className="font-mono text-3xs tracking-[0.16em] text-muted-foreground/75 transition-colors group-hover:text-foreground">
                    {newGameOpen ? 'CLOSE' : 'NEW GAME'}
                  </span>
                </button>

                {(newGameOpen || (!latestSave && !savesLoading)) && (
                  <div className="space-y-3 border-t border-border bg-background/60 p-4">
                    <input
                      type="text"
                      value={newName}
                      onChange={(e) => setNewName(e.target.value)}
                      placeholder="存档名称"
                      className="h-8 w-full rounded-[2px] border border-border bg-card px-2.5 text-xs text-foreground placeholder:text-muted-foreground/70 focus:border-foreground/50 focus:outline-none"
                    />
                    <div className="grid grid-cols-2 gap-3 text-2xs">
                      <div className="space-y-1">
                        <span className="block text-muted-foreground">
                          四号谷地
                        </span>
                        <Select
                          value={valleySeed}
                          options={SEED_OPTIONS}
                          onValueChange={(v) =>
                            setValleySeed(v as SaveSeedMode)
                          }
                          className="h-8 w-full"
                        />
                      </div>
                      <div className="space-y-1">
                        <span className="block text-muted-foreground">武陵</span>
                        <Select
                          value={wulingSeed}
                          options={SEED_OPTIONS}
                          onValueChange={(v) =>
                            setWulingSeed(v as SaveSeedMode)
                          }
                          className="h-8 w-full"
                        />
                      </div>
                    </div>
                    <Button
                      size="default"
                      variant="default"
                      disabled={actionBusy}
                      className="h-8 w-full"
                      onClick={() => void handleCreateGame()}
                    >
                      <Play className="h-3.5 w-3.5" />
                      <span>开始</span>
                    </Button>
                  </div>
                )}
              </div>

              {/* 存档管理 */}
              <button
                type="button"
                onClick={() => go(SAVES_PATH)}
                className="group relative flex w-full items-center justify-between gap-4 border border-border bg-card px-5 py-3.5 text-left transition-colors hover:border-foreground cursor-pointer"
              >
                <span className="absolute inset-y-0 left-0 w-[3px] bg-transparent transition-colors group-hover:bg-signal" />
                <div className="flex items-center gap-3.5">
                  <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-border bg-background text-foreground">
                    <Archive className="h-4 w-4" />
                  </span>
                  <span className="text-sm font-semibold text-foreground">
                    存档管理
                  </span>
                </div>
                <span className="font-mono inline-flex shrink-0 items-center gap-1 text-3xs tracking-[0.16em] text-muted-foreground/75 transition-colors group-hover:text-foreground">
                  <span>ARCHIVE</span>
                  <ArrowUpRight className="h-3.5 w-3.5" />
                </span>
              </button>
            </div>

            {/* 次级工具快捷栏 */}
            <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
              {[
                {
                  path: BLUEPRINTS_PATH,
                  label: '蓝图库',
                  code: 'BLUEPRINT',
                  icon: Layers,
                },
                {
                  path: GALLERY_PATH,
                  label: '图鉴',
                  code: 'DATA',
                  icon: BookOpen,
                },
                {
                  path: PLAN_PATH,
                  label: '配方分析',
                  code: 'PLANNER',
                  icon: Compass,
                },
                {
                  path: SETTINGS_PATH,
                  label: '设置',
                  code: 'SYSTEM',
                  icon: Settings,
                },
              ].map((item) => {
                const Icon = item.icon;
                return (
                  <button
                    key={item.path}
                    type="button"
                    onClick={() => go(item.path)}
                    className="group relative flex flex-col justify-between gap-2.5 border border-border bg-card px-3.5 py-3 text-left transition-colors hover:border-foreground cursor-pointer"
                  >
                    <span className="absolute inset-x-0 top-0 h-[2px] bg-transparent transition-colors group-hover:bg-signal" />
                    <div className="flex items-center justify-between">
                      <Icon className="h-4 w-4 text-muted-foreground transition-colors group-hover:text-foreground" />
                      <ArrowUpRight className="h-3.5 w-3.5 text-muted-foreground/60 transition-colors group-hover:text-foreground" />
                    </div>
                    <div>
                      <div className="text-xs font-semibold text-foreground">
                        {item.label}
                      </div>
                      <div className="mt-0.5 font-mono text-3xs tracking-[0.12em] text-muted-foreground/65">
                        {item.code}
                      </div>
                    </div>
                  </button>
                );
              })}
            </div>
          </div>

          {/* 右侧展板（5 列）：最近存档（仅 1 个）+ 工业地区 */}
          <div className="col-span-12 flex flex-col gap-4 md:col-span-5">
            <section className="border border-border bg-card/95 p-5">
              <div className="flex items-center justify-between border-b border-border pb-2.5">
                <span className="text-xs font-semibold text-foreground">
                  最近存档
                </span>
                <span className="font-mono text-3xs tracking-[0.14em] text-muted-foreground/65">
                  RECENT
                </span>
              </div>

              {savesLoading && !latestSave ? (
                <div className="py-6 text-center text-xs text-muted-foreground">
                  读取中…
                </div>
              ) : latestSave ? (
                <button
                  type="button"
                  disabled={actionBusy}
                  onClick={() => void openSave(latestSave.id)}
                  className="group mt-3 flex w-full items-center justify-between gap-3 border border-border bg-background/70 px-3.5 py-3 text-left transition-colors hover:border-foreground cursor-pointer disabled:opacity-55"
                >
                  <div className="min-w-0">
                    <div className="truncate text-sm font-semibold text-foreground">
                      {latestSave.name}
                    </div>
                    <div className="mt-1 flex items-center gap-2.5 font-mono text-2xs text-muted-foreground">
                      {latestSave.latest && (
                        <span className="inline-flex items-center gap-1 text-foreground">
                          <Clock className="h-3 w-3 text-muted-foreground" />
                          {formatWorldClock(latestSave.latest.world_secs)}
                        </span>
                      )}
                      <span>{formatSavedTime(latestSave.updated_at_ms)}</span>
                    </div>
                  </div>
                  <span className="flex h-7 w-7 shrink-0 items-center justify-center border border-border bg-card text-muted-foreground transition-colors group-hover:border-foreground group-hover:text-foreground">
                    <Play className="h-3.5 w-3.5" />
                  </span>
                </button>
              ) : (
                <div className="py-6 text-center text-xs text-muted-foreground">
                  暂无存档
                </div>
              )}
            </section>

            <section className="flex flex-1 flex-col justify-between border border-border bg-card/95 p-5">
              <div>
                <div className="flex items-center justify-between border-b border-border pb-2.5">
                  <span className="text-xs font-semibold text-foreground">
                    工业地区
                  </span>
                  <span className="font-mono text-3xs tracking-[0.14em] text-muted-foreground/65">
                    REGIONS
                  </span>
                </div>

                <div className="mt-3 space-y-2">
                  {REGIONS.map((region) => (
                    <div
                      key={region.id}
                      className="flex items-center justify-between border border-border/80 bg-background/70 px-3.5 py-2.5"
                    >
                      <span className="text-xs font-semibold text-foreground">
                        {region.name}
                      </span>
                      <span className="text-2xs text-muted-foreground">
                        {region.bases.length} 处基地
                      </span>
                    </div>
                  ))}
                </div>
              </div>

              <div className="mt-4 grid grid-cols-4 gap-2">
                {SHOWCASE_ITEMS.map((entry) => {
                  const src =
                    entry.kind === 'building'
                      ? buildingIconUrl(entry.id)
                      : itemIconUrl(entry.id);
                  const label =
                    entry.kind === 'building'
                      ? (BUILDING_MAP.get(entry.id)?.name ?? entry.id)
                      : (ITEM_MAP.get(entry.id)?.name ?? entry.id);
                  return (
                    <div
                      key={`${entry.kind}:${entry.id}`}
                      style={ASSET_STAGE_STYLE}
                      title={label}
                      className="flex aspect-square items-center justify-center p-2"
                    >
                      <img
                        src={src}
                        alt={label}
                        draggable={false}
                        className="h-full w-full object-contain"
                      />
                    </div>
                  );
                })}
              </div>
            </section>
          </div>
        </div>
      </div>
    </div>
  );
}
