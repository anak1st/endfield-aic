/**
 * 2D 结构图实时快照展示组件（供图鉴卡片与右侧检视抽屉共用）。
 */

import { useEffect, useState } from 'react';
import type { BuildingDef } from '@/domain/model/catalog';
import {
  getCachedBuildingVectorPreview,
  renderBuildingVectorPreview,
} from '@/engine/preview';

interface VectorPreviewImageProps {
  building: BuildingDef;
  className?: string;
}

export function VectorPreviewImage({
  building,
  className,
}: VectorPreviewImageProps) {
  const [src, setSrc] = useState<string | null>(() =>
    getCachedBuildingVectorPreview(building.id),
  );
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const cached = getCachedBuildingVectorPreview(building.id);
    if (cached) {
      setSrc(cached);
      setFailed(false);
      return;
    }

    let cancelled = false;
    setSrc(null);
    setFailed(false);
    renderBuildingVectorPreview(building)
      .then((url) => {
        if (!cancelled) setSrc(url);
      })
      .catch(() => {
        if (!cancelled) setFailed(true);
      });
    return () => {
      cancelled = true;
    };
  }, [building]);

  if (failed) {
    return (
      <div className="flex h-full w-full items-center justify-center p-1 text-center font-mono text-3xs text-muted-foreground">
        结构图渲染失败
      </div>
    );
  }

  if (!src) {
    return (
      <div className="flex h-full w-full items-center justify-center p-1 text-center font-mono text-3xs text-muted-foreground">
        ...
      </div>
    );
  }

  return (
    <img
      src={src}
      alt={`${building.name} 结构图`}
      draggable={false}
      className={className}
    />
  );
}
