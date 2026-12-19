/**
 * 开始新游戏弹窗：
 *
 * - 基于 Radix Dialog 居中承载存档名称与各地区开局方式；
 * - 由开始界面按需挂载，关闭后不保留已填写的草稿；
 * - 创建与加载仍交由上层存档动作处理，弹窗只负责收集本次开局配置。
 */

import { Dialog } from 'radix-ui';
import { FolderPlus, Play, X } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import type { SaveSeedMode } from '@/domain/model/game';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';
import { Select, type SelectOption } from '@/ui/Select';

/** 开始新游戏弹窗收集的开局配置。 */
export interface NewGameDraft {
  /** 玩家填写的存档名称，留空时由上层生成默认名称。 */
  name: string;
  /** 四号谷地的初始化方式。 */
  valleySeed: SaveSeedMode;
  /** 武陵的初始化方式。 */
  wulingSeed: SaveSeedMode;
}

interface NewGameDialogProps {
  /** 创建存档请求是否正在进行。 */
  busy: boolean;
  /** 创建失败时展示给玩家的中文错误信息。 */
  error: string | null;
  /** 关闭弹窗。 */
  onClose: () => void;
  /** 提交开局配置，由上层发起建档并加载会话。 */
  onCreate: (draft: NewGameDraft) => void;
}

const SEED_OPTIONS: SelectOption[] = [
  { value: 'blueprint', label: '内置蓝图开局' },
  { value: 'blank', label: '空白基地开局' },
];

export function NewGameDialog({
  busy,
  error,
  onClose,
  onCreate,
}: NewGameDialogProps) {
  const [name, setName] = useState('');
  const [valleySeed, setValleySeed] = useState<SaveSeedMode>('blank');
  const [wulingSeed, setWulingSeed] = useState<SaveSeedMode>('blank');

  const handleSubmit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (busy) return;
    onCreate({ name, valleySeed, wulingSeed });
  };

  return (
    <Dialog.Root
      open
      onOpenChange={(next) => {
        if (!next && !busy) onClose();
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.GAME_DIALOG} aic-backdrop-in bg-foreground/25 backdrop-blur-[1px]`}
        />
        <Dialog.Content
          className={`fixed left-1/2 top-1/2 ${Z_LAYER.GAME_DIALOG} aic-dialog-in w-[480px] max-w-[calc(100vw-2rem)] -translate-x-1/2 -translate-y-1/2 overflow-hidden rounded-[2px] border border-border bg-card shadow-xl focus-visible:outline-none`}
        >
          <form onSubmit={handleSubmit} noValidate>
            <header className="flex h-12 items-center justify-between gap-4 border-b border-border bg-card px-5">
              <div className="flex min-w-0 items-center gap-2.5">
                <span
                  aria-hidden
                  className="h-3.5 w-1 shrink-0 bg-signal ring-1 ring-foreground/20"
                />
                <FolderPlus className="h-4 w-4 shrink-0 text-muted-foreground" />
                <Dialog.Title className="truncate text-sm font-semibold text-foreground">
                  开始新游戏
                </Dialog.Title>
                <span className="font-mono shrink-0 text-3xs tracking-[0.14em] text-muted-foreground/75">
                  NEW GAME
                </span>
              </div>

              <Button
                size="icon"
                variant="ghost"
                aria-label="关闭开始新游戏弹窗"
                disabled={busy}
                onClick={onClose}
              >
                <X className="h-4 w-4" />
              </Button>
            </header>

            <div className="space-y-4 p-5">
              <Dialog.Description className="text-xs leading-relaxed text-muted-foreground">
                新建一份包含四号谷地与武陵的本地存档。两个地区可以分别选择从内置蓝图或空白基地开局。
              </Dialog.Description>

              <label className="block space-y-1.5">
                <span className="block text-2xs font-medium text-muted-foreground">
                  存档名称
                </span>
                <input
                  type="text"
                  value={name}
                  autoFocus
                  onChange={(event) => setName(event.target.value)}
                  placeholder="可选，留空则按开局方式自动命名"
                  className="h-8 w-full rounded-[2px] border border-border bg-background px-2.5 text-xs text-foreground placeholder:text-muted-foreground/70 focus:border-foreground/50 focus:outline-none"
                />
              </label>

              <div className="grid grid-cols-2 gap-3">
                <SeedSelect
                  label="四号谷地"
                  value={valleySeed}
                  onValueChange={setValleySeed}
                />
                <SeedSelect
                  label="武陵"
                  value={wulingSeed}
                  onValueChange={setWulingSeed}
                />
              </div>

              {/* 提示与错误共用固定高度槽位，避免弹窗内容高度跳动 */}
              {error ? (
                <p
                  role="alert"
                  title={error}
                  className="h-[54px] overflow-hidden border-l-2 border-destructive bg-destructive/5 px-3 py-2 text-2xs leading-relaxed text-destructive"
                >
                  <span className="line-clamp-2">{error}</span>
                </p>
              ) : (
                <p className="h-[54px] overflow-hidden border-l-2 border-signal/70 bg-background/65 px-3 py-2 text-2xs leading-relaxed text-muted-foreground">
                  <span className="line-clamp-2">
                    选择蓝图开局时会载入该地区的全部工业基地；没有对应蓝图的地点会保留默认核心。
                  </span>
                </p>
              )}
            </div>

            <footer className="flex items-center justify-end gap-2 border-t border-border bg-background/50 px-5 py-3">
              <Button
                size="default"
                variant="outline"
                disabled={busy}
                onClick={onClose}
              >
                取消
              </Button>
              <Button
                type="submit"
                size="default"
                variant="default"
                disabled={busy}
                className="min-w-20"
              >
                <Play className="h-3.5 w-3.5" />
                <span>{busy ? '正在创建...' : '开始游戏'}</span>
              </Button>
            </footer>
          </form>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}

interface SeedSelectProps {
  /** 地区名称。 */
  label: string;
  /** 当前选中的开局方式。 */
  value: SaveSeedMode;
  /** 变更开局方式。 */
  onValueChange: (value: SaveSeedMode) => void;
}

/** 弹窗内的工程风格下拉选择；复用项目统一的 Radix Select 控件。 */
function SeedSelect({ label, value, onValueChange }: SeedSelectProps) {
  return (
    <label className="block space-y-1.5">
      <span className="block text-2xs font-medium text-muted-foreground">
        {label}
      </span>
      <Select
        value={value}
        options={SEED_OPTIONS}
        onValueChange={(next) => onValueChange(next as SaveSeedMode)}
        className="h-8 w-full bg-background px-2.5 hover:border-foreground/35"
        panelClassName={Z_LAYER.DIALOG_POPOVER}
      />
    </label>
  );
}
