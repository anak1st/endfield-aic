# TODO — 当前执行清单

> 只记“还要做什么、按什么次序做”。完整审计明细见 `HANDOVER.md`，设计说明见 `docs/design/`。
> 每轮推进后更新；完成的事项压成一行，不再逐条归档。

最后更新：2026-12-14

---

## 一、下一批优先：Rust 后端、仿真与工程债务（Batch 2）

### P. `aic-sim` 仿真正确性（影响存档可续跑与物理规则）

- [ ] **P1 储罐与暗管存档往返**：储液/储气罐恢复不再按固态过滤清空，并补运行时物态校验（液罐拒气、气罐拒液）；暗管运行/外部源/恢复统一 8 槽口径
- [ ] **P2 断电终止拍与关闭热能池**：断电终止拍先判供电再发区域资源（避免 `tick` 未自增却双发资源）；`current_power_generation` 跳过 `disabled` 热能池；断电/禁用环境发射器停止生效
- [ ] **P3 静默丢料与校验边界**：暗管搬运/外部源、机器产物写入（含 `max_output_slots` 预检）、反应釜多新产物槽位累加预检；校验接入区域/基地 `building_limits` 与 `u16` 防溢出检查，配套回归测试

### R. `aic-blueprint` 与 `aic-planner` 正确性

- [ ] **R1 蓝图旋转与抓取修复**：修复 `Blueprint::rotate_cw`（同时旋转 `placement.rot` 与多格矩形占地）及 `capture` 地面/高架管道同格 ID 覆盖，补充非 4×90° 回归测试
- [ ] **R2 规划器收敛与规则一致性**：外层 32 轮不收敛返回错误；环境维持遵守 `disabled_recipes` 与 `building_limits`；显式 `recipe_overrides` 不被副产专属短路；修正极小正目标阈值与共享腔室 BOM `ceil`

### Q. `aic-server`、`aic-data`、`desktop` 与工程基建

- [ ] **Q1 服务端边界收口**：`/api/blueprints` 按地区错误隔离不再整体 500；蓝图解析/校验移入 `spawn_blocking` 并按 mtime 缓存与返回 `layout_rev`；收紧 CORS 并去除 404 本机绝对路径泄漏
- [ ] **Q2 数据热路径与 CLI 修复**：`CATALOG.item/building/recipe` 改用 `index()` 做 $O(1)$ 查找；修正 `aic-cli` 把 `Some(0.0)` 资源上限误显为“不限”的 Bug；评估 `ts-rs` 自动生成前端 TS 类型
- [ ] **Q3 桌面壳与工作区工程化**：消除 `desktop/tauri.conf.json` 重复打包 `web/dist`；`Cargo.toml` 统一 `[workspace.dependencies]`（消除 `serde` 版本漂移）；将 `catalog-check` 接入 `just check`

---

## 二、前端产品深化（Batch 3+）

### D. 蓝图库与编辑器深化

- [ ] **D1 蓝图真实缩略图**：基于实际基地布局生成轻量迷你预览图，替代统一网格占位图标
- [ ] **D2 蓝图搜索与排序**：蓝图库内支持按地区/名称筛选与最近打开
- [ ] **D3 蓝图编辑器交互设计**：先完成产品与交互方案（编辑命令、undo/redo、草稿与保存边界），再开放「编辑」模式

### E. 知识探索：合成链与图鉴三子页

- [ ] **E1 合成链数据层**：`domain/recipeChain.ts` 产出上游树、全部产出路线、共享节点去重与循环标记
- [ ] **E2 合成链弹窗与入口**：`features/chain/ChainDialog.tsx`（左树右详情、展开/收起、以某物品为根），接入物品与配方视图
- [ ] **E3 图鉴三子页**：在现有「建筑 / 物品」基础上补齐「配方」子页与筛选联动
- [ ] **E4 组件与端到端回归测试**：补充路由跳转、Esc 逐层返回、实体弹窗栈的交互测试

### F. 计划页与产线图（中后期）

- [ ] **F1 计划页入口与配置表单**：从 ESC 主菜单开放 `/plan`，接入 `POST /api/plan` 与规划报告
- [ ] **F2 计划产线图**：`PlanResult.decisions`、图布局选型、多路径对比与实时仿真接入

---

## 三、刚完成（Batch 1 前端全量清债与体验精修）

- 2026-12-14 前端架构收口与体验精修：
  - 基于后端永驻统一路由（`/`、`/blueprints`、`/blueprints/:region/:zone`、`/gallery`、`/settings`）与共享 `PageHeader`（左上角返回锚点统一对齐）
  - 重做地平线风格全屏磁贴 `MainMenuOverlay`，接入 `@radix-ui/react-dialog` / `@radix-ui/react-popover` 替换全部手写弹层，建立统一 motion token 与全局 `prefers-reduced-motion`
  - 蓝图库与图鉴右侧侧边栏改为永远常驻且默认不自动选首项，新增工业终端待机空态 `PanelEmptyState`
  - 拆分 `workspaceStore` 为 `galleryStore` + `blueprintViewStore`；修复 `blueprintStore` 并发加载与刷新竞态、刷新假成功、快捷键修饰键与 `pipeFocus` 串扰、`BuildingRecipeSection` 模式过滤、`geometry.ts` 索引与越界回绕、`TopDownViewport` 悬停整层重建/WebGL 异常兜底与画布 HUD 遥测（坐标/角度/缩放）
  - 统一 `BuildingIcon` 防裂图并恢复 5 个磁盘已有建筑图标；消除 `<aside>` 嵌套、接通 BOM 与建筑头实体弹窗跳转、迁移 `PathDetail` 至 `KVGrid`；新增全局 `ErrorBoundary` 与 `ViewportGuard`；清理废弃依赖与死代码，补齐 `types.ts` 漂移字段
