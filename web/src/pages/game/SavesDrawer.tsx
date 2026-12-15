/**
 * 本地三层多存档与时间线回档抽屉：
 *
 * - 第一层：存档槽位列表（新建、重命名、删除、单条损坏隔离）；
 * - 第二层：展开任意槽位查看时间线快照（区分手动保存与 10 分钟自动存档，支持一键回档或删单条）；
 * - 当前有活跃游戏局时，支持直接保存新快照（可写备注）、另存为新槽位与退出本局。
 */

import {
  Archive,
  ChevronDown,
  ChevronRight,
  Clock,
  FolderPlus,
  History,
  LogOut,
  Pencil,
  Play,
  RefreshCw,
  Save,
  Trash2,
  X,
} from 'lucide-react';
import { useEffect, useState } from 'react';
import type { SaveSeedMode } from '@/domain/gameTypes';
import { formatWorldClock, useGameStore } from '@/store/gameStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

function formatTimestamp(ms: number): string {
  if (!ms) return '--';
  return new Date(ms).toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hour12: false,
  });
}

export function SavesDrawer() {
  const session = useGameStore((s) => s.session);
  const saves = useGameStore((s) => s.saves);
  const savesLoading = useGameStore((s) => s.savesLoading);
  const savesError = useGameStore((s) => s.savesError);
  const saveDetails = useGameStore((s) => s.saveDetails);
  const actionBusy = useGameStore((s) => s.actionBusy);

  const setDrawer = useGameStore((s) => s.setDrawer);
  const refreshSaves = useGameStore((s) => s.refreshSaves);
  const loadSaveDetail = useGameStore((s) => s.loadSaveDetail);
  const createAndOpenSave = useGameStore((s) => s.createAndOpenSave);
  const openSave = useGameStore((s) => s.openSave);
  const saveCurrent = useGameStore((s) => s.saveCurrent);
  const renameSave = useGameStore((s) => s.renameSave);
  const removeSave = useGameStore((s) => s.removeSave);
  const removeSnapshot = useGameStore((s) => s.removeSnapshot);
  const exitSession = useGameStore((s) => s.exitSession);

  const [expandedId, setExpandedId] = useState<string | null>(
    session?.save_id ?? null,
  );
  const [creating, setCreating] = useState(false);
  const [newName, setNewName] = useState('');
  const [valleySeed, setValleySeed] = useState<SaveSeedMode>('blueprint');
  const [wulingSeed, setWulingSeed] = useState<SaveSeedMode>('blank');
  const [saveLabel, setSaveLabel] = useState('');
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');

  useEffect(() => {
    void refreshSaves();
  }, [refreshSaves]);

  useEffect(() => {
    if (expandedId) {
      void loadSaveDetail(expandedId);
    }
  }, [expandedId, loadSaveDetail]);

  const toggleExpand = (saveId: string) => {
    setExpandedId((cur) => (cur === saveId ? null : saveId));
  };

  const handleCreate = async () => {
    await createAndOpenSave({
      name: newName.trim() || '新建游戏存档',
      active_region: 'valley_iv',
      seed: 'blank',
      region_seeds: {
        valley_iv: valleySeed,
        wuling: wulingSeed,
      },
      load: true,
      paused: false,
    });
    setCreating(false);
    setNewName('');
  };

  const handleSaveManual = async (saveAs: boolean) => {
    await saveCurrent({
      saveAs,
      name: saveAs && saveLabel.trim() ? saveLabel.trim() : undefined,
      label: !saveAs && saveLabel.trim() ? saveLabel.trim() : undefined,
    });
    setSaveLabel('');
  };

  const commitRename = async (saveId: string) => {
    const trimmed = renameDraft.trim();
    setRenamingId(null);
    if (!trimmed) return;
    await renameSave(saveId, trimmed);
  };

  return (
    <aside
      className={cn(
        `fixed bottom-4 right-24 top-12 ${Z_LAYER.POPOVER}`,
        'aic-popover-in flex w-[410px] flex-col rounded-[2px] border border-border bg-card/98 shadow-lg backdrop-blur-xs',
      )}
    >
      {/* 头部 */}
      <div className="flex items-center justify-between border-b border-border px-3.5 py-2.5">
        <div className="flex items-center gap-1.5">
          <Archive className="h-3.5 w-3.5 text-muted-foreground" />
          <span className="text-xs font-semibold text-foreground">
            多存档与时间线回档
          </span>
          <span className="font-mono text-3xs text-muted-foreground">
            {saves.length} 份
          </span>
        </div>
        <div className="flex items-center gap-1">
          <Button
            size="icon"
            variant="ghost"
            disabled={savesLoading}
            aria-label="刷新存档列表"
            onClick={() => void refreshSaves()}
          >
            <RefreshCw
              className={cn('h-3.5 w-3.5', savesLoading && 'animate-spin')}
            />
          </Button>
          <Button
            size="icon"
            variant="ghost"
            aria-label="关闭存档面板"
            onClick={() => setDrawer(null)}
          >
            <X className="h-3.5 w-3.5" />
          </Button>
        </div>
      </div>

      {/* 当前运行中存档快捷保存栏 */}
      {session && (
        <div className="space-y-2 border-b border-border bg-muted/35 px-3.5 py-2.5">
          <div className="flex items-center justify-between gap-2">
            <span className="truncate text-xs font-medium text-foreground">
              当前：{session.save_name}
            </span>
            <Button
              size="sm"
              variant="ghost"
              disabled={actionBusy}
              className="h-6 px-2 text-2xs text-muted-foreground hover:text-destructive"
              onClick={() => void exitSession()}
            >
              <LogOut className="h-3 w-3" />
              <span>退回启航页</span>
            </Button>
          </div>
          <div className="flex items-center gap-1.5">
            <input
              type="text"
              value={saveLabel}
              onChange={(e) => setSaveLabel(e.target.value)}
              placeholder="可选备注或另存名称..."
              className="h-7 flex-1 rounded-[2px] border border-border bg-background px-2 text-xs text-foreground placeholder:text-muted-foreground/70 focus:border-foreground/50 focus:outline-none"
            />
            <Button
              size="sm"
              variant="default"
              disabled={actionBusy}
              className="h-7 px-2.5"
              onClick={() => void handleSaveManual(false)}
            >
              <Save className="h-3 w-3" />
              <span>保存</span>
            </Button>
            <Button
              size="sm"
              variant="outline"
              disabled={actionBusy}
              className="h-7 px-2"
              onClick={() => void handleSaveManual(true)}
            >
              <span>另存</span>
            </Button>
          </div>
        </div>
      )}

      {/* 新建存档折叠表单 */}
      <div className="border-b border-border px-3.5 py-2">
        {!creating ? (
          <Button
            size="default"
            variant="outline"
            className="h-7 w-full"
            onClick={() => setCreating(true)}
          >
            <FolderPlus className="h-3.5 w-3.5" />
            <span>新建游戏存档</span>
          </Button>
        ) : (
          <div className="space-y-2 py-1">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-foreground">
                新建整游存档（含四号谷地 + 武陵）
              </span>
              <button
                type="button"
                onClick={() => setCreating(false)}
                className="text-2xs text-muted-foreground hover:text-foreground cursor-pointer"
              >
                取消
              </button>
            </div>
            <input
              type="text"
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="存档名称（如：四号谷地开荒）"
              className="h-7 w-full rounded-[2px] border border-border bg-background px-2 text-xs text-foreground focus:border-foreground/50 focus:outline-none"
            />
            <div className="grid grid-cols-2 gap-2 text-2xs">
              <label className="space-y-1">
                <span className="text-muted-foreground">四号谷地初始布局</span>
                <select
                  value={valleySeed}
                  onChange={(e) =>
                    setValleySeed(e.target.value as SaveSeedMode)
                  }
                  className="h-7 w-full rounded-[2px] border border-border bg-background px-1.5 text-xs text-foreground"
                >
                  <option value="blueprint">内置毕业蓝图开局</option>
                  <option value="blank">空白核心开局</option>
                </select>
              </label>
              <label className="space-y-1">
                <span className="text-muted-foreground">武陵初始布局</span>
                <select
                  value={wulingSeed}
                  onChange={(e) =>
                    setWulingSeed(e.target.value as SaveSeedMode)
                  }
                  className="h-7 w-full rounded-[2px] border border-border bg-background px-1.5 text-xs text-foreground"
                >
                  <option value="blank">空白核心开局</option>
                  <option value="blueprint">内置毕业蓝图开局</option>
                </select>
              </label>
            </div>
            <Button
              size="default"
              variant="default"
              disabled={actionBusy}
              className="h-7 w-full"
              onClick={() => void handleCreate()}
            >
              <span>创建并立即进入</span>
            </Button>
          </div>
        )}
      </div>

      {/* 第一层存档列表 + 展开的第二层时间线快照 */}
      <ScrollArea className="min-h-0 flex-1">
        <div className="divide-y divide-border">
          {savesError && (
            <div className="p-3 text-xs text-destructive">{savesError}</div>
          )}
          {saves.length === 0 && !savesLoading && (
            <div className="px-4 py-10 text-center text-xs text-muted-foreground">
              暂无本地游戏存档，点击上方新建一份开始游玩。
            </div>
          )}
          {saves.map((slot) => {
            const isCurrent = session?.save_id === slot.id;
            const isExpanded = expandedId === slot.id;
            const detail = saveDetails[slot.id];

            return (
              <div key={slot.id} className="px-3.5 py-2.5">
                <div className="flex items-start justify-between gap-2">
                  <button
                    type="button"
                    disabled={!slot.valid}
                    onClick={() => toggleExpand(slot.id)}
                    className="flex min-w-0 flex-1 items-start gap-1.5 text-left cursor-pointer disabled:cursor-default"
                  >
                    <span className="mt-0.5 text-muted-foreground">
                      {isExpanded ? (
                        <ChevronDown className="h-3.5 w-3.5" />
                      ) : (
                        <ChevronRight className="h-3.5 w-3.5" />
                      )}
                    </span>
                    <div className="min-w-0 flex-1">
                      {renamingId === slot.id ? (
                        <input
                          type="text"
                          autoFocus
                          value={renameDraft}
                          onClick={(e) => e.stopPropagation()}
                          onChange={(e) => setRenameDraft(e.target.value)}
                          onBlur={() => void commitRename(slot.id)}
                          onKeyDown={(e) => {
                            if (e.key === 'Enter') void commitRename(slot.id);
                            if (e.key === 'Escape') setRenamingId(null);
                          }}
                          className="h-6 w-full rounded-[2px] border border-foreground/50 bg-background px-1.5 text-xs text-foreground focus:outline-none"
                        />
                      ) : (
                        <div className="flex items-center gap-1.5">
                          <span className="truncate text-xs font-semibold text-foreground">
                            {slot.name}
                          </span>
                          {isCurrent && (
                            <Badge variant="default" className="text-3xs">
                              运行中
                            </Badge>
                          )}
                          {!slot.valid && (
                            <Badge variant="destructive" className="text-3xs">
                              损坏
                            </Badge>
                          )}
                        </div>
                      )}
                      <div className="mt-0.5 flex flex-wrap items-center gap-x-2 font-mono text-3xs text-muted-foreground">
                        <span>{slot.snapshot_count} 个保存点</span>
                        {slot.latest && (
                          <span>{formatWorldClock(slot.latest.world_secs)}</span>
                        )}
                        <span>{formatTimestamp(slot.updated_at_ms)}</span>
                      </div>
                      {slot.error && (
                        <p className="mt-1 text-2xs text-destructive">
                          {slot.error}
                        </p>
                      )}
                    </div>
                  </button>

                  <div className="flex shrink-0 items-center gap-1">
                    {slot.valid && (
                      <Button
                        size="icon-sm"
                        variant={isCurrent ? 'outline' : 'default'}
                        disabled={actionBusy}
                        title="加载最新保存点"
                        aria-label="加载存档"
                        onClick={() => void openSave(slot.id)}
                      >
                        <Play className="h-3 w-3" />
                      </Button>
                    )}
                    {slot.valid && (
                      <Button
                        size="icon-sm"
                        variant="ghost"
                        title="重命名存档"
                        aria-label="重命名存档"
                        onClick={() => {
                          setRenamingId(slot.id);
                          setRenameDraft(slot.name);
                        }}
                      >
                        <Pencil className="h-3 w-3" />
                      </Button>
                    )}
                    <Button
                      size="icon-sm"
                      variant="ghost"
                      disabled={actionBusy}
                      title="删除整个存档"
                      aria-label="删除存档"
                      className="text-muted-foreground hover:text-destructive"
                      onClick={() => void removeSave(slot.id)}
                    >
                      <Trash2 className="h-3 w-3" />
                    </Button>
                  </div>
                </div>

                {/* 第二层：时间线快照列表（手动 + 自动，支持回档） */}
                {isExpanded && slot.valid && (
                  <div className="mt-2.5 ml-4 space-y-1.5 border-l border-border pl-3">
                    <div className="flex items-center gap-1 font-mono text-3xs text-muted-foreground">
                      <History className="h-3 w-3" />
                      <span>时间线保存点（自动存档每 10 分钟 / 最多 10 份）</span>
                    </div>
                    {!detail ? (
                      <div className="py-2 font-mono text-3xs text-muted-foreground">
                        读取时间线中...
                      </div>
                    ) : detail.snapshots.length === 0 ? (
                      <div className="py-1 text-2xs text-muted-foreground">
                        暂无历史快照
                      </div>
                    ) : (
                      detail.snapshots.map((snap) => (
                        <div
                          key={snap.id}
                          className="flex items-center justify-between gap-2 rounded-[2px] border border-border/70 bg-background/70 px-2 py-1.5"
                        >
                          <div className="min-w-0">
                            <div className="flex items-center gap-1.5">
                              <Badge
                                variant={
                                  snap.kind === 'auto'
                                    ? 'secondary'
                                    : 'outline'
                                }
                                className="px-1 py-0 text-3xs"
                              >
                                {snap.kind === 'auto' ? '自动' : '手动'}
                              </Badge>
                              <span className="truncate text-2xs font-medium text-foreground">
                                {snap.label || '保存点'}
                              </span>
                            </div>
                            <div className="mt-0.5 flex items-center gap-2 font-mono text-3xs text-muted-foreground">
                              <span className="flex items-center gap-0.5">
                                <Clock className="h-2.5 w-2.5" />
                                {formatWorldClock(snap.world_secs)}
                              </span>
                              <span>{formatTimestamp(snap.created_at_ms)}</span>
                            </div>
                          </div>

                          <div className="flex shrink-0 items-center gap-1">
                            <Button
                              size="sm"
                              variant="outline"
                              disabled={actionBusy}
                              className="h-6 px-2 text-3xs"
                              onClick={() => void openSave(slot.id, snap.id)}
                            >
                              回档
                            </Button>
                            {detail.snapshots.length > 1 && (
                              <Button
                                size="icon-sm"
                                variant="ghost"
                                disabled={actionBusy}
                                title="删除此条快照"
                                aria-label="删除快照"
                                className="h-6 w-6 text-muted-foreground hover:text-destructive"
                                onClick={() =>
                                  void removeSnapshot(slot.id, snap.id)
                                }
                              >
                                <Trash2 className="h-3 w-3" />
                              </Button>
                            )}
                          </div>
                        </div>
                      ))
                    )}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </ScrollArea>
    </aside>
  );
}
