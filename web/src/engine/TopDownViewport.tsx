/**
 * PixiJS 8 2D 工程俯视画布组件。
 *
 * 专注 PixiJS 生命周期、分层挂载与相机动画编排；
 * 指针与滚轮交互见 `viewportInput.ts`，图层绘制见 `layers/`，相机与坐标换算见 `camera.ts`。
 *
 * 渲染层次：`world`（平移 + 缩放）→ `rotator`（轴心 = 当前视图中心，旋转）→ 各几何图层。
 * 视图旋转只在 90° 整数倍之间切换，过渡期间锁定指针与滚轮操作，终态严格轴对齐；
 * 旋转层内的文字统一反向旋转保持正立，避免 90° / 180° 时出现侧躺或倒立。
 */

import { Application, Container, Graphics, Text } from 'pixi.js';
import { useEffect, useRef, useState } from 'react';
import type { CameraCommand } from '@/domain/model/viewport';
import { CANVAS_PALETTE, cssHex } from '@/domain/view/palette';
import type { BaseViewportProps } from '@/engine/types';
import {
  type Camera,
  fitCamera,
  focusCamera,
  gridToScreen,
  panCamera,
  screenToGrid,
  shortestAngleDelta,
  worldPosition,
} from './camera';
import {
  buildGroundBuildingLayers,
  buildPortsLayer,
} from './layers/buildingLayer';
import {
  buildGhostPreviewLayer,
  buildPathPreviewLayer,
} from './layers/buildPreviewLayer';
import { buildHoverInfo } from './interaction';
import { createDeviceStatusLayer } from './layers/deviceStatusLayer';
import { buildGridLayer, type GridLayerHandle } from './layers/gridLayer';
import {
  buildBeltsLayer,
  buildPipeDevicesLayer,
  buildPipePathsLayer,
} from './layers/logisticsLayer';
import { buildOverlayLayer, drawHoverCell } from './layers/overlayLayer';
import { CELL_SIZE } from './layers/primitives';
import { createSimItemsLayer } from './layers/simItemsLayer';
import {
  buildGasLayer,
  buildPowerLayer,
  buildProjectionLayer,
} from './layers/zoneLayer';
import { createTween, easeOutCubic } from './tween';
import { attachViewportInput } from './viewportInput';

const DEG = Math.PI / 180;

/** 视图旋转过渡时长（毫秒）。 */
const ROTATION_DURATION = 320;

/** 面板收放等尺寸变化后，自动适配相机的去抖等待时长（毫秒）。 */
const RESIZE_FIT_DELAY = 180;

/** WASD 键盘平移画面的屏幕基准速度（像素/秒）。 */
const KEYBOARD_PAN_SPEED_PX_PER_SEC = 560;

function isEditableKeyboardTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLSelectElement ||
    target.isContentEditable
  );
}

/** 是否开启系统级减少动效偏好。 */
function prefersReducedMotion(): boolean {
  return (
    typeof window !== 'undefined' &&
    window.matchMedia('(prefers-reduced-motion: reduce)').matches
  );
}

/** 参与静态重建的图层根容器集合。 */
interface StaticLayerRoots {
  staticRoot: Container;
  passThroughRoot: Container;
  pipeRoot: Container;
  devicesRoot: Container;
  portsRoot: Container;
}

/**
 * 按当前 props 重建底图、地面设备、管道、其余设备与端口诊断层，并返回动态网格控制句柄。
 *
 * 挂载顺序固定为：网格/覆盖域/传送带 → 在途物品 → 只占高度 1、可被管道跨越的地面设备 →
 * 高架管道与悬空管道设备（管道准入口）→ 其余设备（含带支架的管道物流件）→ 设备状态微灯 →
 * 端口诊断 → 选中与悬停覆盖层。
 */
