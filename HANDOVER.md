# 交接说明

> 更新时间：2026-12-14（前端结构全面审计与游戏化无顶栏骨架重构）。
> 设计说明见 `docs/`，执行清单见 `TODO.md`；本文直面问题，不藏技术债，按优先级列出全部历史遗留与待解决项。

---

## 一、现状与新目标结构

前端已从「后台工具壳层（顶栏 + 底栏 + 首页即蓝图列表）」切换为**游戏化无顶栏布局**：

```text
BrowserRouter（配合 aic-server / Vite 原生 SPA 回退；后端仿真永远常驻，切页不暂停）
├── /                            游戏主舞台（干净全屏，无顶栏、无全局底栏）
│   ├── 左上角 ESC 按钮 / Esc 键 → 全屏磁贴主菜单（地平线风格大小框格，不占 URL）
│   └── 右侧「蓝图」按钮 → /blueprints
├── /blueprints                  全屏蓝图库（图标网格；点击图标后右侧展开基础信息侧栏）
├── /blueprints/:region/:zone    全屏蓝图预览与编辑页（避免双 WebGL 画布共存，支持刷新/侧键返回）
├── /gallery                     图鉴全屏页（共用 PageHeader + 筛选条 + 网格 + 侧栏）
└── /settings                    设置全屏页（共用 PageHeader + 数据刷新与运行概况）

全局顶层覆盖层（不占 URL）：
├── MainMenuOverlay     ESC 全屏磁贴主菜单
├── EntityDialog        实体详情弹窗（物品 / 配方 / 设备导航栈）
└── AssetZoomOverlay    图鉴素材大图灯箱
```

---

## 二、全面体检：全部历史遗留与技术债（按次序）

### P0｜结构与交互缺陷（影响正确性与可用性）

1. **自研覆盖层仍未统一抽象（无焦点陷阱、无进出场动画、无统一 Portal 容器）**
   - `MainMenuOverlay`、`EntityDialog`、`AssetZoomOverlay` 各自管理 Portal 与遮罩；
   - `ViewportHud` 的图层浮层与 `ui/Select` 仍是自绘 popover（Esc 已做捕获期拦截避免穿透），下一批建议引入 `@radix-ui/react-dialog` / `@radix-ui/react-popover` 统一焦点陷阱、焦点归还与进出场动画。
2. **缺少全局 ErrorBoundary 与最小可用视口守卫（G2）**
   - PixiJS 初始化失败、WebGL 上下文丢失或运行期异常会导致整页白屏；
   - Tauri 窗口设置了 `min_inner_size(960, 640)`，但浏览器端没有最小视口拦截提示。
3. **缺少前端组件 / 交互回归测试**
   - `web/tests/` 只有纯函数单测（路由、覆盖层状态、图鉴筛选、几何、配方），没有 React 组件测试或 Playwright E2E，Esc 逐层退出、蓝图两层全屏切换、实体弹窗栈未自动回归。

### P1｜状态所有权与数据流债务

4. **`workspaceStore` 仍是混合大仓库（待继续拆分）**
   - 本轮已剥离 `blueprintOpen` 到 `overlayStore` 并删除无人读取的死状态 `hover` / `zoomPercent`；
   - 但 `workspaceStore` 仍同时混合「图鉴筛选/选中（`gallery*`）」与「蓝图画布视图状态（`layers` / `selection` / `traceEnabled` / `viewRotation` / `cameraCommand`）」，后续应拆为 `galleryStore` 与 `blueprintViewStore`。
5. **`blueprintStore` 存在模块级可变单例与刷新竞态**
   - `regionsPromise` 与 `loadSequence` 写在 store 外部模块作用域；
   - `loadRegions(true)` 强制刷新时会直接清空 `activeRegionId` / `activeZone` / `layout` / `topology`，若用户正打开蓝图预览，刷新后画布直接变空且不会自动重拉当前基地；
   - `regionCache` 只增不减，服务端尚无 `layout_rev` / mtime 版本校验（对应 TODO Q4）。
6. **`BlueprintPage` 独立挂载兜底**
   - `/blueprints/:region/:zone` 已接入原地 `onRetry` 重试，不再强制 `window.location.reload()`；未传回调时的回退仍保留兜底。
7. **`simFrameBuffer` 预留空壳在每帧空转**
   - `engine/TopDownViewport.tsx` 渲染 ticker 每帧都在检查 `simFrameBuffer.active`，而当前完全没有实时仿真接入；属轻量预留，但接入 WebSocket 前需确认接口契约不漂移。

### P2｜UI 细节、动效与一致性债务

8. **动画体系与 motion token 缺失**
   - 蓝图两层全屏悬浮层、主菜单、实体弹窗、灯箱、侧边栏滑出均无进出场动画与 presence 机制；
   - 过渡时长散落在组件内（150/160/200ms），`prefers-reduced-motion` 只覆盖 `.aic-fade-swap`。
9. **蓝图图标不是真实缩略图**
   - 蓝图库里每个蓝图目前以工业网格底纹 + 矢量符号占位展示，未按基地实际布局生成迷你缩略图（Canvas / SVG）。
