/**
 * 素材图鉴通用图像展示组件（纯净浅冷灰展台底色 + 缺失优雅降级）。
 */

import { useEffect, useState } from 'react';

/** 统一的游戏图鉴展台底色：柔浅冷灰微光，既托住浅色图标又无高频噪点。 */
export const ASSET_STAGE_STYLE = {
  backgroundImage:
    'radial-gradient(circle at 50% 42%, #f9fafb 0%, #ebeff3 100%)',
  backgroundColor: '#eef0f4',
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
