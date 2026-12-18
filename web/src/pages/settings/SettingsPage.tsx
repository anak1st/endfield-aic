/**
 * 设置全屏页（`/settings`）：管理本地数据刷新、随包默认数据恢复与运行概况。
 */

import { AlertTriangle, RefreshCw, RotateCcw } from 'lucide-react';
import { Dialog } from 'radix-ui';
import { useEffect, useState } from 'react';
import { fetchDataStatus, restoreBundledData } from '@/domain/api';
import { BUILDINGS, ITEMS, RECIPES, REGIONS } from '@/domain/catalogData';
import type { BundledDataStatus } from '@/domain/types';
import { usePageBack } from '@/shell/usePageBack';
import { useBlueprintStore } from '@/store/blueprintStore';
import {
  RENDER_FPS_OPTIONS,
  useDisplayPrefs,
} from '@/store/displayPrefs';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { ControlGroup } from '@/ui/ControlGroup';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { PageHeader } from '@/ui/PageHeader';
import { ScrollArea } from '@/ui/ScrollArea';
import { Z_LAYER } from '@/ui/layers';

const RUNTIME_SPECS: KVEntry[] = [
  { label: '运行模式', value: '后端常驻 · 切页不暂停' },
  { label: '地区预设', value: `${REGIONS.length} 个`, mono: true },
  { label: '静态设备', value: `${BUILDINGS.length} 项`, mono: true },
  { label: '静态物品', value: `${ITEMS.length} 项`, mono: true },
  { label: '静态配方', value: `${RECIPES.length} 条`, mono: true },
  { label: '目录交付', value: '构建期导入' },
];

