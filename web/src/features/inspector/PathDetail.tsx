/**
 * 选中地面传送带段或高架管道段时的右侧详情子视图。
 */

import { ArrowDownLeft, ArrowUpRight, X } from 'lucide-react';
import {
  BELT_CAPACITY_PER_MIN,
  PIPE_CAPACITY_PER_MIN,
} from '@/domain/catalog/data';
import type { ResolvedBaseLayout, ResolvedPath } from '@/domain/layout/geometry';
import { directionZh } from '@/domain/view/palette';
import type { PathConnectionInfo } from '@/domain/layout/topology';
import type { SelectionRef } from '@/domain/model/viewport';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { ScrollArea } from '@/ui/ScrollArea';
import { describeSelectionRef } from './Shared';

interface PathDetailProps {
  /** 嵌入游戏侧栏时隐藏自带头部与关闭按钮。 */
  hideHeader?: boolean;
  isPipe: boolean;
  segment: ResolvedPath;
  link: PathConnectionInfo | undefined;
  layout: ResolvedBaseLayout;
  onClose: () => void;
  onJumpTo: (ref: SelectionRef) => void;
}

export function PathDetail({
  hideHeader = false,
  isPipe,
  segment: seg,
  link,
  layout,
  onClose,
  onJumpTo,
}: PathDetailProps) {
  const first = seg.cells[0];
  const last = seg.cells[seg.cells.length - 1];

  const entries: KVEntry[] = [
    { label: '展开格数', value: `${seg.cells.length} 格`, mono: true },
    ...(first
      ? [
          {
            label: '起点 / 来料面',
            value: `(${first.x},${first.y}) ${directionZh(seg.segment.in)}`,
            mono: true,
          },
        ]
      : []),
    ...(last
      ? [
          {
            label: '终点 / 出料面',
            value: `(${last.x},${last.y}) ${directionZh(seg.segment.out)}`,
            mono: true,
          },
        ]
      : []),
    {
      label: '上游连接',
      value: link?.upstream
        ? describeSelectionRef(layout, link.upstream)
        : '未接通（悬空）',
    },
    {
      label: '下游连接',
      value: link?.downstream
        ? describeSelectionRef(layout, link.downstream)
        : '未接通（悬空）',
    },
  ];

  return (
    <div className="flex h-full w-full flex-col">
      {!hideHeader && (
      <div className="border-b border-border px-3 py-2">
        <div className="flex items-start justify-between gap-2">
          <div>
            <h2 className="text-sm font-semibold text-foreground">
              {isPipe ? '高架管道段' : '地面传送带段'} #{seg.index}
            </h2>
            <p className="font-mono mt-0.5 text-2xs text-muted-foreground">
              {isPipe
                ? `${PIPE_CAPACITY_PER_MIN} / min`
                : `${BELT_CAPACITY_PER_MIN} / min`}
            </p>
          </div>
          <Button
            size="icon-sm"
            variant="ghost"
            title="取消选中 (ESC)"
            aria-label="取消选中"
            onClick={onClose}
          >
            <X className="h-3.5 w-3.5" />
          </Button>
        </div>
      </div>
      )}

      <ScrollArea className="min-h-0 flex-1">
        <div className="space-y-4 p-3">
          <span className="font-mono block text-3xs font-semibold uppercase tracking-wider text-muted-foreground">
            PATH // 路径几何与对接
          </span>

          <KVGrid entries={entries} />

          <div className="flex gap-2">
            {link?.upstream && (
              <Button
                size="sm"
                variant="outline"
                className="flex-1"
                onClick={() => onJumpTo(link.upstream!)}
              >
                <ArrowDownLeft className="h-3 w-3" />
                <span>跳至上游</span>
              </Button>
            )}
            {link?.downstream && (
              <Button
                size="sm"
                variant="outline"
                className="flex-1"
                onClick={() => onJumpTo(link.downstream!)}
              >
                <ArrowUpRight className="h-3 w-3" />
                <span>跳至下游</span>
              </Button>
            )}
          </div>
        </div>
      </ScrollArea>
    </div>
  );
}
