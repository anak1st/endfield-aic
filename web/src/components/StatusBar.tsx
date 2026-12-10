/**
 * 底部极细工程状态条：坐标读数、悬停格简报、当前视口模式与缩放倍率。
 * 左侧结构天然预留后续 2Hz 离散模拟的播放/暂停/倍速与 Tick 计数器挂载位。
 */

import { useWorkspaceStore } from '@/store/workspaceStore';

export function StatusBar() {
  const hover = useWorkspaceStore((s) => s.hover);
  const layout = useWorkspaceStore((s) => s.activeLayout);
  const zoomPercent = useWorkspaceStore((s) => s.zoomPercent);

  let hoverSummary = '移动指针检视网格 · 滚轮缩放 · 拖拽平移 · 单击选中追踪链路';
  if (hover && layout) {
    const parts: string[] = [];
    if (hover.buildingIndex !== null) {
      const b = layout.buildings[hover.buildingIndex];
      if (b) parts.push(`${b.def.name} (${b.rot}°)`);
    }
    if (hover.beltIndex !== null) {
      parts.push(`传送带 #${hover.beltIndex}`);
    }
    if (hover.pipeIndex !== null) {
      parts.push(`高架管道 #${hover.pipeIndex}`);
    }
    hoverSummary = parts.length > 0 ? parts.join(' / ') : '空地网格';
  }

  return (
    <footer className="flex h-7 shrink-0 items-center justify-between border-t border-border bg-card px-3 text-[11px] text-muted-foreground">
      <div className="flex min-w-0 items-center gap-3">
        <span className="font-mono-tech shrink-0 font-medium text-foreground">
          {hover
            ? `X:${String(hover.x).padStart(2, '0')} Y:${String(hover.y).padStart(2, '0')}`
            : 'X:-- Y:--'}
        </span>
        <span className="truncate">{hoverSummary}</span>
      </div>

      <div className="flex shrink-0 items-center gap-3 font-mono-tech">
        <span className="text-[10px] uppercase tracking-wider">
          STATIC INSPECT · PIXI 2D
        </span>
        <span className="font-medium text-foreground">{zoomPercent}%</span>
      </div>
    </footer>
  );
}