export function SettingsPage() {
  const { backLabel, onBack } = usePageBack();
  const loadBlueprints = useBlueprintStore((s) => s.loadBlueprints);
  const loading = useBlueprintStore((s) => s.listLoading);
  const listError = useBlueprintStore((s) => s.listError);
  const renderFps = useDisplayPrefs((s) => s.renderFps);
  const setRenderFps = useDisplayPrefs((s) => s.setRenderFps);

  const [reloadState, setReloadState] = useState<
    { status: 'idle' } | { status: 'ok'; at: string } | { status: 'err' }
  >({ status: 'idle' });
  const [dataStatus, setDataStatus] = useState<BundledDataStatus | null>(null);
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const [restoreState, setRestoreState] = useState<
    | { status: 'idle' }
    | { status: 'ok'; files: number; directSource: boolean; at: string }
    | { status: 'err'; message: string }
  >({ status: 'idle' });

  useEffect(() => {
    let cancelled = false;
    void fetchDataStatus()
      .then((res) => {
        if (!cancelled) setDataStatus(res);
      })
      .catch(() => {
        if (!cancelled) setDataStatus(null);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const handleReload = async () => {
    const ok = await loadBlueprints(true);
    if (ok) {
      setReloadState({
        status: 'ok',
        at: new Date().toLocaleTimeString('zh-CN', { hour12: false }),
      });
    } else {
      setReloadState({ status: 'err' });
    }
  };

  const handleRestore = async () => {
    setRestoring(true);
    setRestoreState({ status: 'idle' });
    try {
      const res = await restoreBundledData();
      await loadBlueprints(true);
      setRestoreState({
        status: 'ok',
        files: res.files_written,
        directSource: Boolean(res.direct_source),
        at: new Date().toLocaleTimeString('zh-CN', { hour12: false }),
      });
      setConfirmOpen(false);
    } catch (err) {
      setRestoreState({
        status: 'err',
        message: err instanceof Error ? err.message : '覆盖恢复失败',
      });
      setConfirmOpen(false);
    } finally {
      setRestoring(false);
    }
  };

  const availableScopes =
    dataStatus?.scopes.filter((scope) => scope.available) ?? [];

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background">
      <PageHeader backLabel={backLabel} onBack={onBack} title="设置" />

      <ScrollArea className="flex-1">
        <div className="mx-auto max-w-2xl space-y-4 p-6">
          <section className="border border-border bg-card p-5">
            <h2 className="text-sm font-semibold text-foreground">
              画布渲染
            </h2>
            <p className="mt-1 text-xs text-muted-foreground">
              限制实时画布的重绘帧率，仅影响画面动画，不改变 2Hz
              仿真节奏；实际帧率还受显示器刷新率限制。偏好保存在本机，不进入存档。
            </p>
            <div className="mt-4 flex flex-wrap items-center gap-3">
              <span className="text-xs text-foreground">渲染帧率</span>
              <ControlGroup aria-label="渲染帧率" role="group">
                {RENDER_FPS_OPTIONS.map((option) => (
                  <Button
                    key={option}
                    size="sm"
                    variant={renderFps === option ? 'signal' : 'outline'}
                    aria-pressed={renderFps === option}
                    className="font-mono"
                    onClick={() => setRenderFps(option)}
                  >
                    {option} FPS
                  </Button>
                ))}
              </ControlGroup>
            </div>
          </section>

          <section className="border border-border bg-card p-5">
            <h2 className="text-sm font-semibold text-foreground">
              本地数据与内置资源
            </h2>
            <p className="mt-1 text-xs text-muted-foreground">
              桌面端每次启动会自动将随包内置蓝图覆盖写入本地；运行期间可手动重扫蓝图目录缓存或覆盖恢复内置蓝图（静态物品/建筑/配方目录随安装包内置）。
            </p>

            <div className="mt-4 flex flex-wrap items-center gap-3">
              <Button
                size="default"
                variant="outline"
                disabled={loading || restoring}
                onClick={() => void handleReload()}
              >
                <RefreshCw
                  className={`h-3.5 w-3.5 ${loading ? 'animate-spin' : ''}`}
                />
                <span>{loading ? '正在刷新...' : '刷新蓝图缓存'}</span>
              </Button>

              <Button
                size="default"
                variant="outline"
                disabled={restoring}
                onClick={() => setConfirmOpen(true)}
                title="用随包内置资源直接覆盖本地对应目录"
              >
                <RotateCcw
                  className={`h-3.5 w-3.5 ${restoring ? 'animate-spin' : ''}`}
                />
                <span>{restoring ? '正在恢复...' : '恢复随包默认数据'}</span>
              </Button>

              {reloadState.status === 'ok' && (
                <span className="font-mono text-2xs text-emerald-700">
                  已刷新 ({reloadState.at})
                </span>
              )}
              {reloadState.status === 'err' && (
                <span className="text-2xs text-destructive select-text">
                  刷新失败：{listError ?? '无法连接本地服务'}
                </span>
              )}
              {restoreState.status === 'ok' && (
                <span className="font-mono text-2xs text-emerald-700">
                  {restoreState.directSource
                    ? `当前直读源目录，已清空并重载缓存 (${restoreState.at})`
                    : `已覆盖 ${restoreState.files} 份随包文件 (${restoreState.at})`}
                </span>
              )}
              {restoreState.status === 'err' && (
                <span className="text-2xs text-destructive select-text">
                  恢复失败：{restoreState.message}
                </span>
              )}
            </div>

            {dataStatus && (
              <div className="mt-4 border-t border-border pt-3">
                {dataStatus.has_bundled_source ? (
                  <div className="space-y-1.5">
                    <div className="text-3xs font-medium text-muted-foreground">
                      随包内置作用域（覆盖写入本地内置目录，保留用户自建文件）
                    </div>
                    <div className="flex flex-wrap gap-2">
                      {dataStatus.scopes.map((scope) => (
                        <div
                          key={scope.id}
                          className="flex items-center gap-1.5 rounded-[2px] border border-border bg-background px-2.5 py-1 text-2xs"
                        >
                          <span className="font-medium text-foreground">
                            {scope.name}
                          </span>
                          <Badge
                            variant={scope.available ? 'secondary' : 'outline'}
                          >
                            {scope.available
                              ? `${scope.file_count} 份`
                              : '无资源'}
                          </Badge>
                        </div>
                      ))}
                    </div>
                  </div>
                ) : (
                  <p className="text-2xs text-muted-foreground">
                    当前服务直接读取工作区或未配置独立随包目录；点击「恢复随包默认数据」将清空服务端缓存并重新扫描。
                  </p>
                )}
              </div>
            )}
          </section>

          <section className="border border-border bg-card p-5">
            <h2 className="text-sm font-semibold text-foreground">运行概况</h2>
            <div className="mt-3">
              <KVGrid entries={RUNTIME_SPECS} />
            </div>
          </section>
        </div>
      </ScrollArea>

      <Dialog.Root open={confirmOpen} onOpenChange={setConfirmOpen}>
        <Dialog.Portal>
          <Dialog.Overlay
            className={`fixed inset-0 ${Z_LAYER.ENTITY_DIALOG} aic-backdrop-in bg-foreground/50 backdrop-blur-[1px]`}
          />
          <Dialog.Content
            className={`fixed left-1/2 top-1/2 ${Z_LAYER.DIALOG_POPOVER} w-[420px] max-w-[calc(100vw-2rem)] -translate-x-1/2 -translate-y-1/2 rounded-[2px] border border-foreground/25 bg-card p-5 shadow-xl outline-none`}
          >
            <div className="flex items-start gap-3">
              <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-amber-700" />
              <div className="min-w-0 flex-1">
                <Dialog.Title className="text-sm font-semibold text-foreground">
                  覆盖恢复随包默认数据
                </Dialog.Title>
                <Dialog.Description className="mt-1.5 text-xs leading-relaxed text-muted-foreground">
                  {dataStatus?.has_bundled_source
                    ? '将直接把随包携带的最新内置数据覆盖写入本地对应目录并清空缓存；用户自建数据不会被删除。'
                    : '当前服务未配置独立随包目录（或直读工作区目录），点击确认将清空服务端缓存并重新加载本地数据。'}
                </Dialog.Description>
                {availableScopes.length > 0 && (
                  <ul className="mt-3 space-y-1 border-t border-border pt-2.5 text-2xs text-foreground">
                    {availableScopes.map((scope) => (
                      <li
                        key={scope.id}
                        className="flex items-center justify-between"
                      >
                        <span>{scope.name}</span>
                        <span className="font-mono text-muted-foreground">
                          {scope.file_count} 份文件
                        </span>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            </div>

            <div className="mt-5 flex items-center justify-end gap-2">
              <Button
                size="default"
                variant="outline"
                disabled={restoring}
                onClick={() => setConfirmOpen(false)}
              >
                取消
              </Button>
              <Button
                size="default"
                variant="default"
                disabled={restoring}
                onClick={() => void handleRestore()}
              >
                {restoring ? '正在恢复...' : '确认恢复'}
              </Button>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>
    </div>
  );
}
