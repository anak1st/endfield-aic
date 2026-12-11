# Endfield AIC Web

面向终末地集成工业（AIC）的 2D 俯视蓝图检视器与可视化工作台前端，基于 `React 19` + `TypeScript` + `Vite 6` + `Tailwind CSS 4` + `Zustand 5` + `PixiJS 8`。

## 职责边界

- 通过 `/api/*` 消费 `aic-server` 暴露的原生静态目录与地区装配存档，前端独立完成几何展开、静态链路推导、图层显隐与视口渲染；
- 视口层通过统一的 `BaseViewportProps` 契约隔离渲染实现，当前落地 `renderer/topdown`（PixiJS 8 2D 俯视图），后续新增 3D 视口可直接复用全部上层 UI 与状态逻辑；
- 预留非响应式高频帧缓冲区 `simFrameBuffer`（`store/simBuffer.ts`），供后续接入 `WS /ws/sim` 实时 2Hz 推演并由渲染循环直读插值。

## 目录结构

```text
public/
└── assets/
    ├── icons/items/        # 128 项物品原始 256×256 .webp 图标（按内部 ID 命名）
    ├── icons/buildings/    # 60 项建筑原始 256×256 .webp 面板图标（按内部 ID 命名）
    └── topdown/reference/  # 建筑参考俯视贴图（供检视与后续自研重绘对照）
src/
├── main.tsx / App.tsx      # 入口、主布局与快捷键（F 归位 / Esc 取消 / P 管道专注）
├── api/client.ts           # `/api/*` HTTP 客户端
├── domain/                 # 领域类型、静态资源路径（assets）、旋转几何与覆盖解析（geometry）、静态链路（topology）与配色（palette）
├── store/                  # 全局工作台状态（workspaceStore）与非响应式仿真帧缓冲（simBuffer）
├── renderer/               # 视口契约（types）与 PixiJS 8 2D 俯视实现（topdown/）
└── components/             # 顶部栏（TopBar）、检视面板（InspectorPanel）、素材图鉴（AssetGalleryView）、状态栏（StatusBar）与基础 UI
```

## 本地开发与构建

```bash
# 首次安装依赖
pnpm install

# 启动本地开发（需在另一终端运行 `just server`）
pnpm dev

# 类型检查与生产构建（产物输出至 dist/，可供 aic-server --web-dir 或 desktop/ 打包使用）
pnpm typecheck
pnpm build
```