function populateStaticLayers(
  roots: StaticLayerRoots,
  props: BaseViewportProps,
  currentScale: number,
): GridLayerHandle {
  const { staticRoot, passThroughRoot, pipeRoot, devicesRoot, portsRoot } =
    roots;
  for (const root of [
    staticRoot,
    passThroughRoot,
    pipeRoot,
    devicesRoot,
    portsRoot,
  ]) {
    root.removeChildren().forEach((c) => c.destroy({ children: true }));
  }
  const { layout, topology, layers } = props;

  const gridHandle = buildGridLayer(layout);
  gridHandle.updateScale(currentScale);
  staticRoot.addChild(gridHandle.container);
  if (layers.power) {
    staticRoot.addChild(buildPowerLayer(layout));
  }
  if (layers.gas) {
    staticRoot.addChild(buildGasLayer(layout));
  }
  if (layers.formation) {
    staticRoot.addChild(buildProjectionLayer(layout));
  }
  if (layers.ground) {
    staticRoot.addChild(buildBeltsLayer(layout, layers.pipeFocus));
  }
  if (layers.ground || layers.pipe) {
    const groundLayers = buildGroundBuildingLayers(
      layout,
      layers.pipeFocus,
      layers,
    );
    passThroughRoot.addChild(groundLayers.passThrough);
    devicesRoot.addChild(groundLayers.blocking);
  }
  if (layers.pipe) {
    pipeRoot.addChild(buildPipePathsLayer(layout, layers.pipeFocus));
    pipeRoot.addChild(buildPipeDevicesLayer(layout, layers.pipeFocus));
  }
  if (layers.ports) {
    portsRoot.addChild(buildPortsLayer(layout, topology, layers));
  }
  return gridHandle;
}

/** 递归收集容器内的全部文字节点，供视图旋转时统一反向旋转。 */
function collectTexts(container: Container, out: Text[]): void {
  for (const child of container.children) {
    if (child instanceof Text) {
      out.push(child);
      continue;
    }
    if (child instanceof Container) {
      collectTexts(child, out);
    }
  }
}

/** 挂载在画布宿主元素上的只读坐标探针，用于将已知网格坐标映射到客户端点击坐标。 */
export interface ViewportProbe {
  /** 将指定网格中心换算为浏览器视口坐标；画布尚未就绪时返回 null。 */
  gridToClient: (gx: number, gy: number) => { x: number; y: number } | null;
  /** 返回当前布局内全部建筑的网格占位信息。 */
  listBuildings: () => ReadonlyArray<{
    index: number;
    id: string;
    x: number;
    y: number;
    w: number;
    h: number;
  }>;
}

type ViewportHostElement = HTMLDivElement & {
  aicViewportProbe?: ViewportProbe;
};

