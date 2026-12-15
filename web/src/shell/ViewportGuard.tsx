/**
 * 最小可用视口守卫：窗口低于可用阈值时暂停交互并提示扩大窗口，防止工业网格与侧栏被压碎。
 */

import { Maximize2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Z_LAYER } from '@/ui/layers';

/** 浏览器端最小可用视口阈值（桌面 Tauri 端窗口同样设为 1280×720 下限）。 */
const MIN_WIDTH = 1280;
const MIN_HEIGHT = 720;

function readViewport() {
  return { width: window.innerWidth, height: window.innerHeight };
}

export function ViewportGuard() {
  const [size, setSize] = useState(readViewport);

  useEffect(() => {
    const onResize = () => setSize(readViewport());
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  if (size.width >= MIN_WIDTH && size.height >= MIN_HEIGHT) return null;

  return (
    <div
      role="alert"
      className={`fixed inset-0 ${Z_LAYER.VIEWPORT_GUARD} flex items-center justify-center bg-background/95 p-6 backdrop-blur-sm`}
    >
      <div className="w-full max-w-sm border border-border bg-card p-6 text-center">
        <div className="mx-auto flex h-10 w-10 items-center justify-center border border-border bg-background text-foreground">
          <Maximize2 className="h-4 w-4" />
        </div>
        <h2 className="mt-3 text-sm font-semibold text-foreground">
          请扩大窗口尺寸
        </h2>
        <p className="mt-1.5 text-xs text-muted-foreground">
          工业蓝图视口与常驻检视侧栏需要至少 {MIN_WIDTH} × {MIN_HEIGHT} 的可用空间。
        </p>
        <div className="mt-4 inline-flex items-center gap-2 border border-border bg-muted/60 px-3 py-1 font-mono text-2xs text-foreground">
          <span>
            当前 {size.width} × {size.height}
          </span>
        </div>
      </div>
    </div>
  );
}
