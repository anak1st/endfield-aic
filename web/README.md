# Endfield AIC Web

终末地工业（AIC）的网页端与桌面内置界面，提供实时游戏主舞台、三层多存档管理、局内共享仓库、素材图鉴、蓝图库与 2D 俯视只读预览、横向合成树及产线配方分析。基于 React、TypeScript、Vite、Tailwind CSS、Zustand、Radix UI、PixiJS 与 React Flow。

## 职责分工

- 静态游戏定义由构建期导入 `src/generated/`（`items` / `buildings` / `recipes` / `regions`）；多存档、蓝图、产线规划与随包数据恢复通过 `aic-server` HTTP 接口交互，局内实时推演与控制通过唯一 `/api/session/ws` WebSocket 通道同步。
- 前端使用 `BrowserRouter` 管理全屏功能页，通过统一的实体弹窗与 ESC 全屏主菜单衔接跨页导航。
- 2D 俯视画布通过 `engine/types.ts` 的 `BaseViewportProps` 与上层业务隔离，相机与坐标换算集中在 `engine/camera.ts`，画布补间集中在 `engine/tween.ts`。

## 目录结构

```text
public/
├── assets/icons/           # 物品与建筑的 .webp 图标
└── fonts/                  # 自托管字体（不入库，由 scripts/fetch_fonts.py 下载）
src/
├── generated/              # 构建期导出的游戏静态数据（不入库）
├── domain/                 # 无 React/DOM 依赖的领域与传输模块（类型、几何、拓扑、配方索引、合成树、HTTP/WS 传输与帧缓冲）
├── store/                  # 全局与页面状态（实时游戏会话、蓝图数据、视图选项、图鉴、规划、弹窗栈）
├── engine/                 # PixiJS 2D 视口、图层绘制、相机与矢量建筑预览
├── features/               # 跨页面复用的功能模块（实体弹窗、配方卡、横向合成树、共用图层弹层）
├── shell/                  # 应用壳层、全屏主菜单、路由、接管提示与键盘返回调度
├── pages/                  # 一级页面（游戏主舞台、存档管理、图鉴、蓝图库与预览、配方分析、设置）
└── ui/                     # 通用基础界面组件
```

## 目录归属约定

- `domain/` 不引入 React 或 DOM 组件，承接纯领域逻辑以及 HTTP / WebSocket 客户端与运行态帧缓冲；
- 多个页面共用的业务组件放进 `features/`，单页面私有的子组件留在对应 `pages/` 子目录；
- 依赖方向保持 `pages → features → store → domain`，`ui/` 可被任意层使用。

## 常用命令（仓库根目录执行）

```bash
just setup       # 安装 web 与 desktop 依赖并下载字体
just web         # 启动前端开发服务器（另开终端跑 just server）
just web-check   # 类型检查 + ESLint + Vitest 单测
just web-build   # 打包生成 web/dist/
```
