# 交接说明

> 更新时间：2026-12-14（Batch 1 前端 + Batch 2 Rust 后端全量技术债清扫完成）。
> 执行清单见 `TODO.md`，界面结构见 `docs/design/07-ui-system.md`。

---

## 一、当前架构总览

后端仿真永远常驻，前端为轻状态实时视图客户端：

```text
BrowserRouter（配合 aic-server / Vite 原生 SPA 回退）
├── /                            游戏主舞台（干净无顶栏，左上 ESC 入口 + 右侧蓝图入口）
├── /blueprints                  全屏蓝图库（图标网格 + 永远常驻右侧栏，默认待机空态，支持单区错误隔离）
├── /blueprints/:region/:zone    全屏蓝图预览与编辑页（画布 + HUD 遥测 + 常驻检视面板）
├── /gallery                     全屏图鉴页（统一页头筛选 + 网格 + 永远常驻右侧栏，默认待机空态）
└── /settings                    全屏设置页（本地蓝图刷新与运行概况）

全局跨页面覆盖层（基于 Radix Dialog，不占 URL）：
├── MainMenuOverlay              ESC 地平线风格全屏磁贴主菜单（含交错入场动效）
├── EntityDialog                 实体详情弹窗（Esc 逐层出栈、焦点陷阱与焦点归还）
└── AssetZoomOverlay             图鉴素材大图灯箱
```

---

## 二、本轮已完成的两大批次清债

### Batch 1：前端全量清债与体验精修
- 统一路由与共享 `PageHeader`（左上角返回锚点统一坐标）、地平线风格全屏磁贴 `MainMenuOverlay`、接入 `@radix-ui/react-dialog` / `@radix-ui/react-popover` 替换全部手写弹层、建立统一 motion token 与全站 `prefers-reduced-motion`。
- 蓝图库与图鉴右侧栏改为永远常驻且默认不选首项，新增 `PanelEmptyState` 待机空态并消除 `<aside>` 嵌套。
- 拆分 `workspaceStore` 为 `galleryStore` + `blueprintViewStore`；修复 `blueprintStore` 并发竞态与刷新假成功；补 `ErrorBoundary` 与 `ViewportGuard`；修复 `geometry` 索引错位/越界回绕、`TopDownViewport` 悬停整层重建与 WebGL 容错，补回 HUD 坐标/角度/缩放遥测；统一 `BuildingIcon` 防裂图并恢复 5 个已有图标。

### Batch 2：Rust 仿真、蓝图、规划器、游戏数据实机对齐、服务端与工程基建清债
- **`aic-sim`**：储液/储气罐存档往返保留液/气并补运行时物态校验；暗管统一对齐实机（`CONDUIT_BUFFER_CAP = 500`、`CONDUIT_MAX_SLOTS = 1`）；激活口改为实机 5 路并行 10s 消耗通道（缓冲 5，最低 `6/min`、不限速空烧 `30/min`）；新增数据驱动随机产出分支（`SimOptions::stochastic_seed`）支持辉铜气 50/50 真实概率压测与断点续跑一致；修复断电终止拍、关闭热能池发电、断电发射器残留、暗管/机器/反应釜静默丢料与 `base.building_limits`/`u16` 校验；清理 `DeviceBehavior` 死字段。
- **`aic-data` & `docs/game`**：`CATALOG.item/building/recipe` 改 `OnceLock` $O(1)$ 索引并导出 `PlacementScope`；补齐水驱矿机 `清水 x1` 输入、净水节点 `30 污水 → 1 壤晶废液` 配方、`2阶阵列·衡`（80% + 20% 返料）与暗管 `PlacementScope::Both`；四号谷地总仓上限改 `80,000`；移除 `max_pipe_logistics` 强校验并仅在 `docs/game/04-regions.md` 留参考记号；修正 `docs/game/` 与代码差异。
- **`aic-blueprint`**：修复 `rotate_cw` 同步更新 `placement.rot` 与多格矩形占地变换；修复 `capture`/`from_factory` 中暗管与同格管道配件 ID 冲突。
- **`aic-planner`**：外层 32 轮不收敛返回 `CycleNotConverged`；环境维持遵循 `disabled_recipes` 与 `building_limits`；显式 `recipe_overrides` 不被副产专属短路；新增最小正目标速率校验（`1e-4`）；清理死错误变体。
- **`aic-server` / `aic-cli` / 工程**：`aic-server` 落地 `BlueprintCache`（mtime/`layout_rev` 指纹缓存）、`spawn_blocking`、`/api/blueprints` 地区错误隔离、回环 CORS 收紧与去除 404 本机路径泄漏；修复 `aic-cli` 把 `Some(0.0)` 资源上限错显为“不限”与溢出/CRLF 检查；根 `Cargo.toml` 统一 `[workspace.dependencies]`；`desktop` 过滤空 `AIC_DATA_DIR`。

---

## 三、后续方向

当前技术债主干已基本清零，后续可专注产品功能推进（见 `TODO.md`）：
1. **知识探索**：合成链数据层与弹窗（`E1–E2`）、图鉴补「配方」子页（`E3`）。
2. **蓝图体验深化**：真实缩略图（`D1`）、搜索排序（`D2`）、编辑器交互设计（`D3`）。
3. **产线计划工作台**：从 ESC 主菜单开放 `/plan` 并接入 `POST /api/plan` 与产线图（`F1–F2`）。
