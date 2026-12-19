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
├── main.tsx                # 应用入口脚本（React 根节点挂载）
├── app/                    # App、路由、外壳、全屏主菜单、返回逻辑与错误边界
├── generated/              # 构建期导出的游戏静态数据（不入库）
├── domain/                 # 无 React/DOM/网络依赖的领域逻辑
│   ├── model/              # 静态数据、会话、规划与实体引用类型
│   ├── catalog/            # 生成数据的加载与查询索引
│   ├── layout/             # 几何、拓扑、图层与路径运动
│   ├── production/         # 配方、阵列与合成树规则
│   ├── game/               # 存档列表、路径占用等运行态纯逻辑
│   └── view/               # 展示标签、颜色、筛选与列表状态
├── services/               # 与外部通信的基础设施
│   ├── http/               # 按业务域拆分的 HTTP 接口与公共请求客户端
│   └── gameTransport.ts    # WebSocket 连接与回执
├── store/                  # Zustand 状态仓库与非响应式实时帧缓冲
├── engine/                 # PixiJS 2D 视口、图层绘制、相机与矢量建筑预览
├── features/               # 跨页面复用的功能模块（实体弹窗、配方卡、横向合成树、共用图层弹层）
├── pages/                  # 一级页面（游戏主舞台、存档管理、图鉴、蓝图库与预览、配方分析、设置）
└── ui/                     # 通用基础界面组件
```

## 目录归属约定

- `domain/` 不引入 React、Zustand、网络或浏览器存储，只保留类型与纯计算逻辑；HTTP 接口归 `services/http/`，实时帧缓冲归 `store/simBuffer.ts`；
- 多个页面共用的业务组件放进 `features/`，单页面私有的子组件留在对应 `pages/` 子目录；
- 依赖方向保持 `app → pages → features → ui`、`pages/features → store → services → domain`、`engine → domain`；`ui/` 可被任意界面层使用；
- 普通模块使用 `lowerCamelCase.ts`，React 组件使用 `PascalCase.tsx`，hook 使用 `useXxx.ts`，Zustand 仓库使用 `xxxStore.ts`；类型按业务域命名，不使用泛化的 `types.ts` 或单文件 `api.ts`。

## 常用命令（仓库根目录执行）

```bash
just setup       # 安装 web 与 desktop 依赖并下载字体
just web         # 启动前端开发服务器（另开终端跑 just server）
just web-check   # 类型检查 + ESLint + Vitest 单测
just web-build   # 打包生成 web/dist/
```
