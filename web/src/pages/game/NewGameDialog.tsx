/**
 * 开始新游戏弹窗：
 *
 * - 基于 Radix Dialog 居中承载存档名称与各地区开局方式；
 * - 由开始界面按需挂载，关闭后不保留已填写的草稿；
 * - 创建与加载仍交由上层存档动作处理，弹窗只负责收集本次开局配置。
 */

import { Dialog } from 'radix-ui';
import { ChevronDown, FolderPlus, Play, X } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import type { SaveSeedMode } from '@/domain/gameTypes';
import { Button } from '@/ui/Button';
import { Z_LAYER } from '@/ui/layers';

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

const SEED_OPTIONS: { value: SaveSeedMode; label: string }[] = [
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
  const [valleySeed, setValleySeed] = useState<SaveSeedMode>('blueprint');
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

              <p className="border-l-2 border-signal/70 bg-background/65 px-3 py-2 text-2xs leading-relaxed text-muted-foreground">
                蓝图开局会加载该地区全部工业基地；缺少内置蓝图的地图保留空基地与常驻协议核心。
              </p>

              {error && (
                <p
                  role="alert"
                  className="rounded-[2px] border border-destructive/40 bg-destructive/10 px-3 py-2 text-xs leading-relaxed text-destructive"
                >
                  {error}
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

/** 弹窗内的原生下拉选择，沿用工程机能描边风格并避免嵌套弹层。 */
function SeedSelect({ label, value, onValueChange }: SeedSelectProps) {
  return (
    <label className="block space-y-1.5">
      <span className="block text-2xs font-medium text-muted-foreground">
        {label}
      </span>
      <span className="relative block">
        <select
          value={value}
          onChange={(event) =>
            onValueChange(event.target.value as SaveSeedMode)
          }
          className="h-8 w-full cursor-pointer appearance-none rounded-[2px] border border-border bg-background px-2.5 pr-7 text-xs font-medium text-foreground transition-colors hover:border-foreground/35 focus-visible:border-foreground/50 focus-visible:outline-none"
        >
          {SEED_OPTIONS.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
        <ChevronDown className="pointer-events-none absolute right-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
      </span>
    </label>
  );
}
