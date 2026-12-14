/**
 * 素材图鉴通用图像展示组件（透明棋盘格底纹 + 缺失优雅降级）。
 */

import { useEffect, useState } from 'react';

/** 轻量棋盘格底纹样式，便于看清 PNG/WebP 透明通道边缘。 */
export const CHECKER_BG_STYLE = {
  backgroundImage:
    'linear-gradient(45deg, #e5e7eb 25%, transparent 25%), linear-gradient(-45deg, #e5e7eb 25%, transparent 25%), linear-gradient(45deg, transparent 75%, #e5e7eb 75%), linear-gradient(-45deg, transparent 75%, #e5e7eb 75%)',
  backgroundSize: '12px 12px',
  backgroundPosition: '0 0, 0 6px, 6px -6px, -6px 0px',
  backgroundColor: '#f8fafc',
} as const;

export function AssetImage({
  src,
  alt,
  className,
  fallbackText = '暂无',
}: {
  src: string;
  alt: string;
  className?: string;
  fallbackText?: string;
}) {
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setFailed(false);
  }, [src]);

  if (failed) {
    return (
      <div className="flex h-full w-full items-center justify-center bg-muted/60 font-mono text-3xs text-muted-foreground">
        {fallbackText}
      </div>
    );
  }

  return (
    <img
      src={src}
      alt={alt}
      loading="lazy"
      onError={() => setFailed(true)}
      className={className}
    />
  );
}
