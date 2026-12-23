/**
 * 通用二次确认弹窗：统一背景遮罩、层阶、无图标标题栏与取消/确认操作区。
 */

import { Dialog } from 'radix-ui';
import type { ReactNode } from 'react';
import { Button } from '@/ui/Button';
import { cn } from '@/ui/cn';
import { Z_LAYER } from '@/ui/layers';

export interface ConfirmDialogProps {
  /** 是否打开弹窗。 */
  open: boolean;
  /** 关闭或状态切换回调；`busy` 为真时屏蔽关闭。 */
  onOpenChange: (open: boolean) => void;
  /** 弹窗主标题（纯文字，不附加图标）。 */
  title: string;
  /** 可选大写英文副标。 */
  subtitle?: string;
  /** 确认说明文本。 */
  description?: string;
  /** 确认按钮文案。 */
  confirmLabel: string;
  /** 确认按钮前置图标（如删除或保存图标）。 */
  confirmIcon?: ReactNode;
  /** 取消按钮文案，默认「取消」。 */
  cancelLabel?: string;
  /** 视觉语气：`destructive` 用于删除或不可逆退出，默认 `default`。 */
  tone?: 'default' | 'destructive';
  /** 确认动作执行中：禁用按钮并阻止关闭。 */
  busy?: boolean;
  /** 点击确认按钮的回调。 */
  onConfirm: () => void;
  /** 可选补充内容（如错误提示框或影响清单）。 */
  children?: ReactNode;
}

export function ConfirmDialog({
  open,
  onOpenChange,
  title,
  subtitle,
  description,
  confirmLabel,
  confirmIcon,
  cancelLabel = '取消',
  tone = 'default',
  busy = false,
  onConfirm,
  children,
}: ConfirmDialogProps) {
  const handleOpenChange = (next: boolean) => {
    if (!next && busy) return;
    onOpenChange(next);
  };

  return (
    <Dialog.Root open={open} onOpenChange={handleOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.ENTITY_DIALOG} aic-backdrop-in bg-foreground/40 backdrop-blur-[1px]`}
        />
        <Dialog.Content
          {...(!description ? { 'aria-describedby': undefined } : {})}
          className={`fixed left-1/2 top-1/2 ${Z_LAYER.ENTITY_DIALOG} aic-dialog-in w-[400px] max-w-[calc(100vw-2rem)] -translate-x-1/2 -translate-y-1/2 rounded-[2px] border border-border bg-card p-5 shadow-xl focus-visible:outline-none`}
        >
          <div className="flex items-center gap-2">
            <span
              className={cn(
                'h-3.5 w-1 shrink-0',
                tone === 'destructive' ? 'bg-destructive' : 'bg-accent',
              )}
              aria-hidden
            />
            <Dialog.Title className="text-sm font-semibold tracking-tight text-foreground">
              {title}
            </Dialog.Title>
            {subtitle && (
              <span className="font-mono text-2xs uppercase tracking-widest text-muted-foreground">
                {subtitle}
              </span>
            )}
          </div>

          {description && (
            <Dialog.Description className="mt-3 text-xs leading-relaxed text-muted-foreground">
              {description}
            </Dialog.Description>
          )}

          {children}

          <div className="mt-5 flex items-center justify-end gap-2">
            <Button
              size="default"
              variant="outline"
              disabled={busy}
              onClick={() => handleOpenChange(false)}
            >
              {cancelLabel}
            </Button>
            <Button
              size="default"
              variant="default"
              disabled={busy}
              className={cn(
                tone === 'destructive' &&
                  'bg-destructive text-destructive-foreground hover:bg-destructive/90',
              )}
              onClick={onConfirm}
            >
              {confirmIcon}
              <span>{confirmLabel}</span>
            </Button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
