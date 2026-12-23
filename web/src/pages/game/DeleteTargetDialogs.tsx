/**
 * 局内删除二次确认与路径删除形式选择弹窗：
 *
 * - 普通设备与 1×1 物流功能件：复用 `ConfirmDialog` 执行二次确认；
 * - 地面传送带与高架管道：先选择「删除这一格」或「删除整段」，再点击「确认删除」执行。
 */

import { Dialog } from 'radix-ui';
import { Scissors, Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { ResolvedBuilding, ResolvedPath } from '@/domain/layout/geometry';
import { conduitFlowOfRole } from '@/domain/view/deviceRuntime';
import { Button } from '@/ui/Button';
import { cn } from '@/ui/cn';
import { ConfirmDialog } from '@/ui/ConfirmDialog';
import { Z_LAYER } from '@/ui/layers';

interface DeleteBuildingDialogProps {
  open: boolean;
  building: ResolvedBuilding;
  busy: boolean;
  onOpenChange: (open: boolean) => void;
  onConfirm: () => void;
}

/** 普通建筑与 1×1 物流功能件的删除确认弹窗。 */
export function DeleteBuildingDialog({
  open,
  building,
  busy,
  onOpenChange,
  onConfirm,
}: DeleteBuildingDialogProps) {
  const isConduit = conduitFlowOfRole(building.def.role) !== null;
  const description = isConduit
    ? `坐标 (${building.x}, ${building.y})，将解除配对并清空缓存。`
    : `坐标 (${building.x}, ${building.y})，固态物品退回总仓，液/气态清空。`;

  return (
    <ConfirmDialog
      open={open}
      onOpenChange={onOpenChange}
      title={`删除「${building.def.name}」`}
      subtitle="DELETE"
      description={description}
      confirmLabel={busy ? '正在删除...' : '确认删除'}
      confirmIcon={<Trash2 className="h-3.5 w-3.5" />}
      tone="destructive"
      busy={busy}
      onConfirm={onConfirm}
    />
  );
}

type PathDeleteMode = 'cell' | 'segment';

interface DeletePathDialogProps {
  open: boolean;
  isPipe: boolean;
  segment: ResolvedPath;
  cell: [number, number];
  busy: boolean;
  onOpenChange: (open: boolean) => void;
  onDeleteCell: () => void;
  onDeleteSegment: () => void;
}

/** 传送带与高架管道的删除确认弹窗：先选范围（这一格 / 整段），再点「确认删除」。 */
export function DeletePathDialog({
  open,
  isPipe,
  segment,
  cell,
  busy,
  onOpenChange,
  onDeleteCell,
  onDeleteSegment,
}: DeletePathDialogProps) {
  const [mode, setMode] = useState<PathDeleteMode>('cell');
  const label = isPipe ? '高架管道' : '地面传送带';
  const totalCells = segment.cells.length;

  useEffect(() => {
    if (open) {
      setMode('cell');
    }
  }, [open]);

  const handleOpenChange = (next: boolean) => {
    if (!next && busy) return;
    onOpenChange(next);
  };

  const handleConfirm = () => {
    if (busy) return;
    if (mode === 'cell') {
      onDeleteCell();
    } else {
      onDeleteSegment();
    }
  };

  return (
    <Dialog.Root open={open} onOpenChange={handleOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.ENTITY_DIALOG} aic-backdrop-in bg-foreground/40 backdrop-blur-[1px]`}
        />
        <Dialog.Content
          className={`fixed left-1/2 top-1/2 ${Z_LAYER.ENTITY_DIALOG} aic-dialog-in w-[400px] max-w-[calc(100vw-2rem)] -translate-x-1/2 -translate-y-1/2 rounded-[2px] border border-border bg-card p-5 shadow-xl focus-visible:outline-none`}
        >
          <div className="flex items-center gap-2">
            <span className="h-3.5 w-1 shrink-0 bg-destructive" aria-hidden />
            <Dialog.Title className="text-sm font-semibold tracking-tight text-foreground">
              删除{label}
            </Dialog.Title>
            <span className="font-mono text-2xs uppercase tracking-widest text-muted-foreground">
              DELETE PATH
            </span>
          </div>

          <Dialog.Description className="mt-2.5 text-xs text-muted-foreground">
            固态在途退回总仓，液/气态清空。
          </Dialog.Description>

          <div
            role="radiogroup"
            aria-label="删除范围"
            className="mt-3.5 space-y-2"
          >
            <button
              type="button"
              role="radio"
              aria-checked={mode === 'cell'}
              disabled={busy}
              onClick={() => setMode('cell')}
              className={cn(
                'relative flex w-full cursor-pointer items-center gap-3 rounded-[2px] border px-3 py-2.5 text-left transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60',
                mode === 'cell'
                  ? 'border-foreground bg-accent/60'
                  : 'border-border bg-background/50 hover:border-foreground/45 hover:bg-accent/30',
              )}
            >
              {mode === 'cell' && (
                <span
                  aria-hidden
                  className="absolute inset-y-0 left-0 w-[2px] bg-signal"
                />
              )}
              <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[2px] border border-border bg-card text-foreground">
                <Scissors className="h-3.5 w-3.5" />
              </span>
              <span className="min-w-0 flex-1">
                <span className="flex items-center justify-between gap-2 text-xs font-semibold text-foreground">
                  <span>删除这一格</span>
                  <span className="font-mono text-3xs font-normal text-muted-foreground">
                    ({cell[0]}, {cell[1]})
                  </span>
                </span>
                <span className="mt-0.5 block text-2xs text-muted-foreground">
                  仅移除选中单格，中段自动拆开。
                </span>
              </span>
            </button>

            <button
              type="button"
              role="radio"
              aria-checked={mode === 'segment'}
              disabled={busy}
              onClick={() => setMode('segment')}
              className={cn(
                'relative flex w-full cursor-pointer items-center gap-3 rounded-[2px] border px-3 py-2.5 text-left transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60',
                mode === 'segment'
                  ? 'border-destructive bg-destructive/10'
                  : 'border-border bg-background/50 hover:border-destructive/50 hover:bg-destructive/5',
              )}
            >
              {mode === 'segment' && (
                <span
                  aria-hidden
                  className="absolute inset-y-0 left-0 w-[2px] bg-destructive"
                />
              )}
              <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[2px] border border-destructive/35 bg-card text-destructive">
                <Trash2 className="h-3.5 w-3.5" />
              </span>
              <span className="min-w-0 flex-1">
                <span className="flex items-center justify-between gap-2 text-xs font-semibold text-destructive">
                  <span>删除整段</span>
                  <span className="font-mono text-3xs font-normal text-destructive/80">
                    共 {totalCells} 格
                  </span>
                </span>
                <span className="mt-0.5 block text-2xs text-muted-foreground">
                  移除整条连续路径，不跨节点。
                </span>
              </span>
            </button>
          </div>

          <div className="mt-5 flex items-center justify-end gap-2">
            <Button
              size="default"
              variant="outline"
              disabled={busy}
              onClick={() => handleOpenChange(false)}
            >
              取消
            </Button>
            <Button
              size="default"
              variant="default"
              disabled={busy}
              className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
              onClick={handleConfirm}
            >
              <Trash2 className="h-3.5 w-3.5" />
              <span>{busy ? '正在删除...' : '确认删除'}</span>
            </Button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
