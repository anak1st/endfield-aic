/**
 * 同格多对象选择弹窗：一个格子同时命中高架层与地面层多个可见对象时，让玩家明确选择目标。
 */

import { Dialog } from 'radix-ui';
import { Boxes, GitBranch, Route, X } from 'lucide-react';
import type { ReactNode } from 'react';
import {
  isPipeControlledBuilding,
  type ResolvedBaseLayout,
} from '@/domain/layout/geometry';
import { formationBuildingTitle } from '@/domain/production/formations';
import type { SelectionRef } from '@/domain/model/viewport';
import { Button } from '@/ui/Button';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Z_LAYER } from '@/ui/layers';

interface SelectionPickerDialogProps {
  /** 当前布局，用于解析候选对象的名称与图标。 */
  layout: ResolvedBaseLayout;
  /** 同一格的候选对象；超过一个时展示弹窗。 */
  candidates: SelectionRef[] | null;
  onOpenChange: (open: boolean) => void;
  onSelect: (selection: SelectionRef) => void;
}

interface CandidateMeta {
  title: string;
  id: string;
  layerLabel: string;
  icon: ReactNode;
}

function resolveCandidateMeta(
  layout: ResolvedBaseLayout,
  selection: SelectionRef,
): CandidateMeta | null {
  if (selection.type === 'building') {
    const b = layout.buildings[selection.index];
    if (!b) return null;
    return {
      title: b.def.name,
      id: b.def.id,
      layerLabel: b.isPipeLayer
        ? '高架层'
        : isPipeControlledBuilding(b.def)
          ? '管道层'
          : '地面层',
      icon: (
        <BuildingIcon
          buildingId={b.def.id}
          alt={b.def.name}
          className="h-full w-full"
          fallbackIconClassName="h-4 w-4"
        />
      ),
    };
  }
  if (selection.type === 'belt') {
    if (!layout.belts[selection.index]) return null;
    return {
      title: '地面传送带',
      id: 'belt',
      layerLabel: '地面层',
      icon: <Route className="h-4 w-4 text-muted-foreground" />,
    };
  }
  if (selection.type === 'formation') {
    const formation = layout.formations[selection.index];
    if (!formation) return null;
    return {
      title: formationBuildingTitle(
        formation.theoreticalKind,
        formation.theoreticalLayers,
      ),
      id: 'formation',
      layerLabel: '阵列虚拟设备',
      icon: <Boxes className="h-4 w-4 text-muted-foreground" />,
    };
  }
  if (!layout.pipes[selection.index]) return null;
  return {
    title: '高架管道',
    id: 'pipe',
    layerLabel: '高架层',
    icon: <GitBranch className="h-4 w-4 text-muted-foreground" />,
  };
}

export function SelectionPickerDialog({
  layout,
  candidates,
  onOpenChange,
  onSelect,
}: SelectionPickerDialogProps) {
  const list = candidates ?? [];
  const open = list.length > 1;

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay
          className={`fixed inset-0 ${Z_LAYER.GAME_DIALOG} aic-backdrop-in bg-foreground/15 backdrop-blur-[0.5px]`}
        />
        <Dialog.Content
          aria-describedby={undefined}
          className={`fixed left-1/2 top-1/2 ${Z_LAYER.GAME_DIALOG} aic-dialog-in w-[min(300px,calc(100vw-2rem))] -translate-x-1/2 -translate-y-1/2 rounded-[2px] border border-border bg-card p-3 shadow-xl focus-visible:outline-none`}
        >
          <div className="mb-2 flex items-center justify-between gap-2">
            <Dialog.Title className="text-sm font-semibold text-foreground">
              选择设备
            </Dialog.Title>
            <Button
              size="icon-sm"
              variant="ghost"
              aria-label="关闭选择"
              onClick={() => onOpenChange(false)}
            >
              <X className="h-3.5 w-3.5" />
            </Button>
          </div>
          <div className="space-y-1">
            {list.map((ref) => {
              const meta = resolveCandidateMeta(layout, ref);
              if (!meta) return null;
              return (
                <button
                  key={`${ref.type}:${ref.index}`}
                  type="button"
                  onClick={() => onSelect(ref)}
                  className="flex w-full items-center gap-2.5 rounded-[2px] border border-border bg-background/40 px-2 py-2 text-left transition-colors hover:border-foreground/40 hover:bg-accent cursor-pointer"
                >
                  <span className="flex h-8 w-8 shrink-0 items-center justify-center border border-border bg-muted/40 p-0.5">
                    {meta.icon}
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-xs font-semibold text-foreground">
                      {meta.title}
                    </span>
                    <span className="font-mono mt-0.5 block truncate text-3xs text-muted-foreground">
                      {meta.id}
                    </span>
                  </span>
                  <span className="shrink-0 font-mono text-3xs text-muted-foreground">
                    {meta.layerLabel}
                  </span>
                </button>
              );
            })}
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
