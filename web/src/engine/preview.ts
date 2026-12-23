/**
 * 素材图鉴「结构图」离屏渲染快照生成器。
 *
 * 全局仅懒初始化单个离屏 PixiJS 8 渲染器，复用与蓝图画布完全一致的 `sprites/` 与 `primitives.ts`
 * 矢量绘制管线，将任意 `BuildingDef` 离屏导出为透明背景高清 PNG Data URL 并永久缓存。
 */

import { Container, Graphics, type Renderer, autoDetectRenderer } from 'pixi.js';
import {
  type ResolvedBuilding,
  type ResolvedPath,
  getLogisticsInfo,
  isPipeLayerBuilding,
} from '@/domain/layout/geometry';
import type { BuildingDef } from '@/domain/model/catalog';
import { CELL_SIZE, drawPathSegment } from './layers/primitives';
import {
  createBuildingSprite,
  createLogisticsFittingSprite,
} from './sprites';

const PREVIEW_SIZE = 256;
const PREVIEW_PADDING = 18;

const previewCache = new Map<string, string>();
let rendererPromise: Promise<Renderer> | null = null;
let renderQueue: Promise<void> = Promise.resolve();

function getOffscreenRenderer(): Promise<Renderer> {
  if (!rendererPromise) {
    rendererPromise = autoDetectRenderer({
      width: PREVIEW_SIZE,
      height: PREVIEW_SIZE,
      backgroundAlpha: 0,
      antialias: true,
      resolution: 2,
    }).catch((err) => {
      rendererPromise = null;
      throw err;
    });
  }
  return rendererPromise;
}

/** 构造 0° 标准朝向的合成建筑对象，用于复用真实画布矢量绘制逻辑。 */
function makeSyntheticBuilding(def: BuildingDef): ResolvedBuilding {
  const mode = def.modes[0] ?? 'normal';
  const logistics = getLogisticsInfo(def);
  return {
    index: 0,
    placement: { kind: def.id, pos: [0, 0], rot: 0, mode },
    def,
    x: 0,
    y: 0,
    width: def.width,
    height: def.height,
    rot: 0,
    mode,
    disabled: false,
    isPipeLayer: isPipeLayerBuilding(def),
    hasPipePort: def.ports.some((p) => p.kind === 'pipe'),
    unpowered: false,
    logisticsKind: logistics?.kind ?? null,
    logisticsChannel: logistics?.channel ?? null,
    ports: def.ports
      .filter((p) => p.mode === null || p.mode === mode)
      .map((p, portIndex) => ({
        portIndex,
        x: p.x,
        y: p.y,
        dir: p.dir,
        kind: p.kind,
        flow: p.flow,
        slot: p.slot,
      })),
  };
}

/** 为传送带与管道构造一段 2×2 直段+圆角拐弯示例，直观展示带面/玻璃管与转角箭头。 */
function createSamplePathSprite(channel: 'belt' | 'pipe'): Graphics {
  const seg: ResolvedPath = {
    index: 0,
    channel,
    segment: {
      pts: [
        [0, 0],
        [0, 1],
        [1, 1],
      ],
      in: 'north',
      out: 'east',
    },
    cells: [
      { x: 0, y: 0, dirIn: 'north', dirOut: 'south' },
      { x: 0, y: 1, dirIn: 'north', dirOut: 'east' },
      { x: 1, y: 1, dirIn: 'west', dirOut: 'east' },
    ],
  };
  const g = new Graphics();
  drawPathSegment(g, seg, channel, 1);
  return g;
}

/** 根据 `BuildingDef` 离屏渲染并返回 2D 结构图 Data URL（内置内存缓存）。 */
export function renderBuildingVectorPreview(def: BuildingDef): Promise<string> {
  const cached = previewCache.get(def.id);
  if (cached) return Promise.resolve(cached);

  return new Promise<string>((resolve, reject) => {
    renderQueue = renderQueue
      .then(async () => {
        const hit = previewCache.get(def.id);
        if (hit) {
          resolve(hit);
          return;
        }

        const renderer = await getOffscreenRenderer();
        const stage = new Container();
        const synthetic = makeSyntheticBuilding(def);

        let graphic: Graphics;
        if (def.id === 'belt') {
          graphic = createSamplePathSprite('belt');
        } else if (def.id === 'pipe') {
          graphic = createSamplePathSprite('pipe');
        } else if (synthetic.logisticsKind !== null) {
          graphic = createLogisticsFittingSprite(
            synthetic,
            synthetic.logisticsChannel === 'pipe',
            1,
          );
        } else {
          graphic = createBuildingSprite(synthetic, 1);
        }

        stage.addChild(graphic);

        // 基于实际绘制包围盒（兼容水泵西侧接管、净水节点北侧伸出等外探结构）等比居中缩放
        const bounds = graphic.getBounds();
        const bw = Math.max(CELL_SIZE * 0.5, bounds.width);
        const bh = Math.max(CELL_SIZE * 0.5, bounds.height);
        const avail = PREVIEW_SIZE - PREVIEW_PADDING * 2;
        const scale = Math.min(avail / bw, avail / bh);

        const wrapper = new Container();
        wrapper.addChild(graphic);
        stage.destroy();
        wrapper.scale.set(scale);
        wrapper.position.set(
          PREVIEW_SIZE / 2 - (bounds.x + bounds.width / 2) * scale,
          PREVIEW_SIZE / 2 - (bounds.y + bounds.height / 2) * scale,
        );

        // 加入透明锚框确保提取画布严格保持 256×256 正方形居中
        const frame = new Graphics()
          .rect(0, 0, PREVIEW_SIZE, PREVIEW_SIZE)
          .fill({ color: 0x000000, alpha: 0 });
        const root = new Container();
        root.addChild(frame, wrapper);

        const dataUrl = await renderer.extract.base64({
          target: root,
          format: 'png',
        });

        // 仅释放容器壳，不销毁共享 `GraphicsContext`
        root.destroy({ children: true });
        previewCache.set(def.id, dataUrl);
        resolve(dataUrl);
      })
      .catch(reject);
  });
}

/** 同步读取已缓存的结构图 Data URL（未命中时返回 `null`）。 */
export function getCachedBuildingVectorPreview(
  buildingId: string,
): string | null {
  return previewCache.get(buildingId) ?? null;
}
