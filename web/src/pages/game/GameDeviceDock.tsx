/**
 * 底部居中的设备快捷栏占位。
 *
 * 当前仅验证展开 / 收起后的空间预留与主舞台布局，尚未接入实际设备栏目；
 * 收起态只在底部保留入口，展开态把收起按钮并入设备列表顶部的标题行，不再单独悬浮在列表下方。
 */

import { Boxes, ChevronUp, X } from 'lucide-react';
import { useState } from 'react';

/** 展开面板预留的槽位数量（视觉占位，无业务数据）。 */
const RESERVED_SLOT_COUNT = 6;

export function GameDeviceDock() {
  const [expanded, setExpanded] = useState(false);

  if (expanded) {
    return (
      <div className="w-full border border-border bg-card/95 shadow-md backdrop-blur-xs">
        <div className="flex h-8 items-center justify-between gap-2 border-b border-border bg-muted/25 pr-1 pl-3">
          <div className="flex items-center gap-1.5 text-xs font-semibold text-foreground">
            <Boxes className="h-3.5 w-3.5 text-muted-foreground" />
            <span>设备栏</span>
          </div>
          <button
            type="button"
            aria-label="收起设备栏"
            title="收起设备栏"
            onClick={() => setExpanded(false)}
            className="flex h-6 w-6 cursor-pointer items-center justify-center text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
        <div className="grid grid-cols-6 gap-1.5 p-2.5">
          {Array.from({ length: RESERVED_SLOT_COUNT }, (_, index) => (
            <div
              key={index}
              className="flex h-10 items-center justify-center border border-dashed border-border bg-background/60 font-mono text-3xs text-muted-foreground/60"
            >
              {String(index + 1).padStart(2, '0')}
            </div>
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="flex w-full justify-center">
      <button
        type="button"
        aria-expanded={false}
        title="展开设备栏"
        onClick={() => setExpanded(true)}
        className="group flex h-7 cursor-pointer items-center gap-1.5 rounded-[2px] border border-border bg-card/95 px-2.5 text-xs font-medium text-foreground shadow-sm backdrop-blur-xs transition-colors hover:border-foreground/60 hover:bg-card"
      >
        <Boxes className="h-3.5 w-3.5 text-muted-foreground transition-colors group-hover:text-foreground" />
        <span>设备栏</span>
        <ChevronUp className="h-3.5 w-3.5 text-muted-foreground" />
      </button>
    </div>
  );
}