export function TopDownViewport(props: BaseViewportProps) {
  const {
    layout,
    topology,
    layers,
    selection,
    traceEnabled,
    cameraCommand,
    viewRotation,
    maxFps,
    buildingGhost,
    pathGhost,
  } = props;

  const [initError, setInitError] = useState<string | null>(null);
  const [viewportReady, setViewportReady] = useState(false);
  const hostRef = useRef<ViewportHostElement | null>(null);
  const appRef = useRef<Application | null>(null);
  const worldRef = useRef<Container | null>(null);
  const rotatorRef = useRef<Container | null>(null);
  const staticRootRef = useRef<Container | null>(null);
  const passThroughRootRef = useRef<Container | null>(null);
  const pipeRootRef = useRef<Container | null>(null);
  const devicesRootRef = useRef<Container | null>(null);
  const portsRootRef = useRef<Container | null>(null);
  const gridHandleRef = useRef<GridLayerHandle | null>(null);
  const overlayRootRef = useRef<Container | null>(null);
  const previewRootRef = useRef<Container | null>(null);
  const hoverGraphicsRef = useRef<Graphics | null>(null);
  const hoverCellRef = useRef<[number, number] | null>(null);
  const lastPointerClientRef = useRef<{ x: number; y: number } | null>(null);
  const lastGhostKeyRef = useRef<string | null>(null);
  const lastPathKeyRef = useRef<string | null>(null);
  const userMovedCameraRef = useRef(false);
  const animatingRef = useRef(false);
  const uprightTextsRef = useRef<Text[]>([]);
  const resizeFitTimerRef = useRef<number | null>(null);
  const tweenRef = useRef(createTween());
  const cameraTweenRef = useRef(createTween());
  const cameraRef = useRef<Camera | null>(null);
  /** 旋转过渡期间收到的相机指令，过渡结束后补执行。 */
  const pendingCameraRef = useRef<CameraCommand | null>(null);

  const propsRef = useRef(props);
  propsRef.current = props;

  /** 读取当前相机状态；尚未初始化时回退到基地中心与当前视图角度。 */
  const readCamera = (): Camera => {
    if (cameraRef.current) return cameraRef.current;
    return {
      centerX: (layout.width * CELL_SIZE) / 2,
      centerY: (layout.height * CELL_SIZE) / 2,
      scale: 1,
      rotation: viewRotation,
    };
  };

  /** 刷新文字集合：静态图层重建后调用。 */
  const refreshUprightTexts = () => {
    if (!staticRootRef.current) return;
    const texts: Text[] = [];
    for (const root of [
      staticRootRef.current,
      passThroughRootRef.current,
      devicesRootRef.current,
    ]) {
      if (root) collectTexts(root, texts);
    }
    uprightTextsRef.current = texts;
    const rotator = rotatorRef.current;
    if (rotator) {
      for (const text of texts) text.rotation = -rotator.rotation;
    }
  };

  /** 将相机状态应用到渲染容器，并同步网格线宽补偿、文字正立与缩放读数。 */
  const applyCamera = (camera: Camera, notifyZoom = true) => {
    const host = hostRef.current;
    const world = worldRef.current;
    const rotator = rotatorRef.current;
    if (!host || !world || !rotator) return;
    const rect = host.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    cameraRef.current = camera;
    const [px, py] = worldPosition(camera, rect.width, rect.height);
    world.position.set(px, py);
    world.scale.set(camera.scale);
    rotator.position.set(camera.centerX, camera.centerY);
    rotator.pivot.set(camera.centerX, camera.centerY);
    rotator.rotation = camera.rotation * DEG;
    for (const text of uprightTextsRef.current) {
      text.rotation = -rotator.rotation;
    }
    gridHandleRef.current?.updateScale(camera.scale);
    if (notifyZoom) {
      propsRef.current.onZoomChange?.(Math.round(camera.scale * 100));
    }
  };

  /** 平滑过渡到目标相机状态（归位、聚焦、面板收放后的重适配共用）。 */
  const animateCamera = (target: Camera, duration = 220) => {
    const from = readCamera();
    if (
      prefersReducedMotion() ||
      (Math.abs(from.centerX - target.centerX) < 0.01 &&
        Math.abs(from.centerY - target.centerY) < 0.01 &&
        Math.abs(from.scale - target.scale) < 1e-4 &&
        Math.abs(from.rotation - target.rotation) < 1e-4)
    ) {
      cameraTweenRef.current.cancel();
      applyCamera(target);
      return;
    }
    cameraTweenRef.current.start({
      duration,
      easing: easeOutCubic,
      onUpdate: (t) => {
        applyCamera(
          {
            centerX: from.centerX + (target.centerX - from.centerX) * t,
            centerY: from.centerY + (target.centerY - from.centerY) * t,
            scale: from.scale + (target.scale - from.scale) * t,
            rotation: target.rotation,
          },
          false,
        );
      },
      onDone: () => applyCamera(target),
    });
  };

  /** 按当前视口尺寸与视图角度重新适配完整基地。 */
  const fitView = (animated = true) => {
    const host = hostRef.current;
    if (!host) return;
    const rect = host.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const camera = fitCamera(
      rect.width,
      rect.height,
      propsRef.current.layout,
      readCamera().rotation,
    );
    if (animated) {
      animateCamera(camera);
    } else {
      applyCamera(camera);
    }
    userMovedCameraRef.current = false;
  };

  /** 聚焦到指定网格坐标，并保持当前视图角度与缩放下限。 */
  const focusOnCell = (gx: number, gy: number) => {
    const host = hostRef.current;
    if (!host) return;
    const rect = host.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const camera = focusCamera(
      readCamera().scale,
      gx,
      gy,
      readCamera().rotation,
    );
    animateCamera(camera);
    userMovedCameraRef.current = true;
  };

  const rebuildOverlay = () => {
    const overlayRoot = overlayRootRef.current;
    if (!overlayRoot) return;
    overlayRoot.removeChildren().forEach((c) => c.destroy({ children: true }));
    const p = propsRef.current;
    overlayRoot.addChild(
      buildOverlayLayer(p.layout, p.topology, p.selection, p.traceEnabled),
    );
  };

  const updateHoverOverlay = () => {
    const p = propsRef.current;
    const previewRoot = previewRootRef.current;
    if (previewRoot) {
      previewRoot.removeChildren().forEach((c) => c.destroy({ children: true }));
    }

    if (p.buildingGhost && previewRoot) {
      if (lastPathKeyRef.current !== null) {
        lastPathKeyRef.current = null;
        p.onPathPreviewChange?.(null);
      }
      if (hoverGraphicsRef.current) {
        drawHoverCell(hoverGraphicsRef.current, null);
      }
      const result = buildGhostPreviewLayer(
        p.layout,
        p.buildingGhost,
        hoverCellRef.current,
      );
      previewRoot.addChild(result.container);
      const nextKey =
        result.pos && result.check
          ? `${result.pos[0]},${result.pos[1]}:${result.check.ok}:${result.check.replacePath ?? ''}:${result.check.reason ?? ''}`
          : null;
      if (nextKey !== lastGhostKeyRef.current) {
        lastGhostKeyRef.current = nextKey;
        p.onGhostPreviewChange?.(
          result.pos && result.check
            ? { pos: result.pos, check: result.check }
            : null,
        );
      }
      return;
    }

    if (p.pathGhost && previewRoot) {
      if (lastGhostKeyRef.current !== null) {
        lastGhostKeyRef.current = null;
        p.onGhostPreviewChange?.(null);
      }
      if (hoverGraphicsRef.current) {
        drawHoverCell(hoverGraphicsRef.current, null);
      }
      const result = buildPathPreviewLayer(
        p.layout,
        p.pathGhost,
        hoverCellRef.current,
      );
      previewRoot.addChild(result.container);
      const nextKey = result.planned
        ? `planned:${result.planned.cells.length}:${result.planned.ok}:${Boolean(result.planned.awaitingDirection)}:${result.planned.bridgeCells.length}:${result.planned.reason ?? ''}:${result.planned.dirIn}:${result.planned.dirOut}`
        : result.startCheck
          ? `start:${result.startCheck.ok}:${result.startCheck.anchor?.kind ?? ''}:${result.startCheck.reason ?? ''}`
          : null;
      if (nextKey !== lastPathKeyRef.current) {
        lastPathKeyRef.current = nextKey;
        p.onPathPreviewChange?.(
          result.planned || result.startCheck
            ? { startCheck: result.startCheck, planned: result.planned }
            : null,
        );
      }
      return;
    }

    if (lastGhostKeyRef.current !== null) {
      lastGhostKeyRef.current = null;
      p.onGhostPreviewChange?.(null);
    }
    if (lastPathKeyRef.current !== null) {
      lastPathKeyRef.current = null;
      p.onPathPreviewChange?.(null);
    }
    if (hoverGraphicsRef.current) {
      drawHoverCell(hoverGraphicsRef.current, hoverCellRef.current);
    }
  };

  // 1. 初始化 PixiJS 8 Application、独立仿真动态层与输入控制器
  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;

    let disposed = false;
    let detachInput: (() => void) | null = null;
    const pressedPanKeys = new Set<'w' | 'a' | 's' | 'd'>();
    let lastPanTimestamp = performance.now();

    const onPanKeyDown = (event: KeyboardEvent) => {
      if (
        event.ctrlKey ||
        event.metaKey ||
        event.altKey ||
        isEditableKeyboardTarget(event.target)
      ) {
        return;
      }
      const key = event.key.toLowerCase();
      if (key !== 'w' && key !== 'a' && key !== 's' && key !== 'd') return;
      if (document.querySelector('[role="dialog"], [role="alertdialog"]')) {
        return;
      }
      pressedPanKeys.add(key);
    };

    const onPanKeyUp = (event: KeyboardEvent) => {
      const key = event.key.toLowerCase();
      if (key === 'w' || key === 'a' || key === 's' || key === 'd') {
        pressedPanKeys.delete(key);
      }
    };

    const clearPanKeys = () => {
      pressedPanKeys.clear();
    };

    const onHostPointerMove = (event: PointerEvent) => {
      lastPointerClientRef.current = { x: event.clientX, y: event.clientY };
    };
    const onHostPointerLeave = () => {
      lastPointerClientRef.current = null;
    };

    window.addEventListener('keydown', onPanKeyDown);
    window.addEventListener('keyup', onPanKeyUp);
    window.addEventListener('blur', clearPanKeys);
    host.addEventListener('pointermove', onHostPointerMove);
    host.addEventListener('pointerleave', onHostPointerLeave);

    const app = new Application();
    const simItemsLayer = createSimItemsLayer();
    const deviceStatusLayer = createDeviceStatusLayer();
    const tween = tweenRef.current;
    const cameraTween = cameraTweenRef.current;

    const motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
    let reduceMotion = motionQuery.matches;
    const onMotionPreferenceChange = (event: MediaQueryListEvent) => {
      reduceMotion = event.matches;
    };
    motionQuery.addEventListener('change', onMotionPreferenceChange);

    const resizeObserver = new ResizeObserver(() => {
      const currentApp = appRef.current;
      if (!currentApp || host.clientWidth <= 0 || host.clientHeight <= 0) return;
      currentApp.renderer.resize(host.clientWidth, host.clientHeight);
      applyCamera(readCamera(), false);
      currentApp.render();
      if (userMovedCameraRef.current || animatingRef.current) return;
      if (resizeFitTimerRef.current !== null) {
        window.clearTimeout(resizeFitTimerRef.current);
      }
      resizeFitTimerRef.current = window.setTimeout(() => {
        resizeFitTimerRef.current = null;
        fitView();
      }, RESIZE_FIT_DELAY);
    });

    (async () => {
      try {
        await app.init({
          background: CANVAS_PALETTE.viewportBg,
          antialias: true,
          roundPixels: true,
          resolution: Math.min(window.devicePixelRatio || 1, 3),
          autoDensity: true,
          width: Math.max(1, host.clientWidth),
          height: Math.max(1, host.clientHeight),
        });
      } catch (err) {
        simItemsLayer.destroy();
        deviceStatusLayer.destroy();
        if (!disposed) {
          setInitError(
            err instanceof Error ? err.message : '渲染上下文初始化失败',
          );
        }
        return;
      }
      if (disposed) {
        simItemsLayer.destroy();
        deviceStatusLayer.destroy();
        app.destroy(true);
        return;
      }

      setInitError(null);
      host.replaceChildren(app.canvas);
      appRef.current = app;
      app.ticker.maxFPS = propsRef.current.maxFps ?? 60;

      const world = new Container();
      const rotator = new Container();
      const staticRoot = new Container();
      const passThroughRoot = new Container();
      const pipeRoot = new Container();
      const devicesRoot = new Container();
      const portsRoot = new Container();
      const overlayRoot = new Container();
      const previewRoot = new Container();
      const hoverGraphics = new Graphics();

      rotator.addChild(
        staticRoot,
        simItemsLayer.container,
        passThroughRoot,
        pipeRoot,
        devicesRoot,
        deviceStatusLayer.container,
        portsRoot,
        overlayRoot,
        previewRoot,
        hoverGraphics,
      );
      world.addChild(rotator);
      app.stage.addChild(world);

      worldRef.current = world;
      rotatorRef.current = rotator;
      staticRootRef.current = staticRoot;
      passThroughRootRef.current = passThroughRoot;
      pipeRootRef.current = pipeRoot;
      devicesRootRef.current = devicesRoot;
      portsRootRef.current = portsRoot;
      overlayRootRef.current = overlayRoot;
      previewRootRef.current = previewRoot;
      hoverGraphicsRef.current = hoverGraphics;

      app.ticker.add(() => {
        const now = performance.now();
        const dt = Math.min(0.05, Math.max(0, (now - lastPanTimestamp) / 1000));
        lastPanTimestamp = now;

        tween.update(now);
        cameraTween.update(now);

        if (pressedPanKeys.size > 0 && !animatingRef.current) {
          let moveX = 0;
          let moveY = 0;
          if (pressedPanKeys.has('a')) moveX += 1;
          if (pressedPanKeys.has('d')) moveX -= 1;
          if (pressedPanKeys.has('w')) moveY += 1;
          if (pressedPanKeys.has('s')) moveY -= 1;
          if (moveX !== 0 || moveY !== 0) {
            const norm = moveX !== 0 && moveY !== 0 ? Math.SQRT1_2 : 1;
            const step = KEYBOARD_PAN_SPEED_PX_PER_SEC * dt * norm;
            cameraTween.cancel();
            userMovedCameraRef.current = true;
            const nextCam = panCamera(readCamera(), moveX * step, moveY * step);
            applyCamera(nextCam, false);
            const ptr = lastPointerClientRef.current;
            if (ptr) {
              const nextCell = screenToGrid(
                ptr.x,
                ptr.y,
                host.getBoundingClientRect(),
                nextCam,
                propsRef.current.layout,
              );
              const prevCell = hoverCellRef.current;
              if (
                (nextCell === null && prevCell !== null) ||
                (nextCell !== null &&
                  (prevCell === null ||
                    nextCell[0] !== prevCell[0] ||
                    nextCell[1] !== prevCell[1]))
              ) {
                hoverCellRef.current = nextCell;
                updateHoverOverlay();
                propsRef.current.onHover?.(
                  nextCell
                    ? buildHoverInfo(
                        propsRef.current.layout,
                        nextCell[0],
                        nextCell[1],
                      )
                    : null,
                );
              }
            }
          }
        }

        const p = propsRef.current;
        const live = Boolean(p.liveSim);
        simItemsLayer.sync(
          live,
          p.layout,
          p.layers,
          cameraRef.current?.scale ?? world.scale.x,
          rotator.rotation,
          now,
          !reduceMotion,
        );
        deviceStatusLayer.sync(live, p.layout, p.layers);
      });

      detachInput = attachViewportInput(host, {
        getProps: () => propsRef.current,
        isLocked: () => animatingRef.current,
        readCamera,
        applyCamera,
        cancelCameraTween: () => cameraTween.cancel(),
        markUserMovedCamera: () => {
          userMovedCameraRef.current = true;
        },
        getHoverCell: () => hoverCellRef.current,
        setHoverCell: (cell) => {
          hoverCellRef.current = cell;
          updateHoverOverlay();
        },
      });
      resizeObserver.observe(host);

      gridHandleRef.current = populateStaticLayers(
        { staticRoot, passThroughRoot, pipeRoot, devicesRoot, portsRoot },
        propsRef.current,
        world.scale.x,
      );
      refreshUprightTexts();
      rebuildOverlay();
      updateHoverOverlay();

      const initRect = host.getBoundingClientRect();
      if (initRect.width > 0 && initRect.height > 0) {
        applyCamera(
          fitCamera(
            initRect.width,
            initRect.height,
            propsRef.current.layout,
            propsRef.current.viewRotation,
          ),
        );
        userMovedCameraRef.current = false;
      } else {
        fitView(false);
      }
      const queued = pendingCameraRef.current;
      if (queued) {
        pendingCameraRef.current = null;
        applyCameraCommand(queued);
      }
      host.aicViewportProbe = {
        gridToClient: (gx: number, gy: number) => {
          const camera = cameraRef.current;
          if (!camera) return null;
          const rect = host.getBoundingClientRect();
          if (rect.width <= 0 || rect.height <= 0) return null;
          const [x, y] = gridToScreen(gx, gy, rect, camera);
          return { x, y };
        },
        listBuildings: () =>
          propsRef.current.layout.buildings.map((building, index) => ({
            index,
            id: building.def.id,
            x: building.x,
            y: building.y,
            w: building.width,
            h: building.height,
          })),
      };
      setViewportReady(true);
    })();

    return () => {
      disposed = true;
      setViewportReady(false);
      delete host.aicViewportProbe;
      tween.cancel();
      cameraTween.cancel();
      window.removeEventListener('keydown', onPanKeyDown);
      window.removeEventListener('keyup', onPanKeyUp);
      window.removeEventListener('blur', clearPanKeys);
      host.removeEventListener('pointermove', onHostPointerMove);
      host.removeEventListener('pointerleave', onHostPointerLeave);
      lastPointerClientRef.current = null;
      pressedPanKeys.clear();
      motionQuery.removeEventListener('change', onMotionPreferenceChange);
      resizeObserver.disconnect();
      if (resizeFitTimerRef.current !== null) {
        window.clearTimeout(resizeFitTimerRef.current);
        resizeFitTimerRef.current = null;
      }
      detachInput?.();
      detachInput = null;
      simItemsLayer.destroy();
      deviceStatusLayer.destroy();
      if (appRef.current) {
        appRef.current.destroy(true, { children: true });
        appRef.current = null;
      }
      host.replaceChildren();
      worldRef.current = null;
      rotatorRef.current = null;
      staticRootRef.current = null;
      passThroughRootRef.current = null;
      pipeRootRef.current = null;
      devicesRootRef.current = null;
      portsRootRef.current = null;
      gridHandleRef.current = null;
      overlayRootRef.current = null;
      previewRootRef.current = null;
      hoverGraphicsRef.current = null;
      lastGhostKeyRef.current = null;
      lastPathKeyRef.current = null;
      uprightTextsRef.current = [];
      cameraRef.current = null;
    };
    // 相机操作函数每次渲染重建；初始化 effect 只运行一次，并通过 ref 读取最新状态。
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // 2. 渲染帧率上限变更时即时更新 Pixi Ticker，无需重建画布
  useEffect(() => {
    if (appRef.current) {
      appRef.current.ticker.maxFPS = maxFps ?? 60;
    }
  }, [maxFps]);

  // 3. 场景或图层开关变更时重绘静态图层与管道 / 端口层
  useEffect(() => {
    const staticRoot = staticRootRef.current;
    const passThroughRoot = passThroughRootRef.current;
    const pipeRoot = pipeRootRef.current;
    const devicesRoot = devicesRootRef.current;
    const portsRoot = portsRootRef.current;
    const world = worldRef.current;
    if (
      !staticRoot ||
      !passThroughRoot ||
      !pipeRoot ||
      !devicesRoot ||
      !portsRoot ||
      !world
    ) {
      return;
    }
    gridHandleRef.current = populateStaticLayers(
      { staticRoot, passThroughRoot, pipeRoot, devicesRoot, portsRoot },
      propsRef.current,
      world.scale.x,
    );
    refreshUprightTexts();
  }, [layout, topology, layers]);

  // 切换地区/基地或基地尺寸变更时，旧格坐标不再有效，清空悬停描边；
  // 同基地实时编辑触发增量布局刷新时保留当前悬停格，避免连续放置建筑时幽灵预览闪烁丢失。
  const layoutIdentity = `${layout.baseDef.region}:${layout.baseDef.zone}:${layout.width}x${layout.height}`;
  useEffect(() => {
    if (hoverCellRef.current !== null) {
      hoverCellRef.current = null;
      updateHoverOverlay();
      propsRef.current.onHover?.(null);
    }
  }, [layoutIdentity]);

  // 同基地增量更新或幽灵配置（建筑/旋转/移动目标/路径铺设）变化时立即重绘预览并刷新悬停摘要。
  useEffect(() => {
    const cell = hoverCellRef.current;
    if (cell && (cell[0] >= layout.width || cell[1] >= layout.height)) {
      hoverCellRef.current = null;
      propsRef.current.onHover?.(null);
    } else if (cell) {
      propsRef.current.onHover?.(buildHoverInfo(layout, cell[0], cell[1]));
    }
    updateHoverOverlay();
  }, [layout, buildingGhost, pathGhost]);

  // 4. 选中态或链路追踪变更时重绘覆盖层
  useEffect(() => {
    rebuildOverlay();
  }, [layout, topology, selection, traceEnabled]);

  /** 执行一条相机指令；旋转过渡中的指令不丢弃，留待过渡结束后补执行。 */
  const applyCameraCommand = (command: CameraCommand) => {
    if (command.kind === 'fit') {
      fitView();
    } else if (command.x !== undefined && command.y !== undefined) {
      focusOnCell(command.x, command.y);
    }
  };

  // 5. 响应外部相机聚焦 / 归位指令（渲染器未就绪或旋转过渡中均排队等待，避免静默丢弃）
  useEffect(() => {
    if (!cameraCommand) return;
    if (!cameraRef.current || animatingRef.current) {
      pendingCameraRef.current = cameraCommand;
      return;
    }
    applyCameraCommand(cameraCommand);
    // 相机操作函数每次渲染重建；此 effect 只响应外部指令变化。
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [cameraCommand]);

  // 6. 视图旋转：绕当前视图中心做 90° 步进过渡，结束后吸附到精确角度
  useEffect(() => {
    const host = hostRef.current;
    if (!host || !cameraRef.current) return;
    if (host.clientWidth <= 0 || host.clientHeight <= 0) return;

    const current = readCamera();
    const delta = shortestAngleDelta(current.rotation * DEG, viewRotation * DEG);
    if (Math.abs(delta) < 1e-4) return;

    const target = userMovedCameraRef.current
      ? { ...current, rotation: viewRotation }
      : fitCamera(
          host.clientWidth,
          host.clientHeight,
          propsRef.current.layout,
          viewRotation,
        );

    animatingRef.current = true;
    cameraTweenRef.current.cancel();
    tweenRef.current.start({
      duration: prefersReducedMotion() ? 0 : ROTATION_DURATION,
      easing: easeOutCubic,
      onUpdate: (t) => {
        applyCamera(
          {
            centerX: current.centerX + (target.centerX - current.centerX) * t,
            centerY: current.centerY + (target.centerY - current.centerY) * t,
            scale: current.scale + (target.scale - current.scale) * t,
            rotation: (current.rotation * DEG + delta * t) / DEG,
          },
          false,
        );
      },
      onDone: () => {
        cameraRef.current = target;
        applyCamera(target);
        animatingRef.current = false;
        const pending = pendingCameraRef.current;
        if (pending) {
          pendingCameraRef.current = null;
          applyCameraCommand(pending);
        }
      },
    });
    // 相机操作函数每次渲染重建；此 effect 只响应视图旋转角度变化。
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [viewRotation]);

  if (initError) {
    return (
      <div
        className="flex h-full w-full items-center justify-center p-6 text-center"
        style={{ backgroundColor: cssHex(CANVAS_PALETTE.viewportBg) }}
      >
        <div className="max-w-sm border border-border bg-card p-4 text-left">
          <div className="font-mono text-2xs font-semibold uppercase tracking-wider text-destructive">
            VIEWPORT FAULT // 渲染器初始化失败
          </div>
          <p className="mt-2 text-xs text-muted-foreground select-text">
            {initError}
          </p>
        </div>
      </div>
    );
  }

  return (
    <div
      ref={hostRef}
      data-viewport="topdown"
      data-viewport-ready={viewportReady ? 'true' : 'false'}
      className={`relative h-full w-full overflow-hidden ${
        buildingGhost || pathGhost
          ? 'cursor-crosshair'
          : 'cursor-grab active:cursor-grabbing'
      }`}
      style={{ backgroundColor: cssHex(CANVAS_PALETTE.viewportBg) }}
    />
  );
}
