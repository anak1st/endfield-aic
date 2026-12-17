/**
 * 游戏设备侧栏（三段落布局）的悬浮占位。
 *
 * 侧栏整体悬浮在主舞台右侧，不改变画布尺寸与相机位置；
 * 顶栏与蓝图页 `PageHeader` 同高，播放控制嵌在与原顶部右侧完全相同的位置；
 * 中段预留给设备身份、“运行 / 设备”页签，余下区域给后续实时运行信息。
 * 当前仅用于布局验证，点击画布设备展开 / 切换，未接入设备详情数据。
 */

import { Boxes, X } from 'lucide-react';
import type { ResolvedBuilding } from '@/domain/geometry';
import { Button } from '@/ui/Button';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { SidePanel } from '@/ui/SidePanel';
import { Z_LAYER } from '@/ui/layers';
import { GamePlaybackControls } from './GamePlaybackControls';

interface GameDeviceSidebarProps {
  /** 当前选中的设备（只用于占位身份条）。 */
  building: ResolvedBuilding;
  /** 关闭侧栏。 */
  onClose: () => void;
}

export function GameDeviceSidebar({
  building,
  onClose,
}: GameDeviceSidebarProps) {
  return (
    <div
      className={`pointer-events-auto absolute inset-y-0 right-0 ${Z_LAYER.POPOVER} flex shadow-[-10px_0_30px_rgba(20,22,25,0.12)]`}
    >
      <SidePanel contentKey={`game-device:${building.index}`}>
        <div className="flex h-full min-h-0 flex-col">
          {/* 顶段：与蓝图页顶栏同高；播放控制保持原主舞台右上位置，左侧用中文点明用途 */}
          <header className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-border bg-card px-4">
            <span className="truncate text-sm font-semibold leading-none text-foreground">
              播放控制
            </span>
            <GamePlaybackControls className="shadow-none backdrop-blur-none" />
          </header>

          {/* 中段：设备身份与页签；关闭按钮下移到设备名称右侧 */}
          <div className="shrink-0 border-b border-border px-4 pt-4">
            <div className="flex items-start gap-2 pb-3">
              <div className="flex min-w-0 flex-1 items-center gap-3">
                <div className="flex h-10 w-10 shrink-0 items-center justify-center border border-border bg-muted/40 p-0.5">
                  <BuildingIcon
                    buildingId={building.def.id}
                    alt={building.def.name}
                    className="h-full w-full"
                    fallbackIconClassName="h-4 w-4"
                  />
                </div>
                <div className="min-w-0">
                  <div className="truncate text-sm font-semibold leading-tight text-foreground">
                    {building.def.name}
                  </div>
                  <div className="font-mono mt-0.5 truncate text-3xs text-muted-foreground">
                    {building.def.id} · ({building.x}, {building.y})
                  </div>
                </div>
              </div>
              <Button
                size="icon-sm"
                variant="ghost"
                className="shrink-0"
                title="关闭侧栏"
                aria-label="关闭侧栏"
                onClick={onClose}
              >
                <X className="h-3.5 w-3.5" />
              </Button>
            </div>
            <div className="flex items-center gap-5 text-xs">
              <span className="border-b-2 border-foreground pb-2 font-semibold text-foreground">
                运行
              </span>
              <span className="pb-2 text-muted-foreground">设备</span>
            </div>
          </div>

          {/* 余下区域：后续放实时通道、槽位、配方与设备资料 */}
          <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-2 px-5 text-center">
            <span className="flex h-9 w-9 items-center justify-center border border-dashed border-border bg-muted/30 text-muted-foreground">
              <Boxes className="h-4 w-4" />
            </span>
            <p className="text-xs text-muted-foreground">设备侧栏占位</p>
          </div>
        </div>
      </SidePanel>
    </div>
  );
}
