/**
 * 设置菜单：蓝图数据刷新与版本说明。
 */

import { RefreshCw, Settings } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useBlueprintStore } from '@/store/blueprintStore';
import { Button } from '@/ui/Button';
import { Separator } from '@/ui/Separator';

export function SettingsMenu() {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement | null>(null);
  const loadRegions = useBlueprintStore((s) => s.loadRegions);

  useEffect(() => {
    if (!open) return;
    const onPointerDown = (event: PointerEvent) => {
      if (rootRef.current && !rootRef.current.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setOpen(false);
    };
    window.addEventListener('pointerdown', onPointerDown);
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('pointerdown', onPointerDown);
      window.removeEventListener('keydown', onKeyDown);
    };
  }, [open]);

  return (
    <div ref={rootRef} className="relative">
      <Button
        size="icon"
        variant={open ? 'default' : 'outline'}
        title="设置"
        onClick={() => setOpen((value) => !value)}
      >
        <Settings className="h-3.5 w-3.5" />
      </Button>

      {open && (
        <div className="absolute right-0 top-full z-50 mt-1 w-56 rounded-[2px] border border-border bg-popover p-2 shadow-[0_8px_24px_rgba(15,23,42,0.12)]">
          <button
            type="button"
            className="flex w-full items-center gap-2 rounded-[1px] px-2 py-1.5 text-left text-xs text-foreground hover:bg-muted/80 cursor-pointer"
            onClick={() => {
              void loadRegions(true);
              setOpen(false);
            }}
          >
            <RefreshCw className="h-3.5 w-3.5" />
            重新加载蓝图
          </button>
          <Separator className="my-2" />
          <p className="font-mono px-2 pb-1 text-3xs text-muted-foreground">
            ENDFIELD AIC · 本地离线数据
          </p>
        </div>
      )}
    </div>
  );
}
