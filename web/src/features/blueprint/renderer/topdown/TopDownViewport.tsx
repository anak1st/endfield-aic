/**
 * PixiJS 8 2D 工程俯视画布组件。
 *
 * 专注 PixiJS 生命周期、分层挂载与指针/滚轮事件桥接；
 * 具体图层绘制见 `layers/`，几何换算与命中检测见 `interaction.ts`。
 */

import { Application, Container, Graphics } from 'pixi.js';
import { useEffect, useRef } from 'react';
import { CANVAS_PALETTE } from '@/domain/palette';
import type { BaseViewportProps } from '@/features/blueprint/renderer/types';
import { simFrameBuffer } from '@/store/simBuffer';
import {
  MAX_SCALE,
  MIN_SCALE,
  buildHoverInfo,
  computeFitCamera,
  computeFocusCamera,
  hitTestCell,
  screenToGridCell,
} from './interaction';
import { buildGroundBuildingsLayer, buildPortsLayer } from './layers/buildingLayer';
import { buildGridLayer, type GridLayerHandle } from './layers/gridLayer';
import { buildBeltsLayer, buildPipesLayer } from './layers/logisticsLayer';
import { buildOverlayLayer } from './layers/overlayLayer';
import { CELL_SIZE } from './layers/primitives';
import { buildEnvironmentLayer, buildPowerLayer } from './layers/zoneLayer';

/** 按当前 props 重建静态底图、区域覆盖、建筑与双层物流图层，并返回动态网格控制句柄。 */
function populateStaticLayers(
  staticRoot: Container,
  props: BaseViewportProps,
  currentScale: number,
): GridLayerHandle {
  staticRoot.removeChildren().forEach((c) => c.destroy({ children: true }));
  const { layout, topology, itemMap, layers } = props;

  const gridHandle = buildGridLayer(layout);
  gridHandle.updateScale(currentScale);
  staticRoot.addChild(gridHandle.container);
  if (layers.power) {
    staticRoot.addChild(buildPowerLayer(layout));
  }
  if (layers.environment) {
    staticRoot.addChild(buildEnvironmentLayer(layout));
  }
  if (layers.ground) {
    staticRoot.addChild(buildBeltsLayer(layout, layers.pipeFocus));
    staticRoot.addChild(
      buildGroundBuildingsLayer(layout, itemMap, layers.pipeFocus),
    );
  }
  if (layers.pipe) {
    staticRoot.addChild(buildPipesLayer(layout, layers.pipeFocus));
  }
  if (layers.ports) {
    staticRoot.addChild(buildPortsLayer(layout, topology, layers));
  }
  return gridHandle;
}

