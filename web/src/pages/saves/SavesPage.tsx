/**
 * 存档管理页（`/saves`）：
 *
 * - 顶栏右侧（仅游戏进行中）：保存点名称输入框 + 「保存」按钮，直接存入当前存档；
 * - 左栏：简洁的存档槽位列表，仅用于切换查看；
 * - 右栏：顶部支持编辑名称、加载最新进度与删除存档（需确认）；下方展示该存档的全部保存点记录并支持加载或删除（需确认）。
 */

import { Dialog } from 'radix-ui';
import {
  AlertTriangle,
  Archive,
  Check,
  Clock,
  History,
  Pencil,
  Play,
  RefreshCw,
  Save,
  Trash2,
  X,
} from 'lucide-react';
import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router';
import { resolveSaveListStatus } from '@/domain/game/saveList';
import { GAME_PATH } from '@/app/routes';
import { usePageBack } from '@/app/usePageBack';
import { formatWorldClock, useGameStore } from '@/store/gameStore';
import { useOverlayStore } from '@/store/overlayStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { PageHeader } from '@/ui/PageHeader';
import { ScrollArea } from '@/ui/ScrollArea';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

function formatTimestamp(ms: number): string {
  if (!ms) return '--';
  return new Date(ms).toLocaleString('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  });
}

type DeleteTarget =
  | { kind: 'save'; saveId: string; title: string }
  | { kind: 'snapshot'; saveId: string; snapshotId: string; title: string };

export function SavesPage() {
  const navigate = useNavigate();
  const { backLabel, onBack } = usePageBack();
  const closeMenu = useOverlayStore((s) => s.closeMenu);

  const session = useGameStore((s) => s.session);
  const saves = useGameStore((s) => s.saves);
  const savesLoading = useGameStore((s) => s.savesLoading);
  const savesError = useGameStore((s) => s.savesError);
  const saveDetails = useGameStore((s) => s.saveDetails);
  const saveDetailErrors = useGameStore((s) => s.saveDetailErrors);
  const actionBusy = useGameStore((s) => s.actionBusy);
  const actionError = useGameStore((s) => s.actionError);

  const refreshSaves = useGameStore((s) => s.refreshSaves);
  const loadSaveDetail = useGameStore((s) => s.loadSaveDetail);
  const openSave = useGameStore((s) => s.openSave);
  const saveCurrent = useGameStore((s) => s.saveCurrent);
  const renameSave = useGameStore((s) => s.renameSave);
  const removeSave = useGameStore((s) => s.removeSave);
  const removeSnapshot = useGameStore((s) => s.removeSnapshot);
  const clearActionError = useGameStore((s) => s.clearActionError);

  const [selectedId, setSelectedId] = useState<string | null>(
    session?.save_id ?? null,
  );
  const [editingName, setEditingName] = useState(false);
  const [nameDraft, setNameDraft] = useState('');

  // 保存点名称输入（直接存入当前存档，留空使用默认名称）
  const [saveLabel, setSaveLabel] = useState('');

  // 删除确认弹窗状态
  const [deleteTarget, setDeleteTarget] = useState<DeleteTarget | null>(null);

  useEffect(() => {
    void refreshSaves();
  }, [refreshSaves]);

  const resolvedSelectedId = (() => {
    if (selectedId && saves.some((s) => s.id === selectedId)) {
      return selectedId;
    }
    if (session?.save_id && saves.some((s) => s.id === session.save_id)) {
      return session.save_id;
    }
    return saves[0]?.id ?? null;
  })();

  const selectedSlot =
    saves.find((s) => s.id === resolvedSelectedId) ?? null;

  useEffect(() => {
    if (selectedSlot?.valid) {
      void loadSaveDetail(selectedSlot.id);
    }
  }, [selectedSlot?.id, selectedSlot?.valid, loadSaveDetail]);

  const handleSelectSlot = (id: string) => {
    setSelectedId(id);
    setEditingName(false);
  };

  const executeLoad = async (saveId: string, snapshotId?: string) => {
    const ok = await openSave(saveId, snapshotId);
    if (ok) {
      closeMenu();
      navigate(GAME_PATH);
    }
  };

  const handleLoad = async (saveId: string, snapshotId?: string) => {
    await executeLoad(saveId, snapshotId);
  };

  const handleSave = async () => {
    const trimmed = saveLabel.trim();
    const ok = await saveCurrent({
      label: trimmed || undefined,
    });
    if (ok) {
      setSaveLabel('');
    }
  };

  const startEditName = () => {
    if (!selectedSlot || !selectedSlot.valid) return;
    setNameDraft(selectedSlot.name);
    setEditingName(true);
  };

  const commitEditName = async () => {
    if (!selectedSlot) return;
    const trimmed = nameDraft.trim();
    setEditingName(false);
    if (!trimmed || trimmed === selectedSlot.name) return;
    await renameSave(selectedSlot.id, trimmed);
  };

  const handleConfirmDelete = async () => {
    if (!deleteTarget) return;
    const target = deleteTarget;
    setDeleteTarget(null);
    if (target.kind === 'save') {
      await removeSave(target.saveId);
    } else {
      await removeSnapshot(target.saveId, target.snapshotId);
    }
  };

  const selectedDetail = selectedSlot ? saveDetails[selectedSlot.id] : undefined;
  const listStatus = resolveSaveListStatus({
    loading: savesLoading,
    error: savesError,
    count: saves.length,
  });

  return (
    <div className="flex h-full w-full flex-col bg-background">
      <PageHeader
        backLabel={backLabel}
        onBack={onBack}
        title="存档管理"
        subtitle="ARCHIVE"
        actions={
          session ? (
            <div className="flex items-center gap-2">
              <input
                type="text"
                value={saveLabel}
                onChange={(e) => setSaveLabel(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' && !actionBusy) {
                    void handleSave();
                  }
                }}
                placeholder="保存点名称（可选）"
                className="h-7 w-44 rounded-[2px] border border-border bg-background px-2.5 text-xs text-foreground placeholder:text-muted-foreground/70 focus:border-foreground/50 focus:outline-none"
              />
              <Button
                size="default"
                variant="default"
                disabled={actionBusy}
                onClick={() => void handleSave()}
              >
                <Save className="h-3.5 w-3.5" />
                <span>保存</span>
              </Button>
            </div>
          ) : undefined
        }
      />

      {/* 主体左右双栏：左侧定宽存档列表 + 右侧自适应详情与保存记录 */}
      <div className="mx-auto flex min-h-0 w-full max-w-6xl flex-1 gap-4 overflow-hidden p-5">
        {/* 左栏：存档槽位列表（纯净选择，不放杂乱按钮） */}
        <section className="flex min-h-0 w-72 shrink-0 flex-col border border-border bg-card lg:w-80">
          <div className="flex items-center justify-between border-b border-border px-4 py-2.5">
            <span className="text-xs font-semibold text-foreground">
              存档列表
            </span>
            <span className="font-mono text-3xs tracking-wider text-muted-foreground/70">
              SLOTS
            </span>
          </div>

          <ScrollArea className="min-h-0 flex-1">
            {listStatus === 'loading' && saves.length === 0 ? (
              <div
                role="status"
                className="flex flex-col items-center justify-center gap-2 px-6 py-16 text-center"
              >
                <RefreshCw className="h-6 w-6 animate-spin text-muted-foreground/60" />
                <div className="text-xs text-muted-foreground">
                  正在读取存档列表…
                </div>
              </div>
            ) : listStatus === 'error' && saves.length === 0 ? (
              <div
                role="alert"
                className="flex flex-col items-center justify-center gap-2.5 px-6 py-16 text-center"
              >
                <AlertTriangle className="h-6 w-6 text-destructive/70" />
                <div className="text-xs font-semibold text-destructive">
                  存档列表读取失败
                </div>
                <div className="break-words text-2xs text-muted-foreground">
                  {savesError}
                </div>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={savesLoading}
                  onClick={() => void refreshSaves()}
                >
                  <RefreshCw className="h-3 w-3" />
                  <span>重试</span>
                </Button>
              </div>
            ) : listStatus === 'empty' ? (
              <div className="flex flex-col items-center justify-center gap-2 px-6 py-16 text-center">
                <Archive className="h-7 w-7 text-muted-foreground/40" />
                <div className="text-xs text-muted-foreground">暂无存档</div>
              </div>
            ) : (
              <div>
                {savesError !== null && (
                  <div
                    role="alert"
                    className="flex items-start justify-between gap-3 border-b border-destructive/30 bg-destructive/5 px-4 py-2.5 text-xs text-destructive"
                  >
                    <div className="min-w-0">
                      <div className="font-semibold">存档列表读取失败</div>
                      <div className="mt-0.5 break-words text-2xs text-destructive/80">
                        {savesError}
                      </div>
                    </div>
                    <button
                      type="button"
                      disabled={savesLoading}
                      onClick={() => void refreshSaves()}
                      className="inline-flex shrink-0 items-center gap-1 text-xs font-medium text-destructive hover:underline disabled:cursor-not-allowed disabled:opacity-45 cursor-pointer"
                    >
                      <RefreshCw
                        className={cn(
                          'h-3 w-3',
                          savesLoading && 'animate-spin',
                        )}
                      />
                      <span>重试</span>
                    </button>
                  </div>
                )}
                <div className="divide-y divide-border">
                  {saves.map((slot) => {
                    const isCurrent = session?.save_id === slot.id;
                    const isSelected = resolvedSelectedId === slot.id;
                    return (
                      <button
                        key={slot.id}
                        type="button"
                        onClick={() => handleSelectSlot(slot.id)}
                        className={cn(
                          'relative flex w-full flex-col gap-1 px-4 py-3 text-left transition-colors cursor-pointer',
                          isSelected ? 'bg-accent/70' : 'hover:bg-muted/40',
                        )}
                      >
                        <span
                          aria-hidden
                          className={cn(
                            'absolute inset-y-0 left-0 w-[3px] transition-colors',
                            isSelected ? 'bg-signal' : 'bg-transparent',
                          )}
                        />

                        <div className="flex items-center gap-1.5">
                          <span className="truncate text-sm font-semibold text-foreground">
                            {slot.name}
                          </span>
                          {isCurrent && (
                            <Badge variant="default" className="text-3xs">
                              当前
                            </Badge>
                          )}
                          {!slot.valid && (
                            <Badge variant="destructive" className="text-3xs">
                              损坏
                            </Badge>
                          )}
                        </div>

                        <div className="flex items-center justify-between gap-2 font-mono text-3xs text-muted-foreground">
                          <span>{formatTimestamp(slot.updated_at_ms)}</span>
                          {slot.latest && (
                            <span>
                              {formatWorldClock(slot.latest.world_secs)}
                            </span>
                          )}
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>
            )}
          </ScrollArea>
        </section>

        {/* 右栏：顶部编辑名称 + 加载/删除，下方保存点列表 */}
        <section className="flex min-h-0 min-w-0 flex-1 flex-col border border-border bg-card">
          {selectedSlot ? (
            <>
              <div className="flex min-w-0 flex-nowrap items-center justify-between gap-3 border-b border-border px-5 py-3.5">
                <div className="flex min-w-0 flex-1 items-center gap-2">
                  {editingName ? (
                    <div className="flex min-w-0 flex-1 items-center gap-1.5">
                      <input
                        type="text"
                        autoFocus
                        value={nameDraft}
                        onChange={(e) => setNameDraft(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === 'Enter') void commitEditName();
                          if (e.key === 'Escape') setEditingName(false);
                        }}
                        className="h-7 min-w-0 flex-1 max-w-xs rounded-[2px] border border-foreground/50 bg-background px-2 text-sm font-semibold text-foreground focus:outline-none"
                      />
                      <Button
                        size="icon"
                        variant="default"
                        aria-label="确认名称"
                        onClick={() => void commitEditName()}
                      >
                        <Check className="h-3.5 w-3.5" />
                      </Button>
                      <Button
                        size="icon"
                        variant="ghost"
                        aria-label="取消编辑"
                        onClick={() => setEditingName(false)}
                      >
                        <X className="h-3.5 w-3.5" />
                      </Button>
                    </div>
                  ) : (
                    <>
                      <h2 className="min-w-0 truncate text-base font-semibold text-foreground">
                        {selectedSlot.name}
                      </h2>
                      {selectedSlot.valid && (
                        <Button
                          size="icon-sm"
                          variant="ghost"
                          title="编辑存档名称"
                          aria-label="编辑存档名称"
                          className="shrink-0 text-muted-foreground hover:text-foreground"
                          onClick={startEditName}
                        >
                          <Pencil className="h-3.5 w-3.5" />
                        </Button>
                      )}
                    </>
                  )}
                </div>

                <div className="flex shrink-0 items-center gap-2">
                  {selectedSlot.valid && (
                    <Button
                      size="default"
                      variant="default"
                      disabled={actionBusy || session?.save_id === selectedSlot.id}
                      title={
                        session?.save_id === selectedSlot.id
                          ? '正在游玩该存档；如需回档请在下方选择具体保存点'
                          : undefined
                      }
                      onClick={() => void handleLoad(selectedSlot.id)}
                    >
                      <Play className="h-3.5 w-3.5" />
                      <span>
                        {session?.save_id === selectedSlot.id ? '正在游玩' : '加载最新'}
                      </span>
                    </Button>
                  )}
                  <Button
                    size="default"
                    variant="outline"
                    disabled={actionBusy || session?.save_id === selectedSlot.id}
                    title={
                      session?.save_id === selectedSlot.id
                        ? '正在游玩该存档，请先返回开始界面后再删除'
                        : '删除该存档'
                    }
                    className="text-muted-foreground hover:border-destructive/60 hover:text-destructive"
                    onClick={() =>
                      setDeleteTarget({
                        kind: 'save',
                        saveId: selectedSlot.id,
                        title: selectedSlot.name,
                      })
                    }
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                    <span>删除</span>
                  </Button>
                </div>
              </div>

              <ScrollArea className="min-h-0 flex-1">
                {!selectedSlot.valid ? (
                  <div className="flex items-center gap-2 p-6 text-xs text-destructive">
                    <AlertTriangle className="h-4 w-4 shrink-0" />
                    <span>存档文件已损坏，无法读取。</span>
                  </div>
                ) : !selectedDetail ? (
                  saveDetailErrors[selectedSlot.id] ? (
                    <div
                      role="alert"
                      className="flex items-center justify-between gap-3 p-6 text-xs text-destructive"
                    >
                      <span className="min-w-0 break-words">
                        读取保存记录失败：{saveDetailErrors[selectedSlot.id]}
                      </span>
                      <Button
                        size="default"
                        variant="outline"
                        className="shrink-0"
                        onClick={() => void loadSaveDetail(selectedSlot.id)}
                      >
                        重试
                      </Button>
                    </div>
                  ) : (
                    <div className="p-6 text-xs text-muted-foreground">
                      读取保存记录中…
                    </div>
                  )
                ) : selectedDetail.snapshots.length === 0 ? (
                  <div className="p-6 text-xs text-muted-foreground">
                    暂无保存记录。
                  </div>
                ) : (
                  <div className="space-y-2 p-4">
                    {selectedDetail.snapshots.map((snap, idx) => {
                      const isLatest = idx === 0;
                      const displayTitle =
                        snap.label ||
                        (snap.kind === 'auto' ? '自动存档' : '手动保存');
                      return (
                        <div
                          key={snap.id}
                          className={cn(
                            'flex items-center justify-between gap-3 border px-4 py-3 transition-colors',
                            isLatest
                              ? 'border-foreground/30 bg-background'
                              : 'border-border bg-background/60 hover:border-foreground/30',
                          )}
                        >
                          <div className="min-w-0">
                            <div className="flex items-center gap-2">
                              <Badge
                                variant={
                                  snap.kind === 'auto' ? 'secondary' : 'outline'
                                }
                                className="text-3xs"
                              >
                                {snap.kind === 'auto' ? '自动' : '手动'}
                              </Badge>
                              <span className="truncate text-xs font-semibold text-foreground">
                                {displayTitle}
                              </span>
                            </div>

                            <div className="mt-1 flex items-center gap-3 font-mono text-2xs text-muted-foreground">
                              <span className="inline-flex items-center gap-1 text-foreground">
                                <Clock className="h-3 w-3 text-muted-foreground" />
                                {formatWorldClock(snap.world_secs)}
                              </span>
                              <span>{formatTimestamp(snap.created_at_ms)}</span>
                            </div>
                          </div>

                          <div className="flex shrink-0 items-center gap-1.5">
                            <Button
                              size="default"
                              variant={isLatest ? 'default' : 'outline'}
                              disabled={actionBusy}
                              onClick={() =>
                                void handleLoad(selectedSlot.id, snap.id)
                              }
                            >
                              <Play className="h-3.5 w-3.5" />
                              <span>加载</span>
                            </Button>
                            {selectedDetail.snapshots.length > 1 && (
                              <Button
                                size="icon"
                                variant="ghost"
                                disabled={actionBusy}
                                title="删除此条记录"
                                aria-label="删除此条记录"
                                className="text-muted-foreground hover:text-destructive"
                                onClick={() =>
                                  setDeleteTarget({
                                    kind: 'snapshot',
                                    saveId: selectedSlot.id,
                                    snapshotId: snap.id,
                                    title: `${displayTitle}（${formatTimestamp(snap.created_at_ms)}）`,
                                  })
                                }
                              >
                                <Trash2 className="h-3.5 w-3.5" />
                              </Button>
                            )}
                          </div>
                        </div>
                      );
                    })}
                  </div>
                )}
              </ScrollArea>
            </>
          ) : (
            <div className="flex flex-1 flex-col items-center justify-center gap-2 p-8 text-center text-xs text-muted-foreground">
              <History className="h-6 w-6 text-muted-foreground/40" />
              <span>选择一份存档查看保存记录</span>
            </div>
          )}
        </section>
      </div>

      {/* 操作错误使用固定浮层，不参与页面文档流，避免挤动主体高度 */}
      {actionError !== null && (
        <div
          role="alert"
          className={`fixed left-1/2 top-12 ${Z_LAYER.POPOVER} flex max-w-[min(560px,calc(100vw-2rem))] -translate-x-1/2 items-center gap-2 rounded-[2px] border border-destructive/50 bg-card px-3 py-1.5 text-xs text-destructive shadow-md backdrop-blur-xs`}
        >
          <span className="min-w-0 break-words">{actionError}</span>
          <button
            type="button"
            aria-label="关闭提示"
            onClick={clearActionError}
            className="shrink-0 text-muted-foreground hover:text-foreground cursor-pointer"
          >
            <X className="h-3 w-3" />
          </button>
        </div>
      )}

      {/* 删除二次确认弹窗 */}
      <Dialog.Root
        open={deleteTarget !== null}
        onOpenChange={(open) => {
          if (!open) setDeleteTarget(null);
        }}
      >
        <Dialog.Portal>
          <Dialog.Overlay
            className={`fixed inset-0 ${Z_LAYER.ENTITY_DIALOG} bg-foreground/25 backdrop-blur-[1px]`}
          />
          <Dialog.Content
            aria-describedby={undefined}
            className={`fixed left-1/2 top-1/2 ${Z_LAYER.ENTITY_DIALOG} w-full max-w-sm -translate-x-1/2 -translate-y-1/2 border border-border bg-card p-5 shadow-lg focus-visible:outline-none`}
          >
            <div className="flex items-center gap-2 text-destructive">
              <AlertTriangle className="h-4 w-4 shrink-0" />
              <Dialog.Title className="text-sm font-semibold text-foreground">
                {deleteTarget?.kind === 'save' ? '删除存档' : '删除保存记录'}
              </Dialog.Title>
            </div>

            <p className="mt-3 text-xs leading-relaxed text-muted-foreground">
              {deleteTarget?.kind === 'save'
                ? `确认删除存档「${deleteTarget.title}」及其全部保存记录？删除后无法恢复。`
                : `确认删除记录「${deleteTarget?.title ?? ''}」？删除后无法恢复。`}
            </p>

            <div className="mt-5 flex justify-end gap-2">
              <Button
                size="default"
                variant="outline"
                onClick={() => setDeleteTarget(null)}
              >
                取消
              </Button>
              <Button
                size="default"
                variant="default"
                disabled={actionBusy}
                className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                onClick={() => void handleConfirmDelete()}
              >
                <Trash2 className="h-3.5 w-3.5" />
                <span>确认删除</span>
              </Button>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>

    </div>
  );
}
