/**
 * 画布原生指针与滚轮交互控制器：拖拽平移、以指针为锚点缩放、悬停命中、
 * 单选/多选分发、建筑幽灵落位单击以及长按已有建筑进入移动编辑态。
 */

import { checkPathCell, planOrthogonalPath } from '@/domain/layout/pathPlanner';
import {
  centeredPlacementPos,
  checkBuildingPlacement,
} from '@/domain/layout/placementCheck';
import type { BaseViewportProps } from '@/engine/types';
import {
  type Camera,
  MAX_SCALE,
  MIN_SCALE,
  panCamera,
  screenToGrid,
  zoomCameraAt,
} from './camera';
import { buildHoverInfo, hitTestCandidates, hitTestCell } from './interaction';

/** 长按已有建筑触发移动/旋转编辑态的按住时长（毫秒）。 */
const LONG_PRESS_MS = 380;

/** 当前是否处于特殊画布模式（放置/移动建筑、铺设路径等）：此类模式下禁用鼠标拖拽平移画面。 */
function isSpecialViewportMode(props: BaseViewportProps): boolean {
  return Boolean(props.buildingGhost || props.pathGhost);
}

export interface ViewportInputHooks {
  /** 返回当前最新的视口 props。 */
  getProps: () => BaseViewportProps;
  /** 当前是否处于动画锁定态（如旋转过渡中）。 */
  isLocked: () => boolean;
  /** 读取当前相机态。 */
  readCamera: () => Camera;
  /** 写入并应用新的相机态。 */
  applyCamera: (camera: Camera, notifyZoom: boolean) => void;
  /** 取消正在进行的相机补间。 */
  cancelCameraTween: () => void;
  /** 标记用户已手动移动/缩放相机。 */
  markUserMovedCamera: () => void;
  /** 读取当前悬停格坐标。 */
  getHoverCell: () => [number, number] | null;
  /** 更新悬停格坐标并刷新悬停描边或建造预览。 */
  setHoverCell: (cell: [number, number] | null) => void;
}