export function TopDownViewport(props: BaseViewportProps) {
  const {
    layout,
    topology,
    itemMap,
    layers,
    selection,
    traceEnabled,
    cameraCommand,
  } = props;

  const hostRef = useRef<HTMLDivElement | null>(null);
  const appRef = useRef<Application | null>(null);
  const worldRef = useRef<Container | null>(null);
  const staticRootRef = useRef<Container | null>(null);
  const gridHandleRef = useRef<GridLayerHandle | null>(null);
  const overlayRootRef = useRef<Container | null>(null);
  const hoverCellRef = useRef<[number, number] | null>(null);
  const userMovedCameraRef = useRef(false);

  const propsRef = useRef(props);
  propsRef.current = props;

  const rebuildOverlay = () => {
    const overlayRoot = overlayRootRef.current;
    if (!overlayRoot) return;
    overlayRoot.removeChildren().forEach((c) => c.destroy({ children: true }));
    const p = propsRef.current;
    overlayRoot.addChild(
      buildOverlayLayer(
        p.layout,
        p.topology,
        p.selection,
        p.traceEnabled,
        hoverCellRef.current,
      ),
    );
  };

  const fitView = () => {
    const host = hostRef.current;
    const world = worldRef.current;
    if (!host || !world) return;
    const rect = host.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const cam = computeFitCamera(rect.width, rect.height, propsRef.current.layout);
    world.scale.set(cam.scale);
    world.position.set(cam.x, cam.y);
    gridHandleRef.current?.updateScale(cam.scale);
    userMovedCameraRef.current = false;
    propsRef.current.onZoomChange(Math.round(cam.scale * 100));
  };

  const focusOnCell = (gx: number, gy: number) => {
    const host = hostRef.current;
    const world = worldRef.current;
    if (!host || !world) return;
    const rect = host.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const cam = computeFocusCamera(rect.width, rect.height, world.scale.x, gx, gy);
    world.scale.set(cam.scale);
    world.position.set(cam.x, cam.y);
    gridHandleRef.current?.updateScale(cam.scale);
    userMovedCameraRef.current = true;
    propsRef.current.onZoomChange(Math.round(cam.scale * 100));
  };

  // 1. 初始化 PixiJS 8 Application 与原生指针/滚轮交互
  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;

    let disposed = false;
    const app = new Application();
    const dynamicGraphics = new Graphics();

    let dragging = false;
    let moved = false;
    let startX = 0;
    let startY = 0;
    let originWorldX = 0;
    let originWorldY = 0;

    const onPointerDown = (e: PointerEvent) => {
      if (e.button !== 0 && e.button !== 1) return;
      const world = worldRef.current;
      if (!world) return;
      dragging = true;
      moved = false;
      startX = e.clientX;
      startY = e.clientY;
      originWorldX = world.position.x;
      originWorldY = world.position.y;
      host.setPointerCapture(e.pointerId);
    };

    const onPointerMove = (e: PointerEvent) => {
      const world = worldRef.current;
      if (!world) return;

      if (dragging) {
        const dx = e.clientX - startX;
        const dy = e.clientY - startY;
        if (Math.abs(dx) > 3 || Math.abs(dy) > 3) {
          moved = true;
          userMovedCameraRef.current = true;
        }
        world.position.set(originWorldX + dx, originWorldY + dy);
        return;
      }

      const cell = screenToGridCell(
        e.clientX,
        e.clientY,
        host.getBoundingClientRect(),
        world,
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
      rebuildOverlay();
      propsRef.current.onHover(
        cell ? buildHoverInfo(propsRef.current.layout, cell[0], cell[1]) : null,
      );
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!dragging) return;
      dragging = false;
      if (host.hasPointerCapture(e.pointerId)) {
        host.releasePointerCapture(e.pointerId);
      }
      if (!moved && e.button === 0 && worldRef.current) {
        const cell = screenToGridCell(
          e.clientX,
          e.clientY,
          host.getBoundingClientRect(),
          worldRef.current,
          propsRef.current.layout,
        );
        propsRef.current.onSelect(
          cell
            ? hitTestCell(
                propsRef.current.layout,
                propsRef.current.layers,
                cell[0],
                cell[1],
              )
            : null,
        );
      }
    };

    const onPointerLeave = () => {
      if (hoverCellRef.current !== null) {
        hoverCellRef.current = null;
        rebuildOverlay();
        propsRef.current.onHover(null);
      }
    };

    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const world = worldRef.current;
      if (!world) return;
      const rect = host.getBoundingClientRect();
      const mx = e.clientX - rect.left;
      const my = e.clientY - rect.top;
      const oldScale = world.scale.x;

      let dy = e.deltaY;
      if (e.deltaMode === 1) dy *= 16;
      else if (e.deltaMode === 2) dy *= 100;
      dy = Math.max(-100, Math.min(100, dy));
      const sensitivity = e.ctrlKey ? 0.0075 : 0.0016;
      const newScale = Math.max(
        MIN_SCALE,
        Math.min(MAX_SCALE, oldScale * Math.exp(-dy * sensitivity)),
      );
      if (Math.abs(newScale - oldScale) < 1e-5) return;

      const wx = (mx - world.position.x) / oldScale;
      const wy = (my - world.position.y) / oldScale;
      world.scale.set(newScale);
      world.position.set(mx - wx * newScale, my - wy * newScale);
      gridHandleRef.current?.updateScale(newScale);
      userMovedCameraRef.current = true;
      propsRef.current.onZoomChange(Math.round(newScale * 100));
    };

    const resizeObserver = new ResizeObserver(() => {
      if (appRef.current && host.clientWidth > 0 && host.clientHeight > 0) {
        appRef.current.renderer.resize(host.clientWidth, host.clientHeight);
        if (!userMovedCameraRef.current) {
          fitView();
        }
      }
    });

    (async () => {
      await app.init({
        background: CANVAS_PALETTE.viewportBg,
        antialias: true,
        roundPixels: true,
        resolution: Math.min(window.devicePixelRatio || 1, 3),
        autoDensity: true,
        width: Math.max(1, host.clientWidth),
        height: Math.max(1, host.clientHeight),
      });
      if (disposed) {
        app.destroy(true);
        return;
      }

      host.innerHTML = '';
      host.appendChild(app.canvas);
      appRef.current = app;

      const world = new Container();
      const staticRoot = new Container();
      const dynamicLayer = new Container();
      const overlayRoot = new Container();
      dynamicLayer.addChild(dynamicGraphics);

      world.addChild(staticRoot, dynamicLayer, overlayRoot);
      app.stage.addChild(world);

      worldRef.current = world;
      staticRootRef.current = staticRoot;
      overlayRootRef.current = overlayRoot;

      // 预留 60fps 模拟帧渲染钩子
      app.ticker.add(() => {
        if (!simFrameBuffer.active) return;
        dynamicGraphics.clear();
        const zone = propsRef.current.layout.baseDef.zone;
        for (const item of simFrameBuffer.cellItems) {
          if (item.zone !== zone) continue;
          dynamicGraphics
            .circle(
              (item.x + 0.5) * CELL_SIZE,
              (item.y + 0.5) * CELL_SIZE,
              item.channel === 'pipe' ? 3 : 4,
            )
            .fill({ color: CANVAS_PALETTE.signalYellow })
            .stroke({ width: 1, color: CANVAS_PALETTE.signalStroke });
        }
      });

      host.addEventListener('pointerdown', onPointerDown);
      host.addEventListener('pointermove', onPointerMove);
      host.addEventListener('pointerup', onPointerUp);
      host.addEventListener('pointerleave', onPointerLeave);
      host.addEventListener('wheel', onWheel, { passive: false });
      resizeObserver.observe(host);

      gridHandleRef.current = populateStaticLayers(
        staticRoot,
        propsRef.current,
        world.scale.x,
      );
      rebuildOverlay();
      fitView();
    })();

    return () => {
      disposed = true;
      resizeObserver.disconnect();
      host.removeEventListener('pointerdown', onPointerDown);
      host.removeEventListener('pointermove', onPointerMove);
      host.removeEventListener('pointerup', onPointerUp);
      host.removeEventListener('pointerleave', onPointerLeave);
      host.removeEventListener('wheel', onWheel);
      if (appRef.current) {
        appRef.current.destroy(true, { children: true });
        appRef.current = null;
      }
      worldRef.current = null;
      staticRootRef.current = null;
      gridHandleRef.current = null;
      overlayRootRef.current = null;
    };
  }, []);

  // 2. 场景或图层开关变更时重绘静态图层
  useEffect(() => {
    const staticRoot = staticRootRef.current;
    const world = worldRef.current;
    if (!staticRoot || !world) return;
    gridHandleRef.current = populateStaticLayers(
      staticRoot,
      propsRef.current,
      world.scale.x,
    );
  }, [layout, topology, itemMap, layers]);

  // 3. 选中态或链路追踪变更时重绘覆盖层
  useEffect(() => {
    rebuildOverlay();
  }, [layout, topology, selection, traceEnabled]);

  // 4. 响应外部相机聚焦/归位指令
  useEffect(() => {
    if (!cameraCommand) return;
    if (cameraCommand.kind === 'fit') {
      fitView();
    } else if (
      cameraCommand.kind === 'focus_cell' &&
      cameraCommand.x !== undefined &&
      cameraCommand.y !== undefined
    ) {
      focusOnCell(cameraCommand.x, cameraCommand.y);
    }
  }, [cameraCommand]);

  return (
    <div
      ref={hostRef}
      className="relative h-full w-full cursor-grab active:cursor-grabbing overflow-hidden bg-[#ecedf0]"
    />
  );
}
