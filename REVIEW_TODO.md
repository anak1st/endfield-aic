# Endfield AIC 全仓审查、底层重构与下半程工程化方案（`REVIEW_TODO`）

> 基准：基于当前代码库现状（2026-12-14 至 2026-12-18 期间涉及的全部代码、注释、前端界面与文档），面向「前 50% 只读/仿真 → 后 50% 操作/修改」的中场架构收口。
> 全文按 **执行进度看板 → 一、现状诊断 → 二、重构与架构方法 → 三、执行顺序** 组织。

---

## 执行进度看板（5 组批次）

| 批次 | 主题 | 状态 | 提交 | 关键交付与跟进项 |
| :---: | :--- | :---: | :---: | :--- |
| **第 1 组** | 官方术语统一与数据/逻辑/前端错漏收口 | ✅ 已完成 | `a945c4f` | 删除 `GasKind` 统一 `EnvironmentKind`；官方术语改名（`明阵/晦阵/衡阵/阶数/阵列区`）；抽取 `formation.rs`、`arrays.rs` 宏生成、`PortKind::accepts` 消重；修复准入口误显外部供料、激活速度合并、Badge `formation`、小屏 Dock 居中与文档同步。 |
| **第 2 组** | 物理内核边界加固、显式离队事件与统一高度碰撞 | ✅ 已完成 | `175932d` | 单槽漏桶激活 `activation_energy`（清理旧字段）；Phase C 物流后补结算消除满槽假阻塞；显式 `departed_items` 与 `node_passed_total` 消除阵列重影；统一 `HeightRange::overlaps` 单表碰撞；侧栏环境状态移入运行通道上方通栏展示。 |
| **第 3 组** | 统一观测层 `SessionTelemetry`（去抖 + 永久配方 + 停滞诊断 + `Median-3`） | ✅ 已完成 | 本组提交 | `StableState<T>` 全局去抖；单通道永久配方（含 `last_recipe` 存档 + 动态配方立即覆盖）+ 反应池有界永久（上限 6 + LRU）；`ChannelHaltReason` 精确停滞与缺料标红；`RateWindow`（20 拍 + `Median-3`）；阵列通道迁至后端粘性观测，根治「明阵列的运行通道会闪烁」。 |
| **第 4 组** | 下半程后端编辑地基 | ⬜ 待开始 | — | 稳定 `EntityId`；拆分 `runtime.rs` / `graph.rs` / `validate.rs`；新建 `aic-game/src/editor/`（`EditTransaction` / `UndoStack` / 两档热改）；Rust → TS 协议类型自动生成；共用 `init_logging`、桌面 `--port 0`、`CreateSaveParams` 收口。 |
| **第 5 组** | 前端编辑骨架与大文件拆分 | ⬜ 待开始 | — | 拆分 `savesStore` / `gameSessionStore` / `editorStore`；`TopDownViewport` 拆出 `ViewportController` + 纯 TS `CanvasTool`；拆分 `simItemsLayer.ts` 与 `GameDeviceRuntimePanel.tsx`。 |

### 实机测试反馈记录

- [x] **明阵列的运行通道会闪烁**（第 2 组实机验证反馈，第 3 组已定位并修复）：原因为前端 `GameFormationPanel.tsx` 仅按当前拍 `cellItems` 中是否还有未转化原料猜测配方，4 阶明阵 100% 转化当拍区内无未转化原料、以及稀疏带段空档都会导致通道卡片反复消失重现；现已迁至后端 `FormationZoneTelemetry`，将已转化产物一并计入在场、按完整转化周期（10s）保持运行态并以永久粘性通道下发 `FormationFrame.channels`。

---

## 目录

