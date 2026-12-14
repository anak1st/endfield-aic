# Endfield AIC Web

面向终末地集成工业（AIC）的 2D 俯视蓝图检视器与可视化工作台前端，基于 `React 19` + `TypeScript` + `Vite 6` + `Tailwind CSS 4` + `Zustand 5` + `PixiJS 8` + `React Router 8`。

## 职责边界

- 静态定义由 `src/generated/`（items / buildings / recipes / regions）在构建期导入；地区装配存档通过 `/api/blueprints` 获取，前端独立完成几何展开、静态链路推导、图层显隐与视口渲染；
- 一级页面（主界面 / 图鉴）由 hash 路由承载；蓝图在主界面内以预览弹窗打开，地区、基地、图鉴子页与实体栈属于页内上下文，留在状态层；
- 视口层通过统一的 `BaseViewportProps` 契约（`engine/types.ts`）隔离渲染实现，当前落地 `engine/TopDownViewport.tsx`（PixiJS 8 2D 俯视图），后续新增 3D 视口可直接复用全部上层 UI 与状态逻辑；
- 相机（平移 / 缩放 / 视图旋转）与坐标换算集中在 `engine/camera.ts`，画布补间收敛在 `engine/tween.ts`；视图旋转按正交步进切换，且暂不改变蓝图数据；
- 预留非响应式高频帧缓冲区 `simFrameBuffer`（`domain/simBuffer.ts`），供后续接入 `WS /ws/session` 实时 2Hz 推演并由渲染循环直读插值。

## 目录结构

```text
public/
├── assets/                 # 静态素材（图标入库；字体不入库）
│   ├── icons/items/        # 128 项物品原始 256×256 .webp 图标（按内部 ID 命名）
│   └── icons/buildings/    # 256×256 .webp 面板图标（按内部 ID 命名；净水节点等无建造图标）
└── fonts/                  # 自托管字体（MiSans / JetBrains Mono，由 scripts/fetch_fonts.py 下载）
src/
├── generated/              # 构建期导入的静态定义（items / buildings / recipes / regions，不入库）
├── Main.tsx                # 挂载入口
├── App.tsx                 # 应用壳层装配（一级视图交叉淡入、全局快捷键）
├── engine/                 # PixiJS 视口：camera / interaction / tween / layers / sprites / preview
├── domain/                 # 纯 TS 领域层（types / geometry / topology / recipes / gallery / layers / palette / catalog / catalogData / api / simBuffer）
├── store/                  # 状态所有权：blueprintStore（地区与基地）/ workspaceStore（视图状态）/ entityNavStore（弹窗栈）
├── features/               # 跨页面复用的业务视图（entity/ 弹窗与三视图、recipe/ 配方卡与列表）
├── shell/                  # 壳层：Shell、TopBar、StatusBar、SettingsMenu、routes
├── pages/                  # 页面：home/ 主界面与蓝图预览、blueprint/ 画布、gallery/ 素材图鉴
├── ui/                     # 无业务基础 UI 原语（Button / Tabs / SidePanel / Section / Tooltip 等）
└── tests/                  # 纯函数单测（Vitest）
```

## 目录归属与拆分取向（当前阶段，可随演进调整）

1. **`domain/` 只放纯逻辑**：不 import React、不读写 DOM，可独立单测；几何展开、拓扑推导、配方索引与协议解码优先放这一层。
2. **`features/<name>/` 是跨页面复用的业务视图切片**，优先在同时满足以下两条时建立：
   - 有两个及以上页面消费者；
   - 内部包含多个组件或自身交互状态。
3. **依赖方向**：`pages → features → store → domain`，`ui` 可被任意层使用。数据与视图状态都在 `store/`，壳层不再持有业务状态，因此 `features/` 不需要反向引用 `shell/`。
4. **单页面专用视图一般留在 `pages/` 对应子目录**，出现第二个消费者时再上提；不预建空目录。
5. **体量取向**：组件文件明显变长或目录文件数明显增多时，按「容器 / 卡片 / 子视图 / 纯函数」拆分，保持一眼能看出入口；不机械卡行数与文件数。

> 规划中的切片与各自归档位置见 [../docs/design/04-runtime-boundary.md](../docs/design/04-runtime-boundary.md)。

## 命名约定

- 组件文件当前统一采用 **PascalCase** 且与导出组件同名（如 `SidePanel.tsx` 导出 `SidePanel`），纯逻辑模块使用 camelCase；如需调整先对齐再统一替换；
- 纯逻辑模块 `.ts` 使用 **camelCase**（如 `camera.ts`、`workspaceStore.ts`、`buildingLayer.ts`）；
- 目录按职责分层（`engine/` 渲染、`domain/` 领域、`features/` 共享业务视图、`shell/` 壳层、`pages/` 页面、`ui/` 基础原语），不按文件大小写分目录。

## 本地开发与构建

以下任务都在仓库根目录执行，由根目录 `justfile` 统一编排：

```bash
# 首次准备：安装依赖并补齐字体（desktop/ 一并安装）
just setup

# 启动本地开发（需在另一终端运行 `just server` 提供 /api/*）
just web

# 类型检查 + ESLint + 单测
just web-check

# 生产构建（产物输出至 web/dist/，可供 aic-server --web-dir 或 desktop/ 打包使用）
just web-build
```

以上任务等价于在 `web/` 内执行对应的 `pnpm` 脚本；只跑单项时也可直接执行 `pnpm typecheck` / `pnpm lint` / `pnpm test` / `pnpm build`。

`src/generated/` 由 `just web` / `just web-build` 自动生成且不入库；单独刷新运行隐藏任务 `just catalog`，核对是否过期用 `just catalog-check`。

字体文件不纳入 Git：`web/public/fonts/` 由 `scripts/fetch_fonts.py` 下载生成（MiSans + JetBrains Mono），`just setup` / `just web` / `just web-build` 会自动补齐；换机器或清理后重新执行即可。
