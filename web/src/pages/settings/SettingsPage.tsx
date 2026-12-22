/**
 * 设置全屏页（`/settings`）：管理本地数据刷新、随包默认数据恢复与运行概况。
 */

import { AlertTriangle, RefreshCw, RotateCcw } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { fetchDataStatus, restoreBundledData } from '@/services/http/system';
import { BUILDINGS, ITEMS, RECIPES, REGIONS } from '@/domain/catalog/data';
import type { BundledDataStatus } from '@/domain/model/system';
import { usePageBack } from '@/app/usePageBack';
import { useBlueprintStore } from '@/store/blueprintStore';
import {
  RENDER_FPS_OPTIONS,
  useDisplayPrefsStore,
} from '@/store/displayPrefsStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { ConfirmDialog } from '@/ui/ConfirmDialog';
import { ControlGroup } from '@/ui/ControlGroup';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { PageHeader } from '@/ui/PageHeader';
import { ScrollArea } from '@/ui/ScrollArea';

const RUNTIME_SPECS: KVEntry[] = [
  { label: '游戏运行', value: '离开游戏页面自动暂停 · 返回后恢复' },
  { label: '已收录地区', value: `${REGIONS.length} 个`, mono: true },
  { label: '设备种类', value: `${BUILDINGS.length} 种`, mono: true },
  { label: '物品种类', value: `${ITEMS.length} 种`, mono: true },
  { label: '配方数量', value: `${RECIPES.length} 条`, mono: true },
  { label: '数据来源', value: '游戏内置' },
];

type DataStatusState =
  | { status: 'loading' }
  | { status: 'error'; message: string }
  | { status: 'ready'; data: BundledDataStatus };

