/**
 * PixiJS 8 2D 极简工程俯视画布组件。
 *
 * 特性：
 * - 滚轮以鼠标指针为中心无级缩放、左键拖拽平移、单击精准命中建筑或传送带/管道；
 * - 严格分层渲染，并预留 `dynamicLayer` 钩子以在后续直接读取 `simFrameBuffer` 渲染 2Hz/60fps 模拟物料。
 */

import { Application, Container, Graphics } from 'pixi.js';
import { useEffect, useRef } from 'react';
import { CANVAS_PALETTE } from '@/domain/palette';
import type { SelectionRef } from '@/domain/types';
import type { BaseViewportProps } from '@/renderer/types';
import { simFrameBuffer } from '@/store/simBuffer';
import {
  CELL_SIZE,
  buildBeltsLayer,
  buildEnvironmentLayer,
  buildGridLayer,
  buildGroundBuildingsLayer,
  buildOverlayLayer,
  buildPipesLayer,
  buildPortsLayer,
  buildPowerLayer,
} from './drawHelpers';

const MIN_SCALE = 0.25;
const MAX_SCALE = 4.5;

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
  const dynamicLayerRef = useRef<Container | null>(null);
  const overlayRootRef = useRef<Container | null>(null);
  const hoverCellRef = useRef<[number, number] | null>(null);
  const userMovedCameraRef = useRef(false);

  // 最新 props 引用，避免事件监听器频繁重绑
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

    const currentLayout = propsRef.current.layout;
    const margin = 56;
    const contentW = currentLayout.width * CELL_SIZE;
    const contentH = currentLayout.height * CELL_SIZE;
    const scale = Math.max(
      MIN_SCALE,
      Math.min(
        MAX_SCALE,
        Math.min(
          (rect.width - margin * 2) / contentW,
          (rect.height - margin * 2) / contentH,
        ),
      ),
    );
    world.scale.set(scale);
    world.position.set(
      (rect.width - contentW * scale) / 2,
      (rect.height - contentH * scale) / 2,
    );
    userMovedCameraRef.current = false;
    propsRef.current.onZoomChange(Math.round(scale * 100));
  };

  const focusOnCell = (gx: number, gy: number) => {
    const host = hostRef.current;
    const world = worldRef.current;
    if (!host || !world) return;
    const rect = host.getBoundingClientRect();
    const targetScale = Math.max(world.scale.x, 1.35);
    world.scale.set(targetScale);
    const cx = (gx + 0.5) * CELL_SIZE;
    const cy = (gy + 0.5) * CELL_SIZE;
    world.position.set(
      rect.width / 2 - cx * targetScale,
      rect.height / 2 - cy * targetScale,
    );
    userMovedCameraRef.current = true;
    propsRef.current.onZoomChange(Math.round(targetScale * 100));
  };

  // 1. 初始化 PixiJS 8 Application 与原生指针缩放/拖拽交互
  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;

    let disposed = false;
    const app = new Application();
    const dynamicGraphics = new Graphics();

    const screenToGrid = (clientX: number, clientY: number): [number, number] | null => {
      const world = worldRef.current;
      if (!world) return null;
      const rect = host.getBoundingClientRect();
      const sx = clientX - rect.left;
      const sy = clientY - rect.top;
      const wx = (sx - world.position.x) / world.scale.x;
      const wy = (sy - world.position.y) / world.scale.y;
      const gx = Math.floor(wx / CELL_SIZE);
      const gy = Math.floor(wy / CELL_SIZE);
      const cur = propsRef.current.layout;
      if (gx < 0 || gy < 0 || gx >= cur.width || gy >= cur.height) return null;
      return [gx, gy];
    };

    const hitTest = (gx: number, gy: number): SelectionRef | null => {
      const { layout: cur, layers: curLayers } = propsRef.current;
      const flat = gy * cur.width + gx;
      const pipeFit = cur.pipeFittingAt[flat];
      const pipeSeg = cur.pipeSegmentAt[flat];
      const groundB = cur.groundBuildingAt[flat];
      const beltSeg = cur.groundBeltAt[flat];

      // 管道专注模式下优先选中高架管道与物流件
      if (curLayers.pipeFocus && curLayers.pipe) {
        if (pipeFit !== -1) return { type: 'building', index: pipeFit };
        if (pipeSeg !== -1) return { type: 'pipe', index: pipeSeg };
        if (groundB !== -1) return { type: 'building', index: groundB };
        if (beltSeg !== -1) return { type: 'belt', index: beltSeg };
        return null;
      }

      if (curLayers.pipe && pipeFit !== -1) {
        return { type: 'building', index: pipeFit };
      }
      if (curLayers.ground && groundB !== -1) {
        return { type: 'building', index: groundB };
      }
      if (curLayers.pipe && pipeSeg !== -1) {
        return { type: 'pipe', index: pipeSeg };
      }
      if (curLayers.ground && beltSeg !== -1) {
        return { type: 'belt', index: beltSeg };
      }
      return null;
    };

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

      const cell = screenToGrid(e.clientX, e.clientY);
      const prev = hoverCellRef.current;
      if (
        (cell === null && prev === null) ||
        (cell !== null && prev !== null && cell[0] === prev[0] && cell[1] === prev[1])
      ) {
        return;
      }
      hoverCellRef.current = cell;
      rebuildOverlay();

      if (!cell) {
        propsRef.current.onHover(null);
      } else {
        const cur = propsRef.current.layout;
        const flat = cell[1] * cur.width + cell[0];
        const bIdx =
          cur.pipeFittingAt[flat] !== -1
            ? cur.pipeFittingAt[flat]
            : cur.groundBuildingAt[flat];
        propsRef.current.onHover({
          x: cell[0],
          y: cell[1],
          buildingIndex: bIdx !== -1 ? bIdx : null,
          beltIndex: cur.groundBeltAt[flat] !== -1 ? cur.groundBeltAt[flat] : null,
          pipeIndex: cur.pipeSegmentAt[flat] !== -1 ? cur.pipeSegmentAt[flat] : null,
        });
      }
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!dragging) return;
      dragging = false;
      if (host.hasPointerCapture(e.pointerId)) {
        host.releasePointerCapture(e.pointerId);
      }
      if (!moved && e.button === 0) {
        const cell = screenToGrid(e.clientX, e.clientY);
        if (!cell) {
          propsRef.current.onSelect(null);
        } else {
          propsRef.current.onSelect(hitTest(cell[0], cell[1]));
        }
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

      // 兼容 macOS 触控板高频小幅滚轮、双指捏合（ctrlKey）与传统离散鼠标滚轮
      let dy = e.deltaY;
      if (e.deltaMode === 1) dy *= 16;
      else if (e.deltaMode === 2) dy *= 100;
      dy = Math.max(-100, Math.min(100, dy));
      const sensitivity = e.ctrlKey ? 0.0075 : 0.0016;
      const factor = Math.exp(-dy * sensitivity);
      const newScale = Math.max(MIN_SCALE, Math.min(MAX_SCALE, oldScale * factor));
      if (Math.abs(newScale - oldScale) < 1e-5) return;

      const wx = (mx - world.position.x) / oldScale;
      const wy = (my - world.position.y) / oldScale;
      world.scale.set(newScale);
      world.position.set(mx - wx * newScale, my - wy * newScale);
      userMovedCameraRef.current = true;
      propsRef.current.onZoomChange(Math.round(newScale * 100));
    };

    const rebuildStatic = () => {
      const staticRoot = staticRootRef.current;
      if (!staticRoot) return;
      staticRoot.removeChildren().forEach((c) => c.destroy({ children: true }));
      const p = propsRef.current;
      staticRoot.addChild(buildGridLayer(p.layout));
      if (p.layers.power) {
        staticRoot.addChild(buildPowerLayer(p.layout));
      }
      if (p.layers.environment) {
        staticRoot.addChild(buildEnvironmentLayer(p.layout));
      }
      if (p.layers.ground) {
        staticRoot.addChild(
          buildGroundBuildingsLayer(p.layout, p.itemMap, p.layers.pipeFocus),
        );
        staticRoot.addChild(buildBeltsLayer(p.layout, p.layers.pipeFocus));
      }
      if (p.layers.pipe) {
        staticRoot.addChild(buildPipesLayer(p.layout, p.layers.pipeFocus));
      }
      if (p.layers.ports) {
        staticRoot.addChild(buildPortsLayer(p.layout, p.topology, p.layers));
      }
    };

    const resizeObserver = new ResizeObserver(() => {
      if (appRef.current && host) {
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
      dynamicLayerRef.current = dynamicLayer;
      overlayRootRef.current = overlayRoot;

      // 预留 60fps 模拟帧渲染钩子：静态阶段 active=false 零开销跳过
      app.ticker.add(() => {
        if (!simFrameBuffer.active) return;
        dynamicGraphics.clear();
        const zone = propsRef.current.layout.baseDef.zone;
        for (const item of simFrameBuffer.cellItems) {
          if (item.zone !== zone) continue;
          const cx = (item.x + 0.5) * CELL_SIZE;
          const cy = (item.y + 0.5) * CELL_SIZE;
          dynamicGraphics
            .circle(cx, cy, item.channel === 'pipe' ? 3 : 4)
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

      // 首次初始化完成后同步重绘当前场景并自动适配视角
      rebuildStatic();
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
      dynamicLayerRef.current = null;
      overlayRootRef.current = null;
    };
  }, []);

  // 2. 场景或图层开关变更时重绘静态图层
  useEffect(() => {
    const staticRoot = staticRootRef.current;
    if (!staticRoot) return;
    staticRoot.removeChildren().forEach((c) => c.destroy({ children: true }));

    staticRoot.addChild(buildGridLayer(layout));
    if (layers.power) {
      staticRoot.addChild(buildPowerLayer(layout));
    }
    if (layers.environment) {
      staticRoot.addChild(buildEnvironmentLayer(layout));
    }
    if (layers.ground) {
      staticRoot.addChild(
        buildGroundBuildingsLayer(layout, itemMap, layers.pipeFocus),
      );
      staticRoot.addChild(buildBeltsLayer(layout, layers.pipeFocus));
    }
    if (layers.pipe) {
      staticRoot.addChild(buildPipesLayer(layout, layers.pipeFocus));
    }
    if (layers.ports) {
      staticRoot.addChild(buildPortsLayer(layout, topology, layers));
    }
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