10. **语义标签与局部交互不一致**
    - `SidePanel` 本身是 `<aside>`，内部 `InspectorPanel` / `BaseOverview` / `AssetDetailDrawer` 再次渲染 `<aside>`，存在 `<aside>` 嵌套；
    - `BaseOverview` 中的「实建设备 BOM」列表项不可点击打开 `EntityDialog`，与图鉴/建筑详情的实体互跳口径不一致；
    - `BlueprintEditorOverlay` 顶栏与 `BaseOverview` 侧栏顶部重复展示当前基地名称与 `region / zone`；
    - `ViewportHud` 文档与历史设计曾依赖底部状态栏显示缩放比例与视图旋转角度，去掉全局 `StatusBar` 后，旋转角度 / 缩放比例 / 悬停格坐标需要在画布 HUD 内重新找合适位置呈现（而不是把死状态塞回全局 store）。
11. **历史文档与注释漂移**
    - `docs/design/06-entity-navigation.md`、`docs/03-review.md`、`web/README.md` 与部分旧组件注释仍残留对 `TopBar`、`StatusBar`、`HashRouter`、`HomePage`、`catalogStore` 的过时描述，需要在后续功能稳定后统一清扫。

### P3｜前后端边界与引擎遗留（跨端债务，详见 `TODO.md` Q/P 节）

12. **服务端边界未收口（Q3–Q7）**
    - **Q3**：单个蓝图文件损坏会导致 `/api/blueprints` 整体 500，缺少地区级错误隔离；
    - **Q4**：无 mtime 缓存与 `layout_rev`，同步 IO 直接跑在 async handler 中；
    - **Q5**：`CorsLayer::permissive()` 需在写接口落地前收回同源；
    - **Q6**：`web/src/domain/geometry.ts` + `topology.ts`（约 1,056 行）与 Rust 后端双实现，存在规则漂移风险；
    - **Q7**：`web/src/domain/types.ts` 手抄 Rust serde 结构并已发生字段漂移（`BuildingDef.placement`、`RegionSave.runtime` 未镜像），应评估 `ts-rs` 自动生成。
13. **仿真与规划内核 P0/P1（详见 `docs/03-review.md` 第七节）**
    - 储液/储气罐存档恢复丢内容、暗管 8 槽 vs 恢复 4 槽、暗管搬运出口满未回滚、设备产物写入缺 `max_output_slots` 预检、断电终止拍资源重复补给、热能池关闭仍计发电等。

---

## 三、本轮已完成（骨架与视觉对齐收口）

- **统一路由边界（基于后端永驻前提）**：`Main.tsx` 改用 `BrowserRouter`；`App.tsx` 与 `shell/routes.ts` 统一承载 `/`（游戏主页）、`/blueprints`（全屏蓝图库）、`/blueprints/:region/:zone`（全屏蓝图预览与编辑）、`/gallery`（图鉴）、`/settings`（设置），避免双 WebGL 画布共存并支持多开与原生后退。
- **壳层与覆盖层收口**：删除 `TopBar`、`StatusBar`、`SettingsMenu`、`pages/home/*`；`overlayStore` 精简为仅管理 `menuOpen`；统一 `ui/layers.ts` z-index 阶梯与 `Shell.tsx` 自顶向下 Esc 调度；清理 `workspaceStore` 死状态 `hover` / `zoomPercent` / `blueprintOpen`。
- **统一页头与视觉精修**：
  - 新增 `ui/PageHeader.tsx`（固定 `h-12`、控件统一 `h-7`、统一左上返回与标题对齐），全部全屏功能页共用；
  - `shell/MainMenuOverlay.tsx` 改为全屏地平线风格磁贴框格布局（顶栏与 12 列网格同宽对齐、无重复返回入口、底行独立紧凑行高）；
  - `pages/game/GamePage.tsx`（干净游戏主舞台 + 左上 ESC 按钮 + 右侧蓝图按钮）、`pages/blueprint/BlueprintLibraryPage.tsx`、`pages/blueprint/BlueprintEditorPage.tsx`、`pages/gallery/GalleryPage.tsx`、`pages/settings/SettingsPage.tsx` 全部对齐。

---

## 四、建议下一批推进顺序

1. **统一覆盖层原语与动效（P0 + P2）**：引入 `@radix-ui/react-dialog`（及 popover/select 评估），统一焦点陷阱、presence 动画、motion token、Esc 与 `AssetZoomOverlay` / `ViewportHud` 协作，解决嵌套 `<aside>` 与画布内坐标/角度 HUD 显示。
2. **前端健壮性（P0 + P1）**：加全局 ErrorBoundary、最小视口提示（G2）、拆分 `workspaceStore` 为 `galleryStore` + `blueprintViewStore`、修 `blueprintStore` 刷新重置画布问题、补组件与交互测试。
3. **主舞台与蓝图体验深化**：真实蓝图缩略图生成、蓝图编辑器交互设计、`BaseOverview` BOM 实体互跳、图鉴三子页（新增配方子页）与合成链（B1–B3）。
4. **后端边界与仿真 P0（P3）**：按 `TODO.md` 的 P1–P3 与 Q3–Q7 推进。

---

## 五、工作约定

1. 改文件前通读全文；发现历史妥协与技术债直接记录，不静默打补丁。
2. 注释、终端输出、错误信息与测试断言统一中文；注释专注当前文件本身。
3. 不擅自 commit；提交采用 Conventional Commits + 中文标题 + 空行 + 中文要点，提交前执行 `just check`。