export function SettingsPage() {
  const { backLabel, onBack } = usePageBack();
  const loadBlueprints = useBlueprintStore((s) => s.loadBlueprints);
  const loading = useBlueprintStore((s) => s.listLoading);
  const renderFps = useDisplayPrefsStore((s) => s.renderFps);
  const setRenderFps = useDisplayPrefsStore((s) => s.setRenderFps);
  const renderFpsSaving = useDisplayPrefsStore((s) => s.saving);
  const renderFpsError = useDisplayPrefsStore((s) => s.error);

  const [reloadState, setReloadState] = useState<
    | { status: 'idle' }
    | { status: 'ok'; at: string }
    | { status: 'err'; message: string }
  >({ status: 'idle' });
  const [dataStatusState, setDataStatusState] = useState<DataStatusState>({
    status: 'loading',
  });
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const [restoreState, setRestoreState] = useState<
    | { status: 'idle' }
    | { status: 'ok'; files: number; directSource: boolean; at: string }
    | {
        status: 'partial';
        files: number;
        directSource: boolean;
        message: string;
        at: string;
      }
    | { status: 'err'; message: string }
  >({ status: 'idle' });

  const loadDataStatus = useCallback(async () => {
    setDataStatusState({ status: 'loading' });
    try {
      const res = await fetchDataStatus();
      setDataStatusState({ status: 'ready', data: res });
    } catch (err) {
      setDataStatusState({
        status: 'error',
        message: err instanceof Error ? err.message : '读取内置数据状态失败',
      });
    }
  }, []);

  useEffect(() => {
    let cancelled = false;
    void fetchDataStatus()
      .then((res) => {
        if (!cancelled) setDataStatusState({ status: 'ready', data: res });
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setDataStatusState({
            status: 'error',
            message:
              err instanceof Error ? err.message : '读取内置数据状态失败',
          });
        }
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
      setReloadState({
        status: 'err',
        message:
          useBlueprintStore.getState().listError ?? '刷新失败，请稍后重试',
      });
    }
  };

  const handleRestore = async () => {
    setRestoring(true);
    setRestoreState({ status: 'idle' });
    try {
      const res = await restoreBundledData();
      const reloaded = await loadBlueprints(true);
      const at = new Date().toLocaleTimeString('zh-CN', { hour12: false });
      if (reloaded) {
        setRestoreState({
          status: 'ok',
          files: res.files_written,
          directSource: Boolean(res.direct_source),
          at,
        });
      } else {
        setRestoreState({
          status: 'partial',
          files: res.files_written,
          directSource: Boolean(res.direct_source),
          message: useBlueprintStore.getState().listError ?? '蓝图列表重载失败',
          at,
        });
      }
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

  const dataStatus =
    dataStatusState.status === 'ready' ? dataStatusState.data : null;
  const availableScopes =
    dataStatus?.scopes.filter((scope) => scope.available) ?? [];
  const restoreDisabled = restoring || dataStatusState.status !== 'ready';

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background">
      <PageHeader backLabel={backLabel} onBack={onBack} title="设置" />

      <ScrollArea className="flex-1">
        <div className="mx-auto max-w-2xl space-y-4 p-6">
          <section className="border border-border bg-card p-5">
            <h2 className="text-sm font-semibold text-foreground">
              画面
            </h2>
            <p className="mt-1 text-xs text-muted-foreground">
              调整游戏画面的流畅度。数值越高，传送带上的物品移动越顺滑；实际流畅度还会受到显示器刷新率的限制。只影响画面表现，不会改变工厂的生产速度。设置会自动保存，下次打开游戏时仍然生效。
            </p>
            <div className="mt-4 flex flex-wrap items-center gap-3">
              <span className="text-xs text-foreground">画面帧率</span>
              <ControlGroup aria-label="画面帧率" role="group">
                {RENDER_FPS_OPTIONS.map((option) => (
                  <Button
                    key={option}
                    size="sm"
                    variant={renderFps === option ? 'signal' : 'outline'}
                    aria-pressed={renderFps === option}
                    className="font-mono"
                    disabled={renderFpsSaving}
                    onClick={() => void setRenderFps(option)}
                  >
                    {option} FPS
                  </Button>
                ))}
              </ControlGroup>
              {renderFpsSaving && (
                <span className="text-2xs text-muted-foreground">保存中…</span>
              )}
            </div>
            {renderFpsError && (
              <p className="mt-2 text-2xs text-destructive select-text">
                {renderFpsError}
              </p>
            )}
          </section>

          <section className="border border-border bg-card p-5">
            <h2 className="text-sm font-semibold text-foreground">
              蓝图数据
            </h2>
            <p className="mt-1 text-xs text-muted-foreground">
              游戏自带的蓝图会随版本更新。如果蓝图列表没有及时刷新，可以重新载入蓝图；也可以把内置蓝图恢复为默认版本。你自己创建的蓝图不会被删除。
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
                <span>{loading ? '正在刷新…' : '刷新蓝图列表'}</span>
              </Button>

              <Button
                size="default"
                variant="outline"
                disabled={restoreDisabled}
                onClick={() => setConfirmOpen(true)}
                title="用游戏自带的最新蓝图替换内置蓝图，不影响你自建的蓝图"
              >
                <RotateCcw
                  className={`h-3.5 w-3.5 ${restoring ? 'animate-spin' : ''}`}
                />
                <span>{restoring ? '正在恢复…' : '恢复内置蓝图'}</span>
              </Button>

              {reloadState.status === 'ok' && (
                <span className="font-mono text-2xs text-emerald-700">
                  已刷新 ({reloadState.at})
                </span>
              )}
              {reloadState.status === 'err' && (
                <span role="alert" className="text-2xs text-destructive select-text">
                  刷新失败：{reloadState.message}
                </span>
              )}
              {restoreState.status === 'ok' && (
                <span className="font-mono text-2xs text-emerald-700">
                  {restoreState.directSource
                    ? `已重新载入蓝图 (${restoreState.at})`
                    : `已恢复 ${restoreState.files} 份内置蓝图 (${restoreState.at})`}
                </span>
              )}
              {restoreState.status === 'partial' && (
                <span role="alert" className="text-2xs text-amber-800 select-text">
                  {restoreState.directSource
                    ? `已覆盖完成，但列表刷新失败：${restoreState.message} (${restoreState.at})`
                    : `已覆盖恢复 ${restoreState.files} 份内置蓝图，但列表刷新失败：${restoreState.message} (${restoreState.at})`}
                </span>
              )}
              {restoreState.status === 'err' && (
                <span role="alert" className="text-2xs text-destructive select-text">
                  恢复失败：{restoreState.message}
                </span>
              )}
            </div>

            <div className="mt-4 border-t border-border pt-3">
              {dataStatusState.status === 'loading' ? (
                <p role="status" className="text-2xs text-muted-foreground">
                  正在读取内置蓝图状态…
                </p>
              ) : dataStatusState.status === 'error' ? (
                <div
                  role="alert"
                  className="flex flex-wrap items-center justify-between gap-2 text-2xs text-destructive"
                >
                  <span className="inline-flex min-w-0 items-center gap-1.5 select-text">
                    <AlertTriangle className="h-3.5 w-3.5 shrink-0" />
                    <span className="break-words">
                      读取内置蓝图状态失败：{dataStatusState.message}
                    </span>
                  </span>
                  <Button
                    size="sm"
                    variant="outline"
                    onClick={() => void loadDataStatus()}
                  >
                    重试
                  </Button>
                </div>
              ) : dataStatusState.data.has_bundled_source ? (
                <div className="space-y-1.5">
                  <div className="text-3xs font-medium text-muted-foreground">
                    可恢复的内置内容（不会影响你自建的蓝图）
                  </div>
                  <div className="flex flex-wrap gap-2">
                    {dataStatusState.data.scopes.map((scope) => (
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
                          {scope.available ? `${scope.file_count} 份` : '未找到'}
                        </Badge>
                      </div>
                    ))}
                  </div>
                </div>
              ) : (
                <p className="text-2xs text-muted-foreground">
                  当前没有可恢复的内置蓝图。点击「刷新蓝图列表」可以重新载入蓝图。
                </p>
              )}
            </div>
          </section>

          <section className="border border-border bg-card p-5">
            <h2 className="text-sm font-semibold text-foreground">数据概况</h2>
            <div className="mt-3">
              <KVGrid entries={RUNTIME_SPECS} />
            </div>
          </section>
        </div>
      </ScrollArea>

      <ConfirmDialog
        open={confirmOpen}
        onOpenChange={setConfirmOpen}
        title="恢复内置蓝图"
        description={
          dataStatus?.has_bundled_source
            ? '将用游戏自带的最新蓝图替换内置蓝图，并重新载入蓝图列表。你自建的蓝图不会受到影响。'
            : '当前没有可恢复的内置蓝图；确认后会重新载入蓝图列表。'
        }
        confirmLabel={restoring ? '正在恢复...' : '确认恢复'}
        busy={restoring}
        onConfirm={() => void handleRestore()}
      >
        {availableScopes.length > 0 && (
          <ul className="mt-3 space-y-1 border-t border-border pt-2.5 text-2xs text-foreground">
            {availableScopes.map((scope) => (
              <li key={scope.id} className="flex items-center justify-between">
                <span>{scope.name}</span>
                <span className="font-mono text-muted-foreground">
                  {scope.file_count} 份
                </span>
              </li>
            ))}
          </ul>
        )}
      </ConfirmDialog>
    </div>
  );
}
