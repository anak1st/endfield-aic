/**
 * 统一建筑图标组件：有图时渲染 `.webp` 图标，缺失或加载失败时显示工程占位符，避免裂图。
 */

import { Box } from 'lucide-react';
import { useEffect, useState } from 'react';
import { buildingIconUrl, hasBuildingUiIcon } from '@/domain/view/catalogDisplay';
import { cn } from '@/ui/cn';

interface BuildingIconProps {
  buildingId: string;
  alt?: string;
  className?: string;
  /** 占位图标的尺寸类名。 */
  fallbackIconClassName?: string;
}

export function BuildingIcon({
  buildingId,
  alt = '',
  className,
  fallbackIconClassName = 'h-4 w-4',
}: BuildingIconProps) {
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setFailed(false);
  }, [buildingId]);

  if (!hasBuildingUiIcon(buildingId) || failed) {
    return (
      <span
        aria-hidden={!alt}
        title={alt || undefined}
        className={cn(
          'inline-flex shrink-0 items-center justify-center text-muted-foreground/70',
          className,
        )}
      >
        <Box className={fallbackIconClassName} />
      </span>
    );
  }

  return (
    <img
      src={buildingIconUrl(buildingId)}
      alt={alt}
      loading="lazy"
      decoding="async"
      onError={() => setFailed(true)}
      className={cn('object-contain', className)}
    />
  );
}