/** 绑定宿主 DOM 元素的全部指针与滚轮事件，返回解绑函数。 */
export function attachViewportInput(
  host: HTMLElement,
  hooks: ViewportInputHooks,
): () => void {
  let dragging = false;
  let moved = false;
  let startX = 0;
  let startY = 0;
  let dragStartCamera: Camera | null = null;
  let activePointerId: number | null = null;
  let longPressTimer: number | null = null;

  const cancelLongPress = () => {
    if (longPressTimer !== null) {
      window.clearTimeout(longPressTimer);
      longPressTimer = null;
    }
  };

  const clearHover = () => {
    if (hooks.getHoverCell() !== null) {
      hooks.setHoverCell(null);
      hooks.getProps().onHover?.(null);
    }
  };

  const onPointerDown = (e: PointerEvent) => {
    if (hooks.isLocked()) return;
    if (e.button !== 0 && e.button !== 1) return;
    cancelLongPress();
    const props = hooks.getProps();
    const specialMode = isSpecialViewportMode(props);
    if (specialMode && e.button !== 0) return;

    dragging = true;
    moved = false;
    startX = e.clientX;
    startY = e.clientY;
    // 特殊模式（放置、移动、铺设等）禁止鼠标拖拽平移画布，避免误拖画面。
    dragStartCamera = specialMode ? null : hooks.readCamera();
    activePointerId = e.pointerId;
    host.setPointerCapture(e.pointerId);

    // 仅在普通浏览态左键按住建筑时启动长按移动编辑态检测
    if (e.button === 0 && !specialMode && props.onLongPressBuilding) {
      const cell = screenToGrid(
        e.clientX,
        e.clientY,
        host.getBoundingClientRect(),
        hooks.readCamera(),
        props.layout,
      );
      if (cell) {
        const hit = hitTestCell(
          props.layout,
          props.layers,
          cell[0],
          cell[1],
          false,
        );
        if (hit?.type === 'building') {
          const buildingIndex = hit.index;
          const capturedId = e.pointerId;
          longPressTimer = window.setTimeout(() => {
            longPressTimer = null;
            if (!dragging || moved || hooks.isLocked()) return;
            dragging = false;
            dragStartCamera = null;
            activePointerId = null;
            if (host.hasPointerCapture(capturedId)) {
              host.releasePointerCapture(capturedId);
            }
            hooks.setHoverCell(cell);
            hooks.getProps().onLongPressBuilding?.(buildingIndex, cell);
          }, LONG_PRESS_MS);
        }
      }
    }
  };

  const onPointerMove = (e: PointerEvent) => {
    if (hooks.isLocked()) return;

    if (dragging && dragStartCamera) {
      const dx = e.clientX - startX;
      const dy = e.clientY - startY;
      if (Math.abs(dx) > 3 || Math.abs(dy) > 3) {
        moved = true;
        cancelLongPress();
        hooks.markUserMovedCamera();
      }
      if (moved) {
        hooks.cancelCameraTween();
        hooks.applyCamera(panCamera(dragStartCamera, dx, dy), false);
      }
      return;
    }

    const props = hooks.getProps();
    const cell = screenToGrid(
      e.clientX,
      e.clientY,
      host.getBoundingClientRect(),
      hooks.readCamera(),
      props.layout,
    );
    const prev = hooks.getHoverCell();
    if (
      (cell === null && prev === null) ||
      (cell !== null &&
        prev !== null &&
        cell[0] === prev[0] &&
        cell[1] === prev[1])
    ) {
      return;
    }
    hooks.setHoverCell(cell);
    props.onHover?.(cell ? buildHoverInfo(props.layout, cell[0], cell[1]) : null);
  };

  const onPointerUp = (e: PointerEvent) => {
    cancelLongPress();
    if (!dragging) return;
    dragging = false;
    dragStartCamera = null;
    activePointerId = null;
    if (host.hasPointerCapture(e.pointerId)) {
      host.releasePointerCapture(e.pointerId);
    }
    if (moved || hooks.isLocked() || e.button !== 0) return;

    const props = hooks.getProps();
    const cell = screenToGrid(
      e.clientX,
      e.clientY,
      host.getBoundingClientRect(),
      hooks.readCamera(),
      props.layout,
    );

    // 建造或移动编辑态下，左键单击提交当前幽灵落位
    if (props.buildingGhost) {
      if (!cell) return;
      hooks.setHoverCell(cell);
      const ghost = props.buildingGhost;
      const pos = centeredPlacementPos(ghost.def, ghost.rot, cell);
      const check = checkBuildingPlacement({
        layout: props.layout,
        region: ghost.region,
        regionFactories: ghost.regionFactories,
        def: ghost.def,
        pos,
        rot: ghost.rot,
        ignoreBuildingIndex: ghost.movingIndex,
      });
      props.onCommitBuildingGhost?.(pos, check);
      return;
    }

    // 传送带/管道两步铺设态下，左键单击锚定起点或提交整段路径
    if (props.pathGhost) {
      if (!cell) return;
      hooks.setHoverCell(cell);
      const ghost = props.pathGhost;
      const startCheck = checkPathCell(props.layout, ghost.channel, cell);
      if (!ghost.start) {
        props.onCommitPathStep?.(cell, null, startCheck);
      } else {
        const planned = planOrthogonalPath({
          layout: props.layout,
          channel: ghost.channel,
          start: ghost.start,
          end: cell,
          bend: ghost.bend,
          singleCellOut: ghost.singleCellOut,
        });
        props.onCommitPathStep?.(cell, planned, startCheck);
      }
      return;
    }

    const includeFormation = props.enableFormationSelection !== false;
    if (cell) {
      const candidates = hitTestCandidates(
        props.layout,
        props.layers,
        cell[0],
        cell[1],
        includeFormation,
      );
      if (candidates.length > 1 && props.onSelectCandidates) {
        props.onSelectCandidates(candidates, cell);
        return;
      }
    }
    props.onSelect(
      cell
        ? hitTestCell(
            props.layout,
            props.layers,
            cell[0],
            cell[1],
            includeFormation,
          )
        : null,
    );
  };

  // 指针捕获可能被系统中断而不产生 pointerup；中断时清理拖动状态、长按定时器与悬停高亮。
  const interruptDrag = () => {
    cancelLongPress();
    if (!dragging) return;
    dragging = false;
    dragStartCamera = null;
    activePointerId = null;
    clearHover();
  };

  const onWheel = (e: WheelEvent) => {
    if (hooks.isLocked()) return;
    cancelLongPress();
    if (dragging && activePointerId !== null) {
      dragging = false;
      dragStartCamera = null;
      if (host.hasPointerCapture(activePointerId)) {
        host.releasePointerCapture(activePointerId);
      }
      activePointerId = null;
    }
    e.preventDefault();
    const rect = host.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const current = hooks.readCamera();

    let dy = e.deltaY;
    if (e.deltaMode === 1) dy *= 16;
    else if (e.deltaMode === 2) dy *= 100;
    dy = Math.max(-100, Math.min(100, dy));
    const sensitivity = e.ctrlKey ? 0.0075 : 0.0016;
    const nextScale = Math.max(
      MIN_SCALE,
      Math.min(MAX_SCALE, current.scale * Math.exp(-dy * sensitivity)),
    );
    if (Math.abs(nextScale - current.scale) < 1e-5) return;

    hooks.cancelCameraTween();
    hooks.applyCamera(
      zoomCameraAt(
        current,
        e.clientX - rect.left,
        e.clientY - rect.top,
        rect.width,
        rect.height,
        nextScale,
      ),
      false,
    );
    hooks.markUserMovedCamera();
    hooks.getProps().onZoomChange?.(Math.round(nextScale * 100));
  };

  host.addEventListener('pointerdown', onPointerDown);
  host.addEventListener('pointermove', onPointerMove);
  host.addEventListener('pointerup', onPointerUp);
  host.addEventListener('pointerleave', clearHover);
  host.addEventListener('pointercancel', interruptDrag);
  host.addEventListener('lostpointercapture', interruptDrag);
  host.addEventListener('wheel', onWheel, { passive: false });

  return () => {
    cancelLongPress();
    host.removeEventListener('pointerdown', onPointerDown);
    host.removeEventListener('pointermove', onPointerMove);
    host.removeEventListener('pointerup', onPointerUp);
    host.removeEventListener('pointerleave', clearHover);
    host.removeEventListener('pointercancel', interruptDrag);
    host.removeEventListener('lostpointercapture', interruptDrag);
    host.removeEventListener('wheel', onWheel);
  };
}
