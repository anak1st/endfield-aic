/**
 * PixiJS 8 2D 工程俯视画布组件。
 *
 * 专注 PixiJS 生命周期、分层挂载与指针 / 滚轮事件桥接；
 * 图层绘制见 `layers/`，相机与坐标换算见 `camera.ts`，命中检测见 `interaction.ts`。
 *
 * 渲染层次：`world`（平移 + 缩放）→ `rotator`（轴心 = 当前视图中心，旋转）→ 各几何图层。
 * 视图旋转只在 90° 整数倍之间切换，过渡期间锁定指针与滚轮操作，终态严格轴对齐；
 * 旋转层内的文字统一反向旋转保持正立，避免 90° / 180° 时出现侧躺或倒立。
 */

import { Application, Container, Graphics, Text } from 'pixi.js';
import { useEffect, useRef, useState } from 'react';
import { CANVAS_PALETTE, cssHex } from '@/domain/view/palette';
import type { CameraCommand } from '@/domain/model/catalog';
import type { BaseViewportProps } from '@/engine/types';
import { useDisplayPrefsStore } from '@/store/displayPrefsStore';
import {
  type Camera,
  MAX_SCALE,
  MIN_SCALE,
  fitCamera,
  focusCamera,
  panCamera,
  screenToGrid,
  shortestAngleDelta,
  worldPosition,
  zoomCameraAt,
} from './camera';
import { buildHoverInfo, hitTestCandidates, hitTestCell } from './interaction';
import {
  buildGroundBuildingLayers,
  buildPortsLayer,
} from './layers/buildingLayer';
import { buildGridLayer, type GridLayerHandle } from './layers/gridLayer';
import {
  buildBeltsLayer,
  buildPipeDevicesLayers,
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

const DEG = Math.PI / 180;

/** 视图旋转过渡时长（毫秒）。 */
const ROTATION_DURATION = 320;

/** 面板收放等尺寸变化后，自动适配相机的去抖等待时长（毫秒）。 */
const RESIZE_FIT_DELAY = 180;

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
    const pipeDevices = buildPipeDevicesLayers(layout, layers.pipeFocus);
    pipeRoot.addChild(pipeDevices.sameLevel);
    devicesRoot.addChild(pipeDevices.abovePipe);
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

export function TopDownViewport(props: BaseViewportProps) {
  const {
    layout,
    topology,
    layers,
    selection,
    traceEnabled,
    cameraCommand,
    viewRotation,
  } = props;

  const [initError, setInitError] = useState<string | null>(null);
  const hostRef = useRef<HTMLDivElement | null>(null);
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
  const hoverGraphicsRef = useRef<Graphics | null>(null);
  const hoverCellRef = useRef<[number, number] | null>(null);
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
    // 旋转轴心取当前视图中心：平移、缩放之后转动视图仍绕用户正在看的位置旋转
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
    if (hoverGraphicsRef.current) {
      drawHoverCell(hoverGraphicsRef.current, hoverCellRef.current);
    }
  };

  // 1. 初始化 PixiJS 8 Application 与原生指针 / 滚轮交互
  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;

    let disposed = false;
    const app = new Application();
    const simItemsLayer = createSimItemsLayer();
    // 补间实例由 ref 持有且不在生命周期内替换；初始化 effect 捕获一次供回调与清理共用。
    const tween = tweenRef.current;
    const cameraTween = cameraTweenRef.current;

    let dragging = false;
    let moved = false;
    let startX = 0;
    let startY = 0;
    let dragStartCamera: Camera | null = null;

    // 视图旋转过渡期间锁定全部画布操作，保证动画与命中检测的一致性
    const locked = () => animatingRef.current;

    const onPointerDown = (e: PointerEvent) => {
      if (locked()) return;
      if (e.button !== 0 && e.button !== 1) return;
      dragging = true;
      moved = false;
      startX = e.clientX;
      startY = e.clientY;
      dragStartCamera = readCamera();
      host.setPointerCapture(e.pointerId);
    };

    const onPointerMove = (e: PointerEvent) => {
      if (locked()) return;

      if (dragging) {
        const dx = e.clientX - startX;
        const dy = e.clientY - startY;
        if (Math.abs(dx) > 3 || Math.abs(dy) > 3) {
          moved = true;
          userMovedCameraRef.current = true;
        }
        if (dragStartCamera) {
          cameraTween.cancel();
          applyCamera(panCamera(dragStartCamera, dx, dy), false);
        }
        return;
      }

      const cell = screenToGrid(
        e.clientX,
        e.clientY,
        host.getBoundingClientRect(),
        readCamera(),
        propsRef.current.layout,
      );
      const prev = hoverCellRef.current;
      if (
        (cell === null && prev === null) ||
        (cell !== null && prev !== null && cell[0] === prev[0] && cell[1] === prev[1])
      ) {
        return;
      }
      hoverCellRef.current = cell;
      updateHoverOverlay();
      propsRef.current.onHover?.(
        cell ? buildHoverInfo(propsRef.current.layout, cell[0], cell[1]) : null,
      );
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!dragging) return;
      dragging = false;
      dragStartCamera = null;
      if (host.hasPointerCapture(e.pointerId)) {
        host.releasePointerCapture(e.pointerId);
      }
      if (moved || locked() || e.button !== 0) return;
      const cell = screenToGrid(
        e.clientX,
        e.clientY,
        host.getBoundingClientRect(),
        readCamera(),
        propsRef.current.layout,
      );
      if (cell) {
        const candidates = hitTestCandidates(
          propsRef.current.layout,
          propsRef.current.layers,
          cell[0],
          cell[1],
          propsRef.current.enableFormationSelection !== false,
        );
        if (candidates.length > 1 && propsRef.current.onSelectCandidates) {
          propsRef.current.onSelectCandidates(candidates, cell);
          return;
        }
      }
      propsRef.current.onSelect(
        cell
          ? hitTestCell(
              propsRef.current.layout,
              propsRef.current.layers,
              cell[0],
              cell[1],
              propsRef.current.enableFormationSelection !== false,
            )
          : null,
      );
    };

    const onPointerLeave = () => {
      if (hoverCellRef.current !== null) {
        hoverCellRef.current = null;
        updateHoverOverlay();
        propsRef.current.onHover?.(null);
      }
    };

    // 指针捕获可能被系统中断而不产生 pointerup；中断时清理拖动状态与悬停高亮。
    const interruptDrag = () => {
      if (!dragging) return;
      dragging = false;
      dragStartCamera = null;
      onPointerLeave();
    };

    const onWheel = (e: WheelEvent) => {
      if (locked()) return;
      e.preventDefault();
      const rect = host.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return;
      const current = readCamera();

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

      cameraTween.cancel();
      applyCamera(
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
      userMovedCameraRef.current = true;
      propsRef.current.onZoomChange?.(Math.round(nextScale * 100));
    };

    // 系统减少动效偏好生效时，在途物品回到按帧离散显示；偏好变化后下一帧即切换
    const motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
    let reduceMotion = motionQuery.matches;
    const onMotionPreferenceChange = (event: MediaQueryListEvent) => {
      reduceMotion = event.matches;
    };
    motionQuery.addEventListener('change', onMotionPreferenceChange);

    // 设置页调整渲染帧率上限后立即作用到当前画布，无需重建 Pixi 应用
    const unsubscribeDisplayPrefs = useDisplayPrefsStore.subscribe((state) => {
      if (appRef.current) appRef.current.ticker.maxFPS = state.renderFps;
    });

    const resizeObserver = new ResizeObserver(() => {
      const currentApp = appRef.current;
      if (!currentApp || host.clientWidth <= 0 || host.clientHeight <= 0) return;
      currentApp.renderer.resize(host.clientWidth, host.clientHeight);
      // 视口尺寸变化后按新尺寸重新落位相机，内容保持居中不跳动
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
        if (!disposed) {
          setInitError(
            err instanceof Error ? err.message : '渲染上下文初始化失败',
          );
        }
        return;
      }
      if (disposed) {
        app.destroy(true);
        return;
      }

      setInitError(null);
      host.innerHTML = '';
      host.appendChild(app.canvas);
      appRef.current = app;
      app.ticker.maxFPS = useDisplayPrefsStore.getState().renderFps;

      const world = new Container();
      const rotator = new Container();
      const staticRoot = new Container();
      const passThroughRoot = new Container();
      const pipeRoot = new Container();
      const devicesRoot = new Container();
      const portsRoot = new Container();
      const overlayRoot = new Container();
      const hoverGraphics = new Graphics();

      rotator.addChild(
        staticRoot,
        simItemsLayer.container,
        passThroughRoot,
        pipeRoot,
        devicesRoot,
        simItemsLayer.statusContainer,
        portsRoot,
        overlayRoot,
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
      hoverGraphicsRef.current = hoverGraphics;

      // 单帧循环统一推进补间与 2Hz 仿真动态层，空闲时内部零开销提前返回
      app.ticker.add(() => {
        const now = performance.now();
        tween.update(now);
        cameraTween.update(now);

        const p = propsRef.current;
        simItemsLayer.sync(
          Boolean(p.liveSim),
          p.layout,
          p.layers,
          cameraRef.current?.scale ?? world.scale.x,
          rotator.rotation,
          now,
          !reduceMotion,
        );
      });

      host.addEventListener('pointerdown', onPointerDown);
      host.addEventListener('pointermove', onPointerMove);
      host.addEventListener('pointerup', onPointerUp);
      host.addEventListener('pointerleave', onPointerLeave);
      host.addEventListener('pointercancel', interruptDrag);
      host.addEventListener('lostpointercapture', interruptDrag);
      host.addEventListener('wheel', onWheel, { passive: false });
      resizeObserver.observe(host);

      gridHandleRef.current = populateStaticLayers(
        { staticRoot, passThroughRoot, pipeRoot, devicesRoot, portsRoot },
        propsRef.current,
        world.scale.x,
      );
      refreshUprightTexts();
      rebuildOverlay();
      updateHoverOverlay();
      // 初始化完成时对齐当前最新 viewRotation，并补执行初始化窗口内排队到达的相机指令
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
    })();

    return () => {
      disposed = true;
      tween.cancel();
      cameraTween.cancel();
      motionQuery.removeEventListener('change', onMotionPreferenceChange);
      unsubscribeDisplayPrefs();
      resizeObserver.disconnect();
      if (resizeFitTimerRef.current !== null) {
        window.clearTimeout(resizeFitTimerRef.current);
        resizeFitTimerRef.current = null;
      }
      host.removeEventListener('pointerdown', onPointerDown);
      host.removeEventListener('pointermove', onPointerMove);
      host.removeEventListener('pointerup', onPointerUp);
      host.removeEventListener('pointerleave', onPointerLeave);
      host.removeEventListener('pointercancel', interruptDrag);
      host.removeEventListener('lostpointercapture', interruptDrag);
      host.removeEventListener('wheel', onWheel);
      if (appRef.current) {
        appRef.current.destroy(true, { children: true });
        appRef.current = null;
      }
      worldRef.current = null;
      rotatorRef.current = null;
      staticRootRef.current = null;
      passThroughRootRef.current = null;
      pipeRootRef.current = null;
      devicesRootRef.current = null;
      portsRootRef.current = null;
      gridHandleRef.current = null;
      overlayRootRef.current = null;
      hoverGraphicsRef.current = null;
      uprightTextsRef.current = [];
      cameraRef.current = null;
    };
    // 相机操作函数每次渲染重建；初始化 effect 只运行一次，并通过 ref 读取最新状态。
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // 2. 场景或图层开关变更时重绘静态图层与管道 / 端口层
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

  // 布局被替换后旧格坐标不再有效，清掉悬停描边并通知父级清空设备摘要。
  useEffect(() => {
    if (hoverCellRef.current !== null) {
      hoverCellRef.current = null;
      updateHoverOverlay();
      propsRef.current.onHover?.(null);
    }
  }, [layout]);

  // 3. 选中态或链路追踪变更时重绘覆盖层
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

  // 4. 响应外部相机聚焦 / 归位指令（渲染器未就绪或旋转过渡中均排队等待，避免静默丢弃）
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

  // 5. 视图旋转：绕当前视图中心做 90° 步进过渡，结束后吸附到精确角度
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
      className="relative h-full w-full cursor-grab active:cursor-grabbing overflow-hidden"
      style={{ backgroundColor: cssHex(CANVAS_PALETTE.viewportBg) }}
    />
  );
}
