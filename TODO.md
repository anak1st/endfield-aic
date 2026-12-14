# TODO — 当前执行清单

> 只记“还要做什么、按什么次序做”。完整审计与进展见 `HANDOVER.md`，设计说明见 `docs/design/`。
> 每轮推进后更新；完成的事项压成一行，不再逐条归档。

最后更新：2026-12-14

---

## 一、下一阶段：产品能力深化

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

## 二、遗留低优架构项（按需排期）

- [ ] **T1 类型自动生成（`ts-rs`）**：评估用 `ts-rs` 从 Rust 自动生成 `web/src/domain/types.ts` 并纳入 `just check`
- [ ] **T2 布局/拓扑单源化**：等未来服务端实时会话落地时，由服务端随 `layout_rev` 下发编译后的连通结果，收掉前端复刻实现
- [ ] **T3 规划器共享腔室离散上限**：多配方共享反应釜腔室时的 BOM `ceil` 与连续/离散上限进一步对齐
- [ ] **T4 桌面打包与 CI**：核对 `desktop/tauri.conf.json` 静态产物双份体积与 GitHub Actions CI 配置

---

## 三、刚完成（Batch 1 & Batch 2 全量清债）

- 2026-12-14 **Batch 2（Rust 后端、仿真、规划器、游戏数据实机对齐与工程债全清）**：
  - `aic-sim`：修复储液/储气罐存档恢复清空与运行时物态校验；暗管对齐实机（单端 500 容量、1 种流体/气体）；实现激活口 5 路并行 10s 消耗通道（`6~30/min`，不限速空烧 30/min）；新增数据驱动 `SimOptions::stochastic_seed` 支持辉铜气 50/50 真实概率分支压测与无损断点续跑；修复断电终止拍、关闭热能池发电、断电发射器残留、暗管/机器/反应釜静默丢料与 `building_limits`/`u16` 校验，补全回归测试
  - `aic-data` & `docs/game`：补齐水驱矿机 `清水 x1` 输入、净水节点 `30 污水 → 1 壤晶废液` 配方、`2阶阵列·衡`（80% + 20% 返料）与暗管 `PlacementScope::Both`；四号谷地总仓上限改 `80,000`；移除 `max_pipe_logistics` 强校验并在文档保留参考记号；`CATALOG` 热路径改 `OnceLock` $O(1)$ 索引并同步修正全部文档口径
  - `aic-blueprint`：修复 `rotate_cw` 同步更新 `placement.rot` 与多格占地矩形变换；修复 `capture`/`from_factory` 暗管与高架物流件同格 ID 覆盖，补全 90°/180°/270° 回归测试
  - `aic-planner`：外层 32 轮不收敛返回 `CycleNotConverged`；环境维持遵守 `disabled_recipes` 与 `building_limits`；显式 `recipe_overrides` 不被副产专属短路；增加最小正目标速率校验；清理死错误变体并补回归测试
  - `aic-server` / `aic-cli` / 工程：服务端实现 `/api/blueprints` 地区错误隔离、mtime/`layout_rev` 缓存、`spawn_blocking`、回环 CORS 收紧与去路径泄漏（前端蓝图库同步展示单区降级错误）；修复 `aic-cli` `0.0` 资源上限误显“不限”与溢出检查；`Cargo.toml` 统一 `[workspace.dependencies]`，`desktop` 修复空 `AIC_DATA_DIR`
- 2026-12-14 **Batch 1（前端全量清债与体验精修）**：统一路由与 `PageHeader`、地平线磁贴主菜单、Radix Dialog/Popover 与 motion token、常驻侧栏待机空态、状态拆分与渲染性能修复
