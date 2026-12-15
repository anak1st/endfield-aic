# TODO — 进度与下一步路线图

本文件是项目唯一的进度与待办清单；架构、游戏模式与界面规范见 [docs/README.md](./docs/README.md)。

---

## 一、实时游戏主线（`/` 主舞台）

> 详细交互、状态机与分阶段口径见 [docs/design/06-game-mode.md](./docs/design/06-game-mode.md)。

- [x] **Phase 0 · 运行时与三层多存档基建**
  - `aic-game` 独立承接三层本地多存档（`SaveStore`，整档 fail-closed、按 `(session_id, state_rev)` 维护最新指针）、三档生产历史桶（`RegionHistory`）、单人实时多地区会话（`GameSessionManager`）与生命周期事务门面（`GameRuntime`）
  - `aic-server` 收口为薄 HTTP + WebSocket 壳（单连接接管关闭码 `4001 superseded`、保存冲突 `409`、本机 `Origin` 校验）
- [x] **Phase 1 · 活的基地视图、存档管理与共享仓库**
  - 游戏开始界面、实时 2Hz 主舞台画布（LOD 图标/色块在途物品、设备状态灯、悬浮 HUD）、独立 `/saves` 多存档时间线页、局内合并背包的共享仓库大弹窗与手动调节、ESC 全屏主菜单、未保存保护与桌面退出收口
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
- [ ] **武陵外围资源带核查与建图**：实机核对武陵 5 座基地周边水体、酸液池与气井配额，后续支持在基地外围带绘制自然资源点与外置净水节点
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

## 四、接续 agy 会话的遗留与实机核对（2026-12-15）

> agy 会话在 17:02 检查门禁时被中断；其未完成的评审建议已并入本文第二、三节，以下是接续核对时新增的记录。

- [x] **设备槽位规则已确认**：`MachineSlotLayout` 仍按「同设备同模式在全部配方中所需的最大槽位数」落表；提纯机气体模式 1 个输出槽、气体反应炉 2 个输出槽保留（参考仓库的 2 / 1 差异以配方推导为准）。
- [x] **给水器与拆解机的配方/槽位补全**：给水器补 2 条 `0.5s` 倾倒销毁配方；拆解机改为仅 `Normal` 模式，槽位 `1 固入 → 1 固出 + 1 流出`，补 4 条现有溶液瓶拆解配方；净水节点按「3 个进污口满速处理 `360/min`」的销毁装置简化，不留输出口。
- [x] **反应池槽位与并发通道拆分**：`BuildingRole::Reactor` 拆出 `shared_slots`（基础 5 / 扩容 8），`max_channels` 只表示并发通道数（基础 4 / 扩容 8）；反应池输出改为必须显式配置选品。
- [x] **全量设备测试**：`crates/aic-sim/tests/catalog_devices.rs` 覆盖全部设备模式的编译行为、每条候选配方的产物结算，以及反应池共享槽位、并发通道与输出选品映射；`tick/transfer.rs` 单测覆盖「未选品不出料」。
- [x] **校验问题分三级**：`IssueSeverity` 增加 `Info`，`ValidationReport` 同步输出 `infos`；反应池未配置输出选品时给出提示（不影响运行），CLI 也会显示提示行。
- [x] **阵列转化周期由数据驱动**：`FormationPhaseRule.period_secs` 已接入仿真结算，不再写死 10 秒。
- [ ] **槽位过滤器升级**：当前槽位布局只用 `solid` / `fluid` 两档计数，不表达单槽物品过滤（液/气分槽、白名单槽等）。若后续实机数据出现同模式下的过滤差异，再升级为带过滤域的槽位组模型。
- [ ] **审计遗留问题（待确认）**：`activation_inputs` 按单路激活通道 `6/min` 记录（最多 5 路并行 `30/min`），规划按每台最低 1 路维持计；`pump_acid_mk2` 与 `pump_fluid` 保持拆分且酸泵兼容抽清水；参考仓库的 `powerOutput` 单位注释、默认优先级两处差异、环境气体 4 种、每基地设备上限与地区设备白名单，均尚待实机核对或纳入范围确认。
