# Endfield AIC Web

面向终末地集成工业（AIC）的 2D 俯视蓝图检视器与可视化工作台前端，基于 `React 19` + `TypeScript` + `Vite 6` + `Tailwind CSS 4` + `Zustand 5` + `PixiJS 8`。

## 职责边界

- 通过 `/api/*` 消费 `aic-server` 暴露的原生静态目录与地区装配存档，前端独立完成几何展开、静态链路推导、图层显隐与视口渲染；
- 视口层通过统一的 `BaseViewportProps` 契约（`engine/types.ts`）隔离渲染实现，当前落地 `engine/TopDownViewport.tsx`（PixiJS 8 2D 俯视图），后续新增 3D 视口可直接复用全部上层 UI 与状态逻辑；
- 相机（平移 / 缩放 / 视图旋转）与坐标换算集中在 `engine/camera.ts`，画布补间收敛在 `engine/tween.ts`；视图旋转按正交步进切换，且暂不改变蓝图数据；
- 预留非响应式高频帧缓冲区 `simFrameBuffer`（`domain/simBuffer.ts`），供后续接入 `WS /ws/sim` 实时 2Hz 推演并由渲染循环直读插值。

## 目录结构

```text
public/
└── assets/                 # 本地检视素材（暂由 .gitignore 忽略，不入库）
    ├── icons/items/        # 128 项物品原始 256×256 .webp 图标（按内部 ID 命名）
    ├── icons/buildings/    # 60 项建筑原始 256×256 .webp 面板图标（按内部 ID 命名）
    └── topdown/reference/  # 建筑参考俯视贴图（供检视与后续自研重绘对照）
src/
├── Main.tsx                # 挂载入口
├── App.tsx                 # 应用壳层装配（一级视图交叉淡入、全局快捷键）
├── engine/                 # PixiJS 视口：camera / interaction / tween / layers / sprites / preview
├── domain/                 # 纯 TS 领域层（types / geometry / topology / palette / catalog / api / simBuffer）
├── shell/                  # 顶栏、底栏与全局工作台状态（workspaceStore）
├── pages/                  # 一级视图页面（blueprint/ 蓝图工作区、gallery/ 素材图鉴）
└── ui/                     # 无业务基础 UI 原语（Button / Tabs / SidePanel / Tooltip 等）
```

## 命名约定

- 组件文件当前统一采用 **PascalCase** 且与导出组件同名（如 `SidePanel.tsx` 导出 `SidePanel`），纯逻辑模块使用 camelCase；如需调整先对齐再统一替换；
- 纯逻辑模块 `.ts` 使用 **camelCase**（如 `camera.ts`、`workspaceStore.ts`、`buildingLayer.ts`）；
- 目录按职责分层（`engine/` 渲染、`domain/` 领域、`shell/` 壳层、`pages/` 页面、`ui/` 基础原语），不按文件大小写分目录。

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