- [第一部分：现状诊断（代码、底层机制、界面、文档与架构适配度）](#第一部分现状诊断代码底层机制界面文档与架构适配度)
  - [一、全仓横向体检总览](#一全仓横向体检总览)
  - [二、数据层与游戏规则现状（`aic-data` & `docs/game`）](#二数据层与游戏规则现状aic-data--docsgame)
  - [三、仿真内核、规划器与蓝图现状（`aic-sim` / `aic-planner` / `aic-blueprint`）](#三仿真内核规划器与蓝图现状aic-sim--aic-planner--aic-blueprint)
  - [四、游戏会话、服务端与桌面壳现状（`aic-game` / `aic-server` / `desktop`）](#四游戏会话服务端与桌面壳现状aic-game--aic-server--desktop)
  - [五、前端领域层、画布引擎、页面与视觉文案现状（`web`）](#五前端领域层画布引擎页面与视觉文案现状web)
  - [六、设计文档与 `TODO.md` 现状](#六设计文档与-todomd-现状)
  - [七、底层边界问题的本质：紧耦合卡点模型下的系统性抖动](#七底层边界问题的本质紧耦合卡点模型下的系统性抖动)
  - [八、当前架构对下半程“操作与修改”的适配度评估](#八当前架构对下半程操作与修改的适配度评估)
- [第二部分：重构与工程化方法（目标架构与具体设计）](#第二部分重构与工程化方法目标架构与具体设计)
  - [九、总纲：物理层 / 观测层 / 渲染层三层解耦](#九总纲物理层--观测层--渲染层三层解耦)
  - [十、方法 1：物理层消除伪断档（单槽漏桶 + 紧边界时序审计）](#十方法-1物理层消除伪断档单槽漏桶--紧边界时序审计)
  - [十一、方法 2：用“显式离场事件 + 转化时序对齐”根治阵列重影](#十一方法-2用显式离场事件--转化时序对齐根治阵列重影)
  - [十二、方法 3：统一观测层 `SessionTelemetry`（全局状态去抖 + 永久配方展示与精确停滞诊断 + `Median-3` 实时吞吐）](#十二方法-3统一观测层-sessiontelemetry全局状态去抖--永久配方展示与精确停滞诊断--median-3-实时吞吐)
  - [十三、方法 4：下半程编辑地基（`EntityId` + 两档热编辑 + `EditTransaction` + 协议自动生成）](#十三方法-4下半程编辑地基entityid--两档热编辑--edittransaction--协议自动生成)
  - [十四、方法 5：模块拆分、代码收口与视觉/文档统一](#十四方法-5模块拆分代码收口与视觉文档统一)
- [第三部分：执行顺序（分阶段落地路线图）](#第三部分执行顺序分阶段落地路线图)
  - [十五、四阶段推进顺序（先止血 → 固底层 → 搭编辑轨 → 跑下半程）](#十五四阶段推进顺序先止血--固底层--搭编辑轨--跑下半程)
  - [十六、长期维护铁律（防走回打补丁老路）](#十六长期维护铁律防走回打补丁老路)

---

# 第一部分：现状诊断（代码、底层机制、界面、文档与架构适配度）

## 一、全仓横向体检总览

| 维度 | 现状判断 | 核心事实 |
| :--- | :--- | :--- |
| **底层架构底盘** | **稳健** | `aic-data` 静态 O(1) 索引、`aic-sim` 扁平数组与三阶段 Tick、`aic-game` 单一所有者 `GameActor`、`web` 绕过 React 的 `simFrameBuffer`、本机 `127.0.0.1` sidecar 交付壳，底盘经得起演进。 |
| **文件与函数粒度** | **偏臃肿（高危）** | 出现 8 个 700–1500 行的全能单文件：`runtime.rs` (1498)、`graph.rs` (1484)、`restore.rs` (1041)、`validate.rs` (972)、`GameDeviceRuntimePanel.tsx` (956)、`gameStore.ts` (820)、`TopDownViewport.tsx` (810)、`simItemsLayer.ts` (716)。 |
| **重构彻底度与统一度** | **半迁移残留多** | “气体环境 vs 阵列”拆分和“高度碰撞模型”迁移均未收尾干净，留下冗余枚举、双胞胎复制代码、旧双层网格残留、前后端双写与做法割裂。 |
| **边缘运行与视觉稳定** | **存在结构性毛刺** | `6/min` 边缘激活断气导致环境/阵列闪烁；阵列原地转化触发前端离场重影；20 拍盒式滑动窗在相位抖动下跳变 `0/6/12` 与超上限读数。 |
| **前端视觉与文案** | **底子好，细节裂** | 亮色工程机能主题、开始页与 ESC 主菜单高级克制；但英文前缀、单位、只读表单控件、小屏居中布局、跨页面重复胶水代码未统一。 |
| **文档与注释** | **偏啰嗦、历史味重** | 多处注释与代码已脱节；设计/玩法文档掺杂大量“不再 XX / 本轮搁置 / 不写 XX 文字”的过程辩解口令，且多篇文档重复描述同一细节并已漂移。 |

---

## 二、数据层与游戏规则现状（`aic-data` & `docs/game`）

1. **`EnvironmentKind` 与 `GasKind` 完全同构**：
   - `crates/aic-data/src/recipes/schema.rs` 中两个枚举的 4 个成员完全一致（`InertGas / AcidGas / WaterVapor / Xiragen`），还保留了互相转换函数；注释仍解释“避免把投影装进气体枚举”，但投影早已独立成 `FormationPhase`，属于半彻底重构遗留。
2. **阵列能力表仍寄居在 `environment.rs`，结构体与常量重复**：
   - `crates/aic-data/src/environment.rs` 一边强调“不把阵列叫环境”，一边继续把 `FormationEmitterDef` / `FormationDomainDef` / `FORMATION_DOMAINS` 写在 `environment.rs` 中；字段与 `EnvironmentEmitterDef` 完全同构，且 `FORMATION_EMITTERS_LIGHT` 与 `FORMATION_EMITTERS_DARK` 整段重复。
3. **虚拟阵列 `array_*` 伪装为 `1×1` 物理建筑**：
   - `crates/aic-data/src/buildings/functional.rs` 将 10 个虚拟阵列登记为 `width: 1, height: 1, height_range: HeightRange::FULL, placement: PlacementScope::Base, ports: PORTS_1X1_BELT`，迫使下游所有遍历 `CATALOG.buildings()` 的消费方都必须记得特判过滤 `BuildingRole::VirtualFormation`。
4. **`arrays.rs` 注释与实现不符且极度冗长**：
   - `crates/aic-data/src/recipes/machines/arrays.rs`（755 行）文件头宣称“各阶产出与返料比例均从 `FORMATION_RULES` 计算”，实际 20 条配方里的 `weight: 20 / 80 / 40 / 60` 全是手写硬编码，改规则需双处同步。
5. **小处卫生**：`crates/aic-data/src/recipes/schema.rs` 第 10–14 行 `use crate::recipes::RecipeId;` 被常量定义拆断。
6. **游戏文档矛盾与术语漂移**：
   - `docs/game/00-overview.md` 第 70 行写已支持点击查看设备实时状态，第 128 行「尚未实现」仍写“局内设备实时详情前端入口未接”；第 73–77 行缺失三级标题；第 104–105 行连续两条都叫 `**阵列**`。
   - `docs/game/07-production.md` 写“明息壤 / 明铜 / 晦息壤 / 晦铜 / 衡息壤 / 衡铜”，而 `docs/game/03-recipes.md` 与 `aic-data` 写的是“明状息壤 / 明状赤铜”等正式名。
   - “存档 / 存档槽 / 快照”在 `00-overview.md`、`10-saved-state.md`、`docs/design/07-saves.md` 间混用。
   - 玩法文档夹带代码符号与中英黑话（`RegionSave::new_blank_region`、`layout_rev`、`SimOptions::stochastic_seed`、“地区级 pools”）。

---

## 三、仿真内核、规划器与蓝图现状（`aic-sim` / `aic-planner` / `aic-blueprint`）

1. **碰撞校验停留在“旧双层网格 + 新高度范围”半迁移状态**：
   - `crates/aic-sim/src/factory/validate.rs`（972 行）仍按旧 `def.is_pipe_layer()` 拆成 `ground_grid` 与 `pipe_grid`，先各自判同表重叠，再在步骤 4 补判 `pipe_grid × ground_grid` 的 `collides_with`；注释仍残留“同层占地碰撞”“跨越许可冲突”。未来新增非管道悬空设备即刻失效。
2. **气体环境与阵列拆分产生大段“双胞胎复制代码”**：
   - `crates/aic-planner/src/environment.rs`（530 行）：`EnvironmentAllocation` / `FormationAllocation`、`EnvironmentShortfall` / `FormationShortfall`、`allocate_environment_demands` / `allocate_formation_demands`、`push_env_allocation` / `push_formation_allocation` 逐行对称复制，且两处各自 `building_limits.clone()` 独立扣减上限；文件一半篇幅在算阵列斜向链 DP（`formation_phase_emitters` / `chain_emitters`）。
   - `crates/aic-sim/src/tick/finish.rs`（第 26–91 行）：`renew_activations` 中 `EnvironmentEmitter` 与 `FormationEmitter` 两个分支近 60 行几乎完全重复。
3. **巨型单文件与超长函数堆积**：
   - `crates/aic-planner/src/graph.rs`（1484 行）：把 DAG 构建与多树视图构建混在同一文件，含 260/305/228 行巨型函数，且多处靠 `allow(clippy::too_many_arguments)` 压告警。
   - `crates/aic-sim/src/factory/validate.rs`（972 行）：`factory_validate`（285 行）与 `validate_building_config`（275 行）把所有校验塞在一起。
   - `crates/aic-sim/src/save/restore.rs`（1041 行）：`restore_single_device` 长达 286 行；文件头称“全部修复动作记录为可读中文告警”，实际函数并无告警返回通道。
4. **跨文件/跨 crate 重复小逻辑与硬编码兜底**：
   - `aic_data::PortKind::accepts(matter)` 已存在，但 `validate.rs` 另写了 `item_matches_port_kind`，`restore.rs` 另写了 `item_matches_channel`。
   - 旋转角校验与 `VirtualFormation` 拦截在 `aic-blueprint/src/model/validate.rs` 与 `aic-sim/src/factory/validate.rs` 各自手写。
   - `crates/aic-planner/src/formation.rs` 第 94–97 行缺输入时硬编码回退 `ItemId::Xiranite`。
   - `crates/aic-blueprint/src/scenario.rs` 的 `to_complete_save` 先构造 `RegionSave::new_blank_region`，改完 `bases` 后又丢弃原对象重新调用 `RegionSave::from_bases`。

---

## 四、游戏会话、服务端与桌面壳现状（`aic-game` / `aic-server` / `desktop`）

1. **`crates/aic-game/src/runtime.rs` 膨胀至 1498 行**：
   - 门面句柄 `GameRuntime`、18 个变体的 `Command`、`ActiveSession`、`RegionRuntime`、`WsConnection`、`GameActor` 全量业务分支及 `build_active_session` 全挤在一处。
2. **运行时细节缺口**：
   - `Command::StepTicks`（最多 1200 拍）直接在 Tokio 异步线程同步执行，未像磁盘读写一样走 `spawn_blocking`。
   - `RenameSave` 更新活跃存档 `active.save_name` 后未同步通知当前 WS 连接。
   - `CreateSaveParams` 将路径适配（`builtin_blueprints_dir`）与流程开关（`load / paused`）混在一起，允许非法组合 `paused=true, load=false`。
3. **服务端与桌面壳问题**：
   - `init_logging` 在 `crates/aic-server/src/main.rs`（第 110–160 行）与 `desktop/src/main.rs`（第 309–359 行）整段复制 50 行。
   - `desktop/src/main.rs` 的 `reserve_local_port()` 先绑定再释放端口，存在 TOCTOU 竞争。
   - 陈旧注释未同步：`aic-server/src/main.rs` 第 23 行 CLI `about` 仍写“只读领域数据接口服务”；`desktop/src/main.rs` 第 7 行称开发态回退“仓库根目录”，实际代码已是 `repo_root.join("data")`。
   - `aic-server/src/lib.rs` 的 `builtin_data_lock: RwLock<()>` / `config_lock: Mutex<()>` 为空元组守卫锁，依赖调用方自觉遵守。

---

## 五、前端领域层、画布引擎、页面与视觉文案现状（`web`）

1. **四座前端巨型文件，职责高度混杂**：
   - `web/src/pages/game/GameDeviceRuntimePanel.tsx`（956 行）：塞进 8 个解析 Rust serde 枚举的领域函数、160 行配置字段生成、只读假表单控件与进度条组件，还被 `GameFormationPanel.tsx` 反向 import 当组件库。
   - `web/src/store/gameStore.ts`（820 行）：把 WS 传输、会话视角/图层/相机、HUD/总仓、本地多存档 CRUD（含手写请求序号）、桌面退出能力 5 个域全揉在一起，且共用单一 `actionBusy` 串扰；文件头仍残留已删除的“权威保存版本”。
   - `web/src/engine/TopDownViewport.tsx`（810 行）：18 个 `useRef` 混杂 Pixi 初始化、指针拖拽、命中、旋转锁、ResizeObserver 去抖、图层重建与 FPS 同步。
   - `web/src/engine/layers/simItemsLayer.ts`（716 行）：混杂 16 个硬编码流体物品色表 `FLUID_ITEM_COLORS`、全局纹理与离屏取色缓存、在途插值/离场状态机、以及无关的「设备状态微灯」；且物品图标被 `Assets.load` 和 `new Image()` 重复加载两次。
2. **前后端规则双写与半重构残留**：
   - `web/src/domain/geometry.ts`（669 行）+ `topology.ts`（525 行）在 TS 重写了 Rust 的几何展开、端口旋转、阵列理论相位与拓扑；且 `geometry.ts` 仍把 `gas` 与 `projection` 混装在 `environmentRanges` 中。
3. **相似页面做法割裂与展示 Bug**：
   - 同一套“设备配置”在蓝图侧栏（`BuildingDetail.tsx`）用紧凑 `KVGrid`，在游戏侧栏（`GameDeviceRuntimePanel.tsx`）却画满屏灰色不能点的禁用态假控件，代码双写且字段名不统一（“配置物品” vs “出货物品/过滤物品”）。
   - `GameDeviceRuntimePanel.tsx` 第 300–316 行对**所有普通准入口**误渲染了「外部供料」下拉框；第 862–871 行的「激活速度」孤立在顶部，与第 903 行的「ACTIVATION // 激活」撕裂为两处。
   - `GameFormationPanel.tsx` 给阵列套用了 `variant="environment"`（紫色环境样式），且通过订阅 `tick` 再直读全局可变 `simFrameBuffer` 绕开 React 数据流。
4. **视觉文案与布局细节不统一**：
   - `ENVIRONMENT // 环境状态` 等英文装饰前缀与 `SettingsPage` / `SavesPage` 的纯中文风格分裂；桌面端窗口标题仍残留“集成工业检视终端”。
   - 单位格式不统一：`/ min` 与 `/min` 混用，功率读数与规格栏缺 `W`。
   - `GameBottomHud.tsx` 底部居中 `GameDeviceDock` 在小屏（`1024px`）展开侧栏时未重算水平中心，视觉偏右贴近侧栏。
   - 重复小工具：`formatSavedTime` / `formatTimestamp`、`layerCapabilitiesFor`、`formatWorldClock` 散落各处。

---

## 六、设计文档与 `TODO.md` 现状

1. **文档“补丁日志化”与防御式说教过重**：`docs/design/09-frontend.md`、`06-session.md`、`docs/game/00-overview.md`、`07-production.md` 塞满“不再 XX / 本轮搁置 / 不写 XX 文字 / 原来在 XX 移到这里”等过程辩解语，淹没主次，违背 `AGENTS.md` 四.5 共识。
2. **多份事实源重复与漏同步**：自动存档规则重复散落在 6 篇文档；`09-frontend.md` 漏列 `displayPrefs.ts`；`06-session.md` 的 `RegionRuntime` 字段清单漏列 `recent_channels` / `recent_activations`；`TODO.md` 残留大段 2026-12-18 已勾选 `[x]` 的详细设计规范。

---

## 七、底层边界问题的本质：紧耦合卡点模型下的系统性抖动

> **核心认识**：闪烁与跳变**不只存在于气体环境与阵列**，而是终末地 AIC「上下游精确卡点配平」游戏模型的共性问题（如 `30/min` 传送带直喂 `30/min` 设备、`6/min` 限流直喂 `6/min` 激活槽、热能池卡点续燃维持电网、满缓冲 `50/50` 边缘一出一进）。在 2Hz 离散拍下，任何一条上下游紧耦合链路上只要出现 ±1 拍相位差，都会在边界引爆闪烁、假阻塞或速率跳变。

以下把全系统的边界抖动按根因归为四类：

### 根因 1：离散实现人为放大抖动（伪断档 —— 必须在物理层根治）
1. **激活槽并行衰减吃掉早到余量**（`begin.rs:224-232`、`finish.rs:20-115`）：
   - `activation_channels: Vec<u32>` 最多 5 路并行每拍 `-1`。当 `6/min` 限流链到达间隔为 `19 拍, 21 拍`（长期精确 `6.000/min`）时，早到 1 拍变成 `[1, 20]`，下一拍并行 `-1` 变成 `[19]`——**早到的 1 拍余量被凭空吃掉**，随后晚到 1 拍必然断气 1 拍！连锁触发环境闪断、阵列掉层（撞上结算拍甚至掉产）、UI 闪 2 条重复通道、速度闪 `0/12`。
2. **准入口 10s 窗口突发（Burst-then-Silence）**（`begin.rs:164-172`）：
   - 准入口每 20 拍在 `tick % 20 == 0` 一次性刷新 `window_quota`，导致限流 `18/min`（3 件/10s）在前 3 拍瞬间连放 3 件，后 17 拍完全静默；这种人为脉冲簇会让下游紧耦合设备与测速窗反复经历“突发 → 饥饿”。（*需核对实机准入口是窗口突发还是均匀节拍放行。*）
3. **跨拍阶段错位导致卡点衔接误判**：
   - **电网与热能池换料衔接**：`refresh_power_grid` 在 Phase A 开头执行，若上一拍燃料燃尽、本拍 Phase B 新燃料刚送到、Phase C 才点火续燃，中间会在本拍被误判 1 拍断电；
   - **满缓冲 `50/50` 边缘阻塞抖动**：`advance_and_settle_devices`（Phase A 写入输出槽）跑在 `tick_transfer`（Phase B 抽走输出槽）之前。当输出槽稳定停在 `50/50` 且上下游速率严格相等时，Phase A 写入失败先标 `Blocked`（橙灯闪一下），Phase B 抽走 1 件变 `49`，下一拍 Phase A 才写入成功——**每周期白丢 1 拍且高频闪阻塞灯**。

### 根因 2：紧耦合模型天然存在的 1~2 拍瞬态空窗（真物理抖动 —— 物理保留、观测层统一防抖）
- 即使物理实现零缺陷，上下游经分流器轮询、汇流器竞争、随机产出、路径长度差或地区资源 `1/6` 余数累加后，满载设备两轮之间仍会偶发 1~2 拍的等料空窗（`Working ↔ Idle`）或缓冲让位（`Working ↔ Blocked`）。
- 目前只为配方通道单独补了 `RecentChannels`（60 秒历史），却没有区分“1~2 拍紧耦合衔接”和“真正停机”，也没有覆盖设备状态灯、环境/阵列展示、电网读数，导致**各处做法不统一、一边稳住了另一边还在闪**。

### 根因 3：阵列转化时新旧物品重叠 —— 前端帧间 diff 盲猜离场 + 视觉延后错位
- 位置：`crates/aic-sim/src/tick/finish.rs:311-354`、`web/src/engine/layers/simItemsLayer.ts:519-539`。
- 后端在 Phase C 原地替换物品 ID（冷却不变）；前端 `spawnDepartingItems` 看到末格 `current.item_id !== previous.itemId`，误判旧物品已离开末格，凭空生成一个旧物品离场幽灵，与原地转化后的新物品在同位置同速重叠滑行。
- 附加穿帮：前端整体延后 1 个移动周期（4 拍）显示，而后端在移动之后（Phase C）做转化，导致刚进首格（视觉还在阵列外）的物品提前变色、刚出末格（视觉还在阵列内）的物品不转化。

### 根因 4：10s 吞吐测速跳变 —— 刚性盒式窗拍频共振
- `RecentActivations`（以及未来传送带/管道 10s 测速）若直接用严格 20 拍盒式滑动窗，当脉冲周期与窗长共振（如 `6/min` 间隔 `19/21` 拍，或满载 `30/min` 传送带偶发 1 拍背压）时，会产生单拍 `6→0→6`、`6→12→6` 甚至超过物理上限的 `30→36→30` 假读数。

---

## 八、当前架构对下半程“操作与修改”的适配度评估

前 50% 是“只读 + 播放 + 分析”，后 50% 是“运行态控制 + 单件建造 + 拖拽铺带 + Undo/Redo + 批量变换 + 局内蓝图联动”。底盘本身合适，不需要重写，但存在 **6 个“只读时代够用、编辑时代必爆”的卡点**：

| 维度 | 适配度 | 下半程风险 |
| :--- | :---: | :--- |
| Rust 后端单所有者 `GameActor` + 本地 `127.0.0.1` 架构 | **高度适配** | 天然串行无锁竞争，本机 RPC 延迟 <1ms，无需引入 WASM。 |
| 无稳定 `EntityId`（靠坐标与数组下标寻址） | **不适配** | 移动/旋转/删除建筑会让运行态恢复、暗管配对、前端检视、观测缓存、撤销栈全线失联。 |
| 全地区重编 + 全量 `SessionSnapshot` 下发 | **半适配** | 改开关/选品不该触发整区重编与画布全量重建；拓扑修改需要单基地增量下发。 |
| 手工双写 1000 行 TS 协议类型与 1200 行前端几何 | **不适配** | 编辑期新增 20+ 种复杂命令与自动铺带规则，手工双写必漂移。 |
| `TopDownViewport` (810行) + `gameStore` (820行) 单体结构 | **不适配** | 浏览/放置/拖拽/框选/批量 5 种互斥工具态硬塞进去必爆成 2500 行面条代码。 |
| `runtime.rs` (1498行) 单文件承接所有命令 | **不适配** | 再叠加 15+ 编辑命令会彻底失控，必须把编辑引擎独立成子模块。 |

---

# 第二部分：重构与工程化方法（目标架构与具体设计）

## 九、总纲：物理层 / 观测层 / 渲染层三层解耦

```text
┌──────────────────────────────────────────────────────────────────────┐
│ 1. 物理仿真与编辑内核（aic-sim / aic-blueprint / aic-game::editor）    │
│    - 守恒离散模型（漏桶激活、单格 HeightRange 碰撞、稳定 EntityId）     │
│    - 物理事件当场 O(1) 记录（departed_items、node_passed_total）       │
│    - 统一编辑事务 EditTransaction（热态直改 vs 拓扑重编 + Undo/Redo）  │
├──────────────────────────────────────────────────────────────────────┤
│ 2. 会话观测与协议层（aic-game::session::telemetry & protocol）        │
│    - 纯读模型、不改物理（单通道上次配方可轻量持久化以对齐实机）         │
│    - 统一 RateWindow（20 拍窗 + Median-3 + 上限钳位）                 │
│    - 永久配方展示（单通道永久 + 反应池有界永久）+ 精确停滞原因诊断      │
│    - Rust → TS 协议类型自动生成，纳入 just check                       │
├──────────────────────────────────────────────────────────────────────┤
│ 3. 薄前端表现与交互层（web::engine / store / pages）                   │
│    - ViewportController + 插件式 CanvasTool 纯 TS 状态机               │
│    - 拆分 savesStore / gameSessionStore / editorStore                 │
│    - 直接消费权威事件与增量补丁，零帧间盲猜                            │
└──────────────────────────────────────────────────────────────────────┘
```

---

## 十、方法 1：物理层消除伪断档（单槽漏桶 + 紧边界时序审计）

**分界准则**：凡是会引起**真实掉产 / 真实断电 / 真实掉层**的离散伪断档，必须在 `aic-sim` 物理层根治；绝不用 UI 掩盖真实的物理产能损失。

### 1. 激活槽改为“单槽守恒漏桶”
将 `DeviceState.activation_channels: Vec<u32>` 替换为单一守恒整数 `activation_energy: u32`：

- **基本参数**：
  - 单件激活物注入能量 `UNIT_ENERGY = 20`（20 拍 = 10 秒，对应最低维持 `6/min`）；
  - 相位吸振余量 `SLACK = 2`；
  - 槽位上限 `MAX_ENERGY = 100`（对应最高 `5×` 消耗 = `30/min`）。
- **每拍消耗（Phase A）**：
  - `energy == 0`：未激活（气体散布机仅在此刻清空 `active_gas` 并允许换气）；
  - `energy ∈ [1, 22]`：本拍消耗 `1`（严格 `6/min`，完整吸纳 ±2 拍到达抖动，**早到余量不再被吃掉**）；
  - `energy > 22`：按档位或线性提升漏速直至 `5/拍`（例如 `23..=40 → 2`、`41..=60 → 3`、`61..=80 → 4`、`81..=100 → 5`，或连续定点比例漏速）。
- **每拍吸料（Phase C `renew_activations`）**：
  - 只要 `activation_energy + UNIT_ENERGY <= MAX_ENERGY` 且激活缓存有对应气体，就吞入 1 件、`activation_energy += 20`、`activation_consumed_total += 1`。
- **附带收益**：维持通道永远只有 **1 条**；`6/min` 限流带 `19/21` 拍抖动时 100% 持续激活；存档从变长 `Vec<u32>` 变为单整数。

### 2. 全链路紧边界时序逐项核查（不只针对环境）
对所有“上下游卡点衔接”做一次统一物理体检：
- **准入口节拍均匀化（待实机确认）**：核对游戏实机中准入口是“10s 开头突发放完 N 件”还是“按均匀间隔放行”；若是均匀放行，改为整数 Bresenham / 令牌桶均匀吐料（仍保持 10s 总量与 `1/6` 余数精确），从源头消除人为脉冲簇。
- **满缓冲 `50/50` 边缘出料与物流顺序**：评估在 `Phase B` 抽走输出槽空位后、允许本拍处于 `remaining_ticks == 0` 的到期通道顺带完成出料并进入下一轮（或在 `finish` 里对刚腾空的输出阻塞通道补结算一次），避免上下游同速满缓冲时每周期白丢 1 拍且闪阻塞灯。
- **热能池换料与电网判定**：核查“上一拍末烧完 → 本拍 Phase B 新电池到 → Phase C 续烧”是否被拍首 `refresh_power_grid` 误判 1 拍断电，确保紧耦合热能池在准点供料下零瞬断。

---

## 十一、方法 2：用“显式离场事件 + 转化时序对齐”根治阵列重影

1. **物理层直发离场事件（彻底删除前端盲猜）**：
   - 在 `aic-sim` 的 Phase B `transfer_step_node` 中，每当路径段尾格成功 `deliver_endpoint` 给下游设备或物流功能件时，记录一条 `DepartedItem { base_idx, channel, x, y, item_id }` 到本拍临时缓冲（每拍开始清空，不进存档）。
   - `SimFrame` 新增 `departed_items: Vec<DepartedItemFrame>`（仅过滤当前订阅基地，体积极小）。
   - 前端 `simItemsLayer.ts` 彻底删除 `spawnDepartingItems` 启发式对比，直接按 `frame.departed_items` 生成离场尾段动画。
2. **调整移动与阵列转化顺序（对齐 1 周期视觉延后）**：
   - 评估将 `settle_formation` 从 Phase C（移动之后）前移至 Phase B 之前（`Phase A 冷却递减/配方结算 → 阵列周期转化 → Phase B 物流推进 → Phase C 激活续期/设备开机/储存箱上传`）。
   - 数学吞吐与 5 格停留拍数完全等价，同时视觉上“物品停在 5×5 阵列格心内完成变身 → 紧接着滑出阵列”，不再出现“还没跨进阵列框就提前变色”的穿帮。

---

## 十二、方法 3：统一观测层 `SessionTelemetry`（全局状态去抖 + 永久配方展示与精确停滞诊断 + `Median-3` 实时吞吐）

在 `aic-game/src/session/telemetry/` 合并现有 `channel_memory.rs` 与 `recent_activation.rs`，**用一套通用机制覆盖全系统所有上下游耦合对象**（不针对单个设备或单个系统打补丁）：

### 1. 统一状态迟滞去抖器（`StableState<T>`）—— 覆盖全系统瞬态抖动
- 紧耦合产线天然存在 1~2 拍的上下游相位空窗；用一个极轻量的泛型结构 `StableState<T>`（保存当前展示值 + 候选新值 + 连续持续拍数）：
  - 正常态 → 异常/降级态（如 `Working → Idle`、`Working → Blocked`、环境 `active: true → false`、阵列实际层数下降、电网瞬断）：连续保持 `HOLD_TICKS`（如 `2~3` 拍 = `1.0~1.5s`）才切换展示值；
  - 恢复态（如 `Idle → Working`、`Disabled` 手动关闭）：立即切换（零延迟反馈玩家操作）。
- **收益**：设备状态微灯、侧栏运行状态、环境徽章、阵列层数、电网告警全部共享同一套 20 行去抖原语，彻底消灭上下游卡点抖动带来的满屏闪烁，同时真实停机超过 1.5 秒立即如实告警。

### 2. 采纳“永久配方展示模型（Sticky Recipe）”并精确呈现停滞原因
**结论：强烈推荐采纳实机的“永久配方展示模型”，废弃当前的 60 秒过期消失机制。**

- **为什么废弃 60 秒过期？**
  - 一台机器哪怕断料停了 5 分钟，它在产线里的职责依然明确；60 秒后配方突然消失变成“当前没有正在运行的配方”，玩家反而完全看不出它原本在产什么、缺哪种原料、为什么停；也会造成“一会出现、一会消失”的跳跃感。
- **单通道设备（`Machine` / `ThermalGenerator` / `EnvironmentEmitter` / `FormationEmitter`）—— 永久锁定 + 动态配方立即覆盖**：
  - 永远只维护 **1 个槽位**；只要运行过任意一次配方就永久保留展示，不设时间过期；
  - **支持动态配方（混料交替）**：一旦新配方实际启动，**立即无延迟覆盖旧记录并切入 `Running`**（不受 2~3 拍去抖延迟阻塞，避免出现物理已跑配方 B、界面仍停在配方 A 的错位）；切换设备运行模式导致旧配方不兼容时清空。
  - **是否进存档**：推荐在 `DeviceState` / `DeviceSnapshot` 轻量记录一个 `last_recipe: Option<RecipeId>`（纯展示元数据，不参与物理计算）。这样读档回来后，停机/缺料的产线依然一眼能看出原本在做什么、卡在哪，体验完全对齐实机。
- **多配方反应池（`Reactor`）—— 有界永久模型（Bounded Sticky）**：
  - 反应池共享 5~8 个槽位、可自动并行多条配方；若无上限永久记住，调试期间误喂一次杂料会永久粘住垃圾配方。
  - 推荐方案：**有界永久 + 失效自动清理**：
    1. 反应池按 `RecipeId.index()` 固定顺序展示所有记住的配方（位置绝不跳动）；
    2. 不设 60 秒时间过期——哪怕整条产线断料半小时，反应池里的主线配方依然常驻并准确显示缺料/阻塞；
    3. 设合理容量上限（如最多记住 `6` 条，反应池物理上几乎不可能同时稳定跑超过 4~6 条配方），仅当新运行第 7 条配方时按最久未运行（LRU）淘汰最旧的**非活跃**记录；
    4. 玩家修改反应池输出选品配置（导致某旧配方产物已无对应输出口）、或未来手动清空共享缓存时，自动清理已失效记录（也可在侧栏给失活记录提供一个极轻的“× 忽略”按钮供调试后手动清掉）。
- **与精确停滞原因（`ChannelHaltReason`）和去抖配合**：
  - 因为永远持有目标配方 `recipe`，当通道未推进时，后端可按**唯一根因优先级**精确算出停滞原因，代替笼统的“等待物料/空闲”：
    1. `Disabled`（已手动暂停/关闭）
    2. `Unpowered`（无供电 / 电网断电）
    3. `OutputBlocked`（输出阻塞，产物槽满）
    4. `MissingActivation`（未激活 / 缺激活供料）
    5. `MissingEnvironment`（气体环境未满足）
    6. `MissingInputs`（原材料缺失 —— 前端可直接对比输入槽，把缺少的那种原料芯片标红高亮！）
  - **衔接期配合 `StableState`**：两轮加工之间若仅空转 ≤ 2~3 拍（紧耦合衔接），保持 `Running` 视觉稳定不闪红；连续停滞超过 `HOLD_TICKS` 才稳定切换为上述具体停滞标签，且配方卡片绝不消失。

### 3. 物理源头统一计数器 + `RateWindow`（`Median-3` 实时吞吐）
- **事件源头计数（零帧间差分猜想）**：
  - 设备激活消耗复用 `device_activation_consumed_total[dev_idx]`；
  - 物流节点同构增加 `node_passed_total[nid]: u64`（路径段尾格流出或单格物流件放行 `+1`，不进存档），以**段出口流量**作为传送带/管道统一口径（下游堵死时自然为 `0/min`）。
- **通用 `RateWindow`：20 拍（10s）环形窗 + `Median-3` 去尖峰 + 物理上限钳位**：
  - 底层每拍记录 `delta` 写入 20 槽环形数组，维护实时总和 $c(t)$；
  - 取最近 3 拍窗口值 $\{c(t-2), c(t-1), c(t)\}$ 的中位数 $m(t)$（必要时可升至 `Median-5`）；
  - 按通道物理上限钳位（传送带 $\le 5$ 即 `30/min`、管道 $\le 20$ 即 `120/min`、激活槽 $\le 5$ 即 `30/min`），输出 `m(t) * 6`（严格 `6/min` 步进）。
  - **效果**：100% 免疫 `6/min` 抖动产生的 `0 / 12` 尖峰与满载传送带的 `36/min` 超限毛刺；真实 `21/min` 分流支路忠实保持 `18/24` 交替不抹平；断料 0.5s 干脆归零无拖尾；1000 个节点仅 ~25 KB 内存，点开任意路径即刻有完整 10 秒读数。

---

## 十三、方法 4：下半程编辑地基（`EntityId` + 两档热编辑 + `EditTransaction` + 协议自动生成）

1. **前置引入稳定 `EntityId(u64)`**：
   - `BaseFactory` 内每座建筑与路径段持有单基地内唯一递增 `id: EntityId`（旧蓝图加载时自动分配）；
   - 暗管配对改为 `[EntityId; 2]`；`restore_world_snapshot` 优先按 `EntityId` 对齐恢复设备缓存、进度与激活能量；`inspect` 与前端选中/多选均改用 `EntityId`。
2. **局内修改分两档，共用统一 `EditTransaction` 事务与 `UndoStack`**：
   - **热态直改（零重编）**：开关（不影响供电拓扑时）、选品、限流、定量、相位、自动清槽、仓储模式、手动塞料/取料 → 直接改 `BaseFactory` 与 `SimWorld`，推单设备增量补丁，不重建画布。
   - **拓扑重编（基地级为主）**：放置/拆除/移动/旋转、正交拖拽铺带（含自动插分流/汇流/跨桥）、批量变换、蓝图盖章 → `capture(按 EntityId) → 改布局 → 重编 → restore(按 EntityId) → 推单基地 BaseLayoutPatch`。
   - **Undo / Redo 语义明确**：只逆转布局与配置操作，不回滚物理时钟与在途物品。
3. **编辑算法厚 Rust、薄前端**：
   - 在 `aic-game/src/editor/` 实现统一编辑引擎（`device / build / path / batch`），并与 `aic-blueprint` 共用 `capture / stamp / 校验` 原语；
   - 拖拽自动连带/跨桥等复杂预览走本机 `<1ms` WS `preview_edit` 返回权威幽灵，前端只保留基础 60fps 越界/高度碰撞红框预检，杜绝双端算法漂移。
4. **Rust → TS 协议类型自动生成**：
   - 引入纯 Rust 编译期导出（如 `ts-rs`）将 `protocol` / `report` / 编辑命令导出到 `web/src/generated/protocol.d.ts`，纳入 `just catalog` 与 `just check` 门禁。

---

## 十四、方法 5：模块拆分、代码收口与视觉/文档统一

1. **彻底收尾“气体环境 vs 阵列”与“碰撞高度”迁移**：
   - 合并 `EnvironmentKind` 与 `GasKind`；将阵列能力表与阵列斜向链 DP 迁至独立阵列模块，抽取通用发射器分配逻辑，消除 `aic-planner/src/environment.rs` 与 `aic-sim/src/tick/finish.rs` 的双胞胎复制；
   - `aic-data/src/recipes/machines/arrays.rs` 改用 `const fn` 由 `FORMATION_RULES` 生成，755 行压至百行内；
   - 显式区分虚拟阵列 `array_*` 的占位属性（如 `PlacementScope::Virtual`），消除假的 `1×1 / FULL / Base`；
   - `aic-sim/src/factory/validate.rs` 去掉旧 `is_pipe_layer()` 双网格表，彻底统一到单格 `HeightRange::overlaps`；
   - `web/src/domain/geometry.ts` 将 `environmentRanges` 拆为 `gasRanges` 与 `projectionRanges`；`GameFormationPanel.tsx` 改用独立阵列样式而非 `variant="environment"`。
2. **拆解 8 座巨型单文件**：
   - 后端：`aic-game/src/runtime.rs` → `runtime/{mod,actor,session}.rs` + `editor/{mod,device,build,path,batch}.rs`；`aic-planner/src/graph.rs` → `graph.rs` + `tree.rs`；`aic-sim/src/factory/validate.rs` → `validate/{mod,config,paths,bus,projection}.rs`；`aic-sim/src/save/restore.rs` 按设备/节点/校验拆分并核对告警注释。
   - 前端：`TopDownViewport.tsx` → 150 行 React 壳 + `ViewportController` + 插件式纯 TS `CanvasTool` 状态机（供 Vitest `node` 直接测交互）；`gameStore.ts` → `savesStore` + `gameSessionStore` + `editorStore`；`GameDeviceRuntimePanel.tsx` → 角色判定入 `domain/buildingRole.ts`，复用组件入 `features/`，与 `BuildingDetail.tsx` 共用设备配置提取器；`simItemsLayer.ts` → 拆出状态微灯层、消除图标二次加载、将 `FLUID_ITEM_COLORS` 移回数据目录。
3. **清理小处重复与错漏**：
   - 统一 `PortKind::accepts` 替换 `item_matches_*`；提取 `aic-server` 与 `desktop` 共用的日志初始化；`desktop` 改用子进程 `--port 0` 上报消除端口 TOCTOU 竞争；`RenameSave` 同步推送活跃连接；`CreateSaveParams` 拆出打开选项；`formation.rs` 去掉 `ItemId::Xiranite` 兜底；`StepTicks` 按需进阻塞池。
   - 修正普通准入口误显「外部供料」、合并运行面板撕裂的「激活速度」与「激活」区、修正小屏 `GameDeviceDock` 居中偏移、统一 `/min` 与功率 `W` 格式、统一是否保留 `ENGLISH // 中文` 前缀、更新桌面窗口标题（告别“检视终端”）、在运行态编辑落地前用清爽只读态或直接接入真实控制替代满屏禁用假控件。
4. **文档瘦身与单源化**：
   - 清除 `docs/game/`、`docs/design/` 中所有“不再 XX / 本轮搁置 / 不写 XX 文字”的过程辩解语，只写当前规则与不变量；
   - 统一阵列产物正式译名与“存档槽/存档”术语，修正 `00-overview.md` 前后矛盾、`09-frontend.md` 漏列 `displayPrefs.ts`、`06-session.md` 漏列观察字段、`aic-server/main.rs` 与 `desktop/main.rs` 过时注释；
   - 同一规则（自动存档、10s 速度口径）指定一篇主文档详述，其余仅链接；清理 `TODO.md` 中已完成的大段历史条目。

---

# 第三部分：执行顺序（分阶段落地路线图）

## 十五、四阶段推进顺序（先止血 → 固底层 → 搭编辑轨 → 跑下半程）

严格按依赖关系从底向上推进，每一阶段都独立可测、可交付、通过 `just check`：

### 阶段 1 · 立刻止血与口径收尾（1 次迭代，低风险高收益）
> 目标：清掉所有已知半迁移尾巴、明显 UI/文档错漏与低垂重复代码，让全仓恢复清爽一致。

1. **数据与规则收尾**：合并 `EnvironmentKind`/`GasKind`；阵列能力表与 DP 迁出 `environment.rs` 并消重；`arrays.rs` 改为 `const fn` 生成；`formation.rs` 去掉 `Xiranite` 兜底；统一 `PortKind::accepts` 替换 `item_matches_*`。
2. **明显 Bug 与视觉细节修复**：
   - 去掉 `GameDeviceRuntimePanel.tsx` 普通准入口的「外部供料」；合并「激活速度」与「激活」小节；
   - `geometry.ts` 拆出 `gasRanges` / `projectionRanges`，`GameFormationPanel.tsx` 换掉 `variant="environment"`；
   - 统一 `/min` 与 `W` 单位、统一侧栏标题风格与桌面窗口标题、修正小屏 `GameDeviceDock` 居中偏移；
   - `RenameSave` 同步活跃连接；修正 `aic-server/main.rs`、`desktop/main.rs`、`docs/game/00-overview.md`、`07-production.md`、`docs/design/06-session.md`、`09-frontend.md` 的过时与矛盾描述，精简文档防御式口令并清理 `TODO.md` 已完成历史块。

### 阶段 2 · 底层物理、时序与观测层加固（1–2 次迭代，解决全部上下游边界抖动）
> 目标：彻底消除物理伪断档，并用统一观测原语解决全系统紧耦合边界闪烁、阵列重影与吞吐跳变。

1. **物理层消除伪断档**（`aic-sim`）：
   - 激活槽改为单槽漏桶模型，补 `19/21` 拍抖动长时零断气单测；
   - 核查并修复满缓冲 `50/50` 边缘每拍闪阻塞丢 1 拍、热能池准点换料拍首误判瞬断，并确认准入口是否改为均匀节拍吐料；
   - `aic-sim/src/factory/validate.rs` 彻底去掉旧 `is_pipe_layer()` 双表，统一到 `HeightRange::overlaps`。
2. **补齐物理事件与时序对齐**：
   - `SimWorld` 增加单拍 `departed_items` 与 `node_passed_total`；
   - `SimFrame` 下发 `departed_items`，前端 `simItemsLayer.ts` 删掉 `spawnDepartingItems` 盲猜，彻底消除阵列重影；
   - 评估并落地 `settle_formation` 前移至物流移动之前，补齐对应单测。
3. **落地统一观测层 `aic-game::session::telemetry`**：
   - 落地泛型 `StableState<T>` 统一去抖（覆盖设备状态灯、侧栏状态、气体环境、阵列层数与电网瞬断），彻底告别逐个系统打补丁；
   - 废弃 60 秒配方过期，改用**永久配方展示模型**（单通道永久锁定并轻量进存档 `last_recipe`，反应池采用有界永久 + 失效清理），配合 `ChannelHaltReason` 精确呈现暂停 / 断电 / 输出阻塞 / 缺激活 / 缺环境 / 原材料缺失（并高亮具体缺失原料）；
   - 用通用 `RateWindow`（20 拍环形窗 + `Median-3` + 上限钳位）同时驱动激活速度与传送带/管道实时流量。

### 阶段 3 · 下半程编辑工程化地基（1–2 次迭代，先修路再跑车）
> 目标：把巨型文件拆开、把 `EntityId` 和编辑轨铺好，让 Phase 2 后半段至 Phase 5 都能直接落轨。

1. **引入稳定 `EntityId`**：贯穿 `BaseFactory`、暗管配对、`capture/restore`、`telemetry` 与 WS `inspect`。
2. **后端拆分与编辑骨架**：
   - 拆开 `aic-game/src/runtime/`（1498 行）与 `aic-planner/src/graph.rs`（1484 行）与 `validate/`（972 行）；
   - 新建 `aic-game/src/editor/`，定好 `EditTransaction`、`UndoStack` 与两档热更新（热态直改 vs 基地级重编 + `BaseLayoutPatch`）；
   - 接入 Rust → TS 协议类型自动生成并纳入 `just check`；
   - 顺手提取 `init_logging` 共用模块、改进 `desktop` 端口自绑定上报与 `CreateSaveParams` 参数结构。
3. **前端画布与状态骨架拆分**：
   - 拆出 `savesStore`、`gameSessionStore`、`editorStore`；
   - 将 `TopDownViewport.tsx` 拆为薄 React 壳 + `ViewportController` + 纯 TS `CanvasTool` 状态机（含 `InspectTool` 与统一 `ghostLayer.ts`）；
   - 拆开 `simItemsLayer.ts`（分离状态微灯、消除图标二次加载、色表收归数据目录）；
   - 拆开 `GameDeviceRuntimePanel.tsx`，与 `BuildingDetail.tsx` 共用设备配置提取器。

### 阶段 4 · 全速交付后 50% 游戏功能（按轨顺推）
> 依赖阶段 3 的现成轨道，每项功能只增模块、不堆补丁。

1. **Phase 2 后半 · 设备运行态控制**：接通 `editor::device`（开关/模式/选品/限流/相位/总仓塞料取料），将运行面板现有控件全部激活为真实热改操作。
2. **Phase 3 · 单件建造、拖拽铺带与撤销重做**：在 `editor::{build,path}` 实现单件与正交自动连带/跨桥算法，前端挂载 `PlaceBuildingTool` / `DragPathTool` 与底部快捷栏，开启 `Undo/Redo`。
3. **Phase 4 · 生产报表与历史曲线**：基于已有 `RegionHistory` 三档精确整数桶接入趋势曲线与产耗对照表（与 10s 实时 `RateWindow` 口径天然隔离）。
4. **Phase 5 · 批量选择与局内蓝图联动**：在 `editor::batch` 复用 `aic-blueprint::capture / stamp` 与 `EditTransaction`，前端挂载 `BoxSelectTool` / `BatchTransformTool`。
5. **Phase 6 · 视觉打磨与跨平台加固**：设备状态微动效、2D 机芯矢量补全、桌面端 CSP 与 Windows/Linux sidecar 退出验证。

---

## 十六、长期维护铁律（防走回打补丁老路）

1. **物理近似须守恒**：离散近似速率或缓冲时，优先用单变量守恒累加器（漏桶 / `1/6` 余数累加器），避免并行衰减吃掉相位余量。
2. **事件当场记，下游不盲猜**：凡是物理世界发生的离散动作（离场、通过、消耗），在发生点 `O(1)` 记录，绝不在前端或观测层靠前后帧 diff 反推。
3. **三套统计口径各司其职**：静态容量（`aic-data`）、10s 实时瞬时吞吐（`telemetry::RateWindow` + `Median-3`，不入存档）、60m/24h/7d 长期历史（`RegionHistory` 精确整数桶，随存档保存），永不混用。
4. **一份权威算法，自动同步契约**：核心校验与编辑算法收口在 Rust，前后端协议类型自动生成，不靠人工记忆维持双端同步。
5. **单文件过 500 行先拆再写**：凡新增一类交互模式或一族命令，先建子模块与状态机接口，不在现有大文件里继续追加分支。
6. **文档只写当下契约，不写过程日记**：每个规则只在一篇主文档里讲清楚，其余只放链接，去掉“不再/禁止/本轮搁置”等历史痕迹。
