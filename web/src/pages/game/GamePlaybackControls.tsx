/**
 * 实时仿真播放控制组：暂停 / 继续、倍速与单步推进。
 *
 * 默认悬浮在主舞台顶部右侧；设备侧栏展开时嵌入侧栏顶栏，因此只由位置决定外观。
 */

import { Pause, Play, SkipForward } from 'lucide-react';
import { useGameStore } from '@/store/gameStore';
import { Button } from '@/ui/Button';
import { ControlGroup } from '@/ui/ControlGroup';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/ui/Tooltip';
import { cn } from '@/ui/cn';

const SPEED_OPTIONS: readonly (1 | 2 | 4)[] = [1, 2, 4];

interface GamePlaybackControlsProps {
  /** 传入时可覆盖外层阴影等样式。 */
  className?: string;
}

export function GamePlaybackControls({
  className,
}: GamePlaybackControlsProps = {}) {
  const paused = useGameStore((s) => s.paused);
  const speed = useGameStore((s) => s.speed);
  const setPlayback = useGameStore((s) => s.setPlayback);
  const stepTicks = useGameStore((s) => s.stepTicks);

  return (
    <ControlGroup
      className={cn('h-7 rounded-[2px] shadow-sm backdrop-blur-xs', className)}
    >
      <div className="flex h-7 items-center gap-1.5 border border-border bg-card/95 px-2">
        {/* 暂停 / 继续 */}
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              size="icon-xs"
              variant={paused ? 'default' : 'ghost'}
              aria-label={paused ? '继续' : '暂停'}
              onClick={() => void setPlayback(!paused)}
            >
              {paused ? (
                <Play className="h-3 w-3" />
              ) : (
                <Pause className="h-3 w-3" />
              )}
            </Button>
          </TooltipTrigger>
          <TooltipContent>
            {paused ? '继续 (Space)' : '暂停 (Space)'}
          </TooltipContent>
        </Tooltip>

        {/* 1x / 2x / 4x 倍速 */}
        <div className="flex items-center gap-0.5">
          {SPEED_OPTIONS.map((opt) => (
            <button
              key={opt}
              type="button"
              aria-pressed={!paused && speed === opt}
              onClick={() => void setPlayback(false, opt)}
              className={cn(
                'h-5 rounded-[2px] px-1.5 font-mono text-3xs font-semibold transition-colors cursor-pointer',
                !paused && speed === opt
                  ? 'bg-signal text-foreground ring-1 ring-foreground/20'
                  : 'text-muted-foreground hover:bg-muted hover:text-foreground',
              )}
            >
              {opt}x
            </button>
          ))}
        </div>

        {/* 单步 +1 拍 */}
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              size="icon-xs"
              variant="ghost"
              aria-label="单步推进"
              onClick={() => void stepTicks(1)}
            >
              <SkipForward className="h-3 w-3" />
            </Button>
          </TooltipTrigger>
          <TooltipContent>单步推进 0.5 秒</TooltipContent>
        </Tooltip>
      </div>
    </ControlGroup>
  );
}
