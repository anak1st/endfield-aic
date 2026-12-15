# TODO — 进度与下一步路线图

本文件是项目唯一的进度与待办清单；架构、游戏模式与界面规范见 [docs/README.md](./docs/README.md)。

---

## 一、实时游戏主线（`/` 主舞台）

> 详细交互、状态机与分阶段口径见 [docs/design/06-game-mode.md](./docs/design/06-game-mode.md)。

- [ ] **Phase 2 · 设备实时详情与运行态控制**
  - 单击画布设备弹出实时运行态详情（当前配方、进度条、各槽物品数量、运行状态灯）
  - 接入运行态控制：启停开关、切模式、选品配置、从共享总仓手动塞料/取料
- [ ] **Phase 3 · 单件建造与物流连线**
  - 底部横向设备与物流快捷栏；放置模式（`R` 旋转、幽灵预览、连续放置）
  - 传送带与管道正交拖拽铺设（`R` 切换弯折方向）、自动分流/汇流/跨桥与基础撤销/重做
- [ ] **Phase 4 · 生产报表与历史曲线**
  - 服务端汇总实际 1 分钟速率、三档历史曲线（60m / 24h / 7d，按需将 `RegionHistory` 拆分为展示数据与采样检查点）与已运行设备的理论满载速率
  - 前端提供全物品产耗对比表与三档趋势曲线视图
- [ ] **Phase 5 · 批量选择与游戏内蓝图联动**
  - `X` 划选进入批量选择态，长按已勾选组进入操控态（整体移动、`R` 旋转、`C`/`V` 复制粘贴、`D` 删除并保护协议核心）
  - 接入 `Blueprint::capture` / `stamp`，支持在游戏内框选生成用户蓝图与放置已有蓝图
- [ ] **Phase 6 · 表现与架构收口**
  - 2Hz → 60fps 传送带平滑插值与设备状态微动效
  - 为实体引入稳定 `EntityId`，逐步改为服务端权威连通下发

---

## 二、视觉、数据与前端体验

- [ ] **2D 俯视结构图完善**：继续补全建筑独立核心机芯矢量，并让建筑产物角标更清晰地呈现当前配方（见 [docs/design/03-visual-and-map.md](./docs/design/03-visual-and-map.md)）
- [ ] **武陵外围资源带核查与建图（暂缓）**：待能绘制自然地图后，再核对武陵 5 座基地周边水体、酸液池与气井配额，并支持自然资源点与外置净水节点
- [ ] **农业环境条件建模**：把水蒸气提供的湿润环境与息壤气提供的息壤环境接入农田生长规则；当前只完成了气体散布与环境定义
- [ ] **前端状态与交互打磨**
  - 为桌面端 `desktop/tauri.conf.json` 配置显式 CSP 策略
  - `gameStore` 按需进一步拆分存档 CRUD 与会话状态并消除单一 `actionBusy` 串扰
  - 四张分析表列定义收口为 `Column[]` 配置
  - 页面返回来源改用 React Router `location.state` 替代全局 `entryOrigin`；补齐 Radix `Select` / `Tabs` 完整键盘与无障碍语义；按需拆分偏大的 `SavesPage` / `BlueprintLibraryPage` 并统一 `AssetDetailDrawer` 命名

---

## 三、后端内核重构储备（低紧迫度）

- [ ] **`aic-sim` 设备契约与记账收敛**：用 `LedgerEvent` / `Meter` 取代贯穿 tick 的 `measure: bool`，收紧 `SimWorld` 公开可变字段并统一 `ValidationReport` 以 `issues` 为唯一事实源
- [ ] **`aic-planner` 求解与展示解耦**：拆分纯数值 `PlanSolution`、类型化 `TreeDraft` 与中文 presenter，`EffectiveRules::build` 与 `single_pass` 拆为显式阶段，拆分 `GraphNodeKind::ExternalOrUnmet`
- [ ] **`aic-blueprint` 与 `aic-data` 局部清理**：`capture` 改用 `Rect`、`StampOptions` 收敛为策略枚举；为 `aic-data` 配方表提供默认值构造辅助减少样板字段
- [ ] **测试夹具复用**：抽取共享建筑构造 builder 与类型化断言，减少 `mechanics.rs` 等大测试文件里的重复字面量与中文文案耦合

---
