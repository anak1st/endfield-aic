# TODO — 统一路线图与开放问题

> 本文件是项目唯一的活跃进度与待办清单。2026-12-18 的全仓审查及测试专项审查已完成，原 `REVIEW_TODO.md` 与 `REVIEW_TODO_2.md` 的有效事项均已合并进本文件，审查底稿已删除，不再保留平行待办。
> 2026-12-18 实测基线：Rust `cargo test --workspace` 158 条通过（0 失败/忽略，`sim_integration` 约 16.7s）；前端 Vitest 17 文件 99 条通过（约 0.9s）。全绿只说明当前正常路径，不代表边界充分，下面仍有多项现有测试完全覆盖不到的正确性缺陷。
> 维护约定：**每条都写清背景/原因、影响与修复验收**，不要压成只剩一句口号的清单；修复时先补一个会在修复前失败、修复后通过的回归测试。只保留未完成事项；完成并验证后勾选/移出，不把已完成规格长期留在 TODO。优先级：**P0** 崩溃/丢档/丢料/错误结果/严重用户故障；**P1** 高风险正确性或主要维护瓶颈；**P2** 边界、可读性、可访问性、测试与清理。代码修改后按 `AGENTS.md` 跑 `just check`。

## 一、产品功能路线（未完成）

### Phase 2 · 设备运行态控制（后半）
- [ ] 接入真实运行态控制：启停开关、切模式、选品/出货配置、限流与定量通行、阵列相位配置、手动从共享总仓塞料/取料；通过 `EditTransaction`/热改路径接入，替换现在的只读假控件，避免控制逻辑继续堆在纯展示组件里。

### Phase 3 · 单件建造与物流连线
- [ ] 底部横向设备与物流快捷栏；放置模式（`R` 旋转、幽灵预览、连续放置）；传送带/管道正交拖拽铺设（`R` 切换弯折方向）、自动分流/汇流/跨桥与基础撤销/重做。
- [ ] 地图协议核心只允许移动与旋转、不可删除；每座基地始终恰好保留一台。

### Phase 4 · 生产报表与历史曲线
- [ ] 服务端汇总实际 1 分钟速率、三档历史曲线（60m / 24h / 7d，按需将 `RegionHistory` 拆为展示数据与采样检查点）及已运行设备的理论满载速率；前端提供产耗对比表与三档趋势曲线。

### Phase 5 · 批量选择与游戏内蓝图联动
- [ ] `X` 划选进入批量选择态，长按已选组进入操控态（整体移动、`R` 旋转、`C/V` 复制粘贴、`D` 删除并保护协议核心）；接入 `Blueprint::capture/stamp`，支持游戏内框选生成用户蓝图与放置已有蓝图。

### Phase 6 · 表现、编辑地基与发布收口
- [ ] 设备状态微动效；补全 2D 俯视建筑核心机芯矢量并让产物角标更清晰。
- [ ] 为实体引入稳定 `EntityId`（编辑/恢复/检视/观测用同一身份）；拆分 `aic-game/src/runtime.rs` 并建立 `editor/`（`EditTransaction` / `UndoStack` / 热改与拓扑重编两档）。
- [ ] 后端 `graph.rs`、`restore.rs`、`validate.rs` 按职责拆分，前端拆分 `gameStore`、`GameDeviceRuntimePanel`、`TopDownViewport`、`simItemsLayer`（详见 P1/P2 各条）。
- [ ] 桌面 sidecar 跨平台验证与异常退出加固（Windows Job Object / Linux 孤儿进程回收）；配置明确 CSP；补桌面启动与端口自动化测试。
- [ ] 后续玩法：把水蒸气提供的湿润环境、息壤气提供的息壤环境接入农田生长条件；武陵外围资源带与自然资源点建图（待能绘制自然地图后）。

---

## 二、P0 — 立即处理（崩溃、数据安全、错误结果、最坏兜底）

### 前端稳定性与现场已知故障

- [ ] **R2-P0-01 前端最坏情况没有持久化日志，兜底后的“尝试恢复”也不可靠**
  - 背景与原因：用户在局内报错后整页直接进入 `ErrorBoundary` 兜底。现在的 `componentDidCatch` 只有 `console.error` + `componentStack`，生产页面和 Tauri 桌面 WebView 里事后取不到；`desktop` 的 `desktop.log` 只接 Rust 日志，没有前端日志桥。全局只有一个最外层边界，任何组件异常会卸掉整个壳层（含会话/路由）；`handleReset` 只把 `error` 置空，确定性渲染错误下一次渲染会马上再抛；兜底文案无条件写“游戏仍在后台继续运行”，对开始页、无会话页面或懒加载错误并不成立。
  - 影响：最坏情况下用户只看到错误卡片，维护者拿不到错误栈、组件栈、路由、当前会话/存档和版本号，无法复盘这类偶发问题；按“尝试恢复”可能无效。
  - 修复与验收：增加前端持久化日志通道（经受限服务/桌面日志文件落盘），记录 message、stack、componentStack、时间、版本、路由与 session/save 标识并限频；按路由页、弹窗、画布增加边界，优先保留壳层与用户上下文；重试改为重挂子树（重置 key）或整页重载，并根据实际会话状态显示兜底文案。补“日志实际落盘、持续错误不会无限无效重试、无会话错误文案正确”的测试。

- [ ] **R2-P0-02 8 类 1×1 物流功能件永久停在“正在读取设备运行状态…”**
  - 背景与原因：游戏主界面单击分流器、汇流器、桥接器、物品/管道准入口后，右侧栏运行页永远等待。根因已静态确认：`aic-sim/src/compiler/wiring.rs` 把这些 `BuildingRole::Logistics` 功能件编成 `CompiledNode` 而不是 `CompiledDevice`；`aic-game/src/session/projection.rs` 的 `project_device_detail` 只遍历 `compiled.devices`，对这些坐标恒返回 `None`；前端 `GamePage` 又对任意建筑都发 `inspect`，`gameStore` 把缺失/坐标不匹配统一存为 `inspectedDevice:null`，`GameDeviceRuntimePanel` 把 `null` 一律渲染成加载中。服务端即使回 `ack ok` 也没有详情，同坐标重复点击还没法重试。
  - 影响：这不是偶发慢帧，是 8 类基础物流件 100% 永久加载；普通设备在请求失败、超时或未来无详情时也会落入同一悬空态。隔离环境逐个点击 32 类建筑，只有这 8 类稳定复现，其他详情正常。
  - 修复与验收：把协议状态拆成 `loading / ready / unsupported / error`（或为物流节点提供独立运行详情：在途物品、通过量等）；前端在请求前或收到明确终态时显示“该对象无设备内部缓存”及静态端口/物流信息，失败/超时能退出加载并重试。补 8 类功能件逐一选中、无 `inspected_device`、超时、失败和同坐标重试测试。

- [ ] **R2-P0-03 点击设备偶发 `removeChild` 导致整页进入全局兜底（目前只知症状，尚未定位）**
  - 背景与原因：用户现场为实时主界面单击设备后页面报 `Failed to execute 'removeChild' on 'Node': The node to be removed is not a child of this node.` 并显示兜底页。隔离环境用无头浏览器测过 32 类建筑、Tooltip、图层弹层、暂停、设备切换，未复现；因没有持久化堆栈尚未定位。点击设备时确实会同时发生：右侧栏挂载、顶栏播放控制卸载并在侧栏重新挂载、底部悬停徽章隐藏、Radix Tooltip/Select/ScrollArea 参与、首帧详情到达时加载 `div` 被 `ScrollArea` 子树替换。候选面是这些组件/Portal 在卸载或替换时的 DOM 所有权竞争；另 `TopDownViewport` 直接 `host.innerHTML=''` 操作 React 宿主，是独立的危险写法，但不在点击设备路径上，不能混为已证实原因。
  - 影响：低概率但整页不可用；若根因仍在，补日志后的下一次现场会继续触发。
  - 修复与验收：先完成 R2-P0-01 取得真实 `error.stack` 与 `componentStack`；按组件栈隔离侧栏/弹窗，必要时先降级为局部兜底。不要在 `removeChild` 上吞异常。定位后补能重复触发的回归测试，并同时清理不安全的 DOM 所有权操作（见 R2-P1-36）。

### 仿真与规划正确性

- [ ] **R2-P0-04 反应池自动清槽的执行阶段与游戏规则/文档相反**
  - 背景与原因：`docs/game/08-tick.md` 与 `09-overflow.md` 明确要求清槽发生在货物搬运之前（Phase A 末尾），并解释“放到物流之后会把刚进入的新料一起清空”；但 `aic-sim/src/tick/mod.rs` 顺序是 `begin → transfer → finish`，`apply_reactor_blockage_auto_clear` 实际由 `tick/finish.rs` 在物流之后调用，函数定义却留在 `tick/begin.rs`，设计文档 `05-simulation.md` 又写成 Phase C。代码、游戏规则、设计文档三处口径不一致，且没有测试锁定阶段。
  - 影响：真实边界不同：清槽同拍到达的输入是否被清掉/能否保留，直接改变反应池爆发吞吐；这是规则正确性问题，不是注释笔误。
  - 修复与验收：向作者/实机确认规则顺序。若以游戏文档为准，把清槽移回 Phase A 结算末尾（物流之前）并迁移函数/注释/设计文档；若确实留在 Phase C，必须同步改写两份游戏规则并说明依据。必须补“第 1 vs 第 2 条阻塞通道阈值、清槽前快照件数、清槽同拍新到料是否保留、产物不重复计原料消耗”的逐拍测试。

- [ ] **R2-P0-05 预装物料 `initial_items` 校验与初始化容量不一致，合法配置会静默丢料**
  - 背景与原因：`aic-sim/src/factory/validate.rs` 只校验预装物品的物态/接收白名单与 `count != 0`，不校验单槽上限、槽位数、共享槽及双燃料抢同一单槽；`SimWorld::new` 随后调用 `try_add`/`try_add_slotted`，但丢弃返回值。于是精炼炉预装 51 件矿石（单槽上限 50）、热能池同时预装两种燃料、储存箱超过容量等配置都能通过校验，初始化时整批或部分消失。
  - 影响：蓝图作者/规划器看到的是合法配置，实际运行少了原料或燃料；这类数据丢失没有告警、没有日志，极难排查。
  - 修复与验收：抽出统一的预装容量模型（单槽上限、槽数、共享槽/双燃料占用），校验阶段对超限给出中文错误或明确可预期的确定性截断；构造与校验使用同一模型，初始化不得静默丢。补 0 数量、恰好满、+1 件、混合物品争槽、双燃料、共享槽等边界测试，并保留非法物态拒绝测试。

- [ ] **R2-P0-06 武陵自建存取线在没有任何存取线组件时整体跳过校验**
  - 背景与原因：`aic-sim/src/factory/validate.rs` 的 `validate_buildable_bus` 发现工厂里没有任何 `BusSource`/`BusSegment` 时直接 `return`。对 `WarehouseBusSpec::BuildableComponents` 地区，一个放在任意坐标的仓库取货口或存货口因此可通过静态校验；多台取货口还能直接从共享总仓出货，绕过总线约束。现有不少武陵机制测试夹具正是靠放孤立取货口运行，修复校验时必须同步改夹具，否则会被“测试红了”误导成放弃修复。
  - 影响：非法布局被接受；规划/仿真的总线拓扑与实际不一致，玩家可用校验器不认可的存取方式。
  - 修复与验收：`BuildableComponents` 始终要求存在连通到源桩的总线组件，并校验取货/存货口贴合与方向；为测试提供规范构造的连通总线 helper。补“零组件+取货口/存货口”“有源桩但基段断链”“IO 未贴合总线”的反例，断言具体 `IssueCode`/坐标/严重级别。

- [ ] **R2-P0-07 规划器把同一份副产供给复制成两套余额，目标与回收工艺重复消耗、破坏守恒**
  - 背景与原因：`aic-planner/src/resolver.rs` 把上轮副产供给同时复制到 `remaining_byproduct` 和 `recycler_pool`；目标需求抵扣只扣前者，受副产限制的回收工艺倍率上限只扣后者，两个池从不同步，`finish` 计算盈余又只看前者。静态推导示例：清型辉铜气 60/min + 浊型辉铜气 30/min 且禁用固相路线时，同一份浊型副产同时被目标抵扣和提纯机回收占用，模型却报两项都满足。
  - 影响：规划结果违反物料守恒，低估反应炉/提纯机等设备需求，并把实际缺口隐藏成“已满足/净产为 0”的矛盾报表。
  - 修复与验收：把副产余额合并为单一账本，目标抵扣、回收限流、盈余诊断共用同一剩余量；补“副产既作为最终目标又作为回收输入”的守恒回归、资源上限与净产对账测试，要求解满足逐物品收支平衡。

- [ ] **R2-P0-08 规划器按连续理论台数约束建筑上限，报告实际取整后可超限**
  - 背景与原因：`resolver.rs` 用连续的 `remaining_building_cap` 扣减 `alloc_scale * weight`，只保证每条工艺的 exact 台数之和 ≤ 上限；但 `report.rs` 对每条配方分别 `safe_ceil` 后相加才是 `actual_count`，超限仅设置 `at_or_over_limit` 不返回错误。多条配方共享同一建筑时，理论 15.5 台可以变成实建 17 台而地区上限只有 16。
  - 影响：规划输出不可按报告数量真实建造，设备功耗/副产也按不可建的台数计算，属于求解结果错误。
  - 修复与验收：把建筑数量上限约束建立在整数实际台数上，按建筑聚合后取整，超限时回退/重分配或明确返回失败；补多配方共享建筑、非整数倍率、恰好等于上限与超出边界的回归测试。

- [ ] **R2-P0-09 蓝图 `LayoutOnly` 仍受推荐 `requirements.core` 的几何影响**
  - 背景与原因：`aic-blueprint/src/model/geometry.rs` 的 `bounds()` 把 `requirements.core` 计入包围盒，`normalize()` / `rotate_cw()` 随之平移/旋转核心；`ops/mod.rs` 的 `LayoutOnly` 盖章在非零偏移或旋转时调用这些函数，而且入口先执行会校验 `requirements` 的结构校验。结果同一 `placement` 仅因为推荐核心放在不同位置（或放了一个非法推荐核心）就会改变粘贴坐标甚至被拒绝。现有 `stamp_only_writes_geometry_and_ignores_requirements` 样本里没有 `core`，所以未覆盖。
  - 影响：纯布局复制/旋转结果受“建议信息”污染，蓝图跨位置/跨旋转不复现，普通粘贴可能莫名失败。
  - 修复与验收：将摆放几何包围盒及变换与推荐核心变换彻底分离；`LayoutOnly` 只读取 `placement`，不验证或读取 `requirements`。补有 core / 无 core / 非法 core / 非零 offset / 0-90-180-270° 的坐标逐项一致测试，并单独测 `WithRequirements` 的核心变换。

### 数据与会话安全

- [ ] **R2-P0-10 CLI 文本输出可直接覆盖输入存档/蓝图，存在数据丢失路径**
  - 背景与原因：`aic-cli/src/output.rs` 的 `emit_text` 直接 `fs::write`，所有命令都没有检查输入与输出、`--out` 与 `--save-out` 的路径冲突。`aic sim check save.json --out save.json`、`aic bp check bp.json --out bp.json`、`sim run save.json --save-out save.json --out save.json`、`plan config.toml --out config.toml` 都可能在读完输入后用文字报告覆盖原文件，违背 `docs/design/12-cli.md` 对静态校验不修改输入的承诺。
  - 影响：一次参数手滑即可不可逆覆盖存档/蓝图/配置；当前没有命令级测试拦截。
  - 修复与验收：写入前对所有输入与输出（含相对/绝对、`..`、规范化后同路径）做冲突检测并报错；文本输出采用同目录临时文件 + 原子替换。用真实 `aic-cli` 二进制补“同路径/等价路径/`--out==--save-out` 被拒绝且输入字节不变、成功后原子替换、失败保留旧文件”的集成测试。

- [ ] **R2-P0-11 Ctrl+C/进程信号退出不会保存关闭当前会话，最新进度会丢**
  - 背景与原因：`crates/aic-server/src/main.rs` 的 `shutdown_signal` 处理 Ctrl+C 通知后直接返回，主进程退出；没有持有或调用 `GameRuntime::close_session`。只有桌面关窗/`/api/app/quit` 走“先保存再关闭”的路径，文档仍称信号优雅停机。进程关闭前若有活跃会话且未到自动存档点，最新进度丢失。
  - 影响：用终端信号/服务管理器停止服务会丢最近未保存状态；用户可能误以为有“优雅退出”。
  - 修复与验收：信号退出与 `/api/app/quit` 共用同一个可测试的收尾函数：先 `close_session`，成功后再停机；保存失败要明确日志与退出策略。补真实进程测试（活跃会话、修改仓库后发信号/quit，断言退出前快照落盘且包含最新进度；保存失败不误报成功）。

- [ ] **R2-P0-12 存档列表的 `valid` 只代表 JSON 结构可解析，不代表可加载激活**
  - 背景与原因：`aic-game/src/runtime.rs` 读取 `region_save.validate()` 得到包含 `issues` 的 `ValidationReport`，但只收集报告、从不检查 `is_valid()/error_count()` 就进入 `into_world`；`saves/store.rs` 的 `validate_snapshot_file` 又只查版本、文件名、地区/历史键集合等结构条件。含阻塞布局错误的存档会在列表显示 `valid:true`，读档才失败；或者被带病激活。文档却承诺静态校验错误会使整个加载失败。
  - 影响：手工编辑/旧版本/恢复清洗异常时，列表与读档结论不一致，用户无法信任“有效”标记。
  - 修复与验收：明确 `valid` 的语义（推荐拆“结构可解析”与“可加载激活”或列表 fail-closed），激活前检查所有基地报告的阻塞错误（区分可修复告警）；补“JSON 合法但布局有阻塞错误”的列表/读档一致测试，以及告警不阻止加载、错误必须拒绝的测试。

---

## 三、P1 — 高风险正确性、状态一致性与主要维护瓶颈

### 仿真与数据层

- [ ] **R2-P1-01 准入限速/定量规则不在数据层，也未做范围与步进校验**
  - 原因/现状：文档写管道准入口 `6~60/min`、步进 6，并写定量通行适用于两类准入口；但 `aic-data` 的 `LogisticsKind::Admission` 是无参数单元枚举，没有上下限/步进，`factory/validate.rs` 只检查准入口 `rate>0`（1/7/61/999 都通过），而 `limit` 只允许传送带准入口，管道准入口被拒。
  - 修复与验收：把允许范围、步进、适用字段做成按通道/建筑角色驱动的静态规则并导出；仿真校验器与规划入口统一使用。先确认管道是否支持 `limit`，再补 `0/1/6/18/60/61/66/999`、非 6 倍数、管道 `limit` 的接受/拒绝测试并同步文档。

- [ ] **R2-P1-02 暗管端点容量 500 硬编码在仿真侧，未进入 `aic-data` 单一来源**
  - 原因/现状：储罐容量已由 `aic-data` 的 `WarehouseRole::Tank { capacity }` 提供，但 `BuildingRole::Conduit { flow }` 没有容量字段，`aic-sim/src/world.rs` 另定义 `CONDUIT_BUFFER_CAP = 500`，begin/transfer/restore 多处引用，导出 JSON 也表达不出这个容量。
  - 修复与验收：让 `Conduit` 携带容量或引用共享强类型容量配置，仿真只从建筑定义读取；补四种暗管端点容量一致与导出字段校验，为未来调整数值避免改核心算法。

- [ ] **R2-P1-03 `PlacementScope`（Base/Field/Both）只声明不执行**
  - 原因/现状：数据 schema/注释把 `placement` 定义为基地内/野外/两者可放，但蓝图校验、仿真编译与规划器都不读取；`docs/game/02-buildings.md` 也已承认“当前只记录属性，校验仍按基地范围”。结果是矿机/水泵可以放进基地、普通产线可放野外而无人阻止。
  - 修复与验收：做产品决策——要么在蓝图、仿真、规划统一消费 `placement` 并补 Field/Base/Both 正反例；要么把枚举与文档改成“尚未执行的保留元数据”，明确当前不构成约束，避免继续误导新代码。

- [ ] **R2-P1-04 读取 `runtime=Some` 的零拍空设备快照时仍保留布局冷启动预装料**
  - 原因/现状：`aic-sim/src/save/restore.rs` 用 `tick > 0 || !snapshots.is_empty()` 判断运行态是否推进过，只有推进过才清设备状态。`WorldSnapshot::default()`（`tick=0`、空设备列表）属于 `runtime:Some`，仓库恢复已把它当权威并清冷启动库存，设备却仍保留布局里的 `initial_items`。
  - 修复与验收：进入 `restore_world_snapshot` 就无条件按当前规格清空所有设备运行态，再按快照回填，不再用拍号/列表非空猜语义；补带 `initial_items` 的布局加载零拍默认快照，断言预装料不重新出现。

- [ ] **R2-P1-05 恢复的 `active_environment` 没有按配方/激活输入校验，可伪造任意环境**
  - 原因/现状：`restore.rs` 只要 `activation_energy > 0` 就直接写入存档的 `ds.active_environment`，不检查该环境是否由任何维持配方产生、是否与当前供气种类一致；后续 `environment_satisfied` 又直接信任它。改过的存档可用酸气能量伪装提供惰气/稳定环境。
  - 修复与验收：按维持配方表、已恢复的激活输入与合法 `last_recipe` 推导/校验环境，不匹配时清空或修正并写入中文告警；补激活气体与环境不一致、非法维持配方的负向恢复测试，保证合法状态保留。

- [ ] **R2-P1-06 恢复物流节点时未清洗限流窗口与累计通行量**
  - 原因/现状：`restore.rs` 对 `out_cursor/in_cursor` 做了取模，但 `window_quota/window_rem/total_passed` 直接接受存档值；没有把余数规范到 `< rate`/窗口上限，也不检查累计值相对 `total_limit`，且不适用该规则的节点字段不清零。异常存档可让准入口一帧超放或永久关闭，普通节点也可能残留脏计数。
  - 修复与验收：按当前 `rate_limit_per_min`、`total_limit`、配额刷新时相复位/夹取合法范围，对不适用字段清零并输出告警；补 `window_rem` 越界、超大 `window_quota`、`total_passed > limit`、普通节点脏字段测试。

- [ ] **R2-P1-07 需实机确认：配方运行中激活耗尽或环境失效后是否应暂停当前批次**
  - 原因/现状：`tick/finish.rs` 与 `tick/begin.rs` 只在没有活跃通道、准备开新通道时检查 `is_activated()` 和环境；一旦通道已建立，只检查 `device_can_operate` 就继续扣减剩余拍。因此激活能量归零或环境消失后，长配方仍可继续完成。文档把环境/息鼓气描述为运行条件但未明确是否允许已开工批次完成。
  - 修复与验收：向作者/实机确认“持续条件”还是“开工门票”。若需持续满足，把资格检查纳入推进条件并暂停剩余拍；若允许批次完成，则在游戏与设计文档明确，并补“能量只够首周期/中途断环境/中途激活耗尽”的行为测试，避免歧义。

- [ ] **R2-P1-08 满仓策略与反应池清槽缺少拍级矩阵测试**
  - 原因/现状：`FullWarehousePolicy` 有 `OutBeforeIn/MultiPassConverge/SinglePassStrict` 三条路径，现有测试几乎全部只跑默认 `OutBeforeIn`；反应池自动清槽测试只断言 `overflow_cleared` 从 0 变正和消耗总量，不验证具体哪一拍、清了多少、产物是否误计入原料消耗、同拍新料在哪一侧。
  - 修复与验收：用同一小型临界场景参数化三种策略（仓库满/仅剩 1 格、先出后入/多轮回扫/单轮严格），断言入仓、拒收、取货与库存守恒；反应池用短时世界逐拍断言 1 vs 2 个阻塞通道阈值、清槽精确件数、清槽拍与上游来料的先后、产物/非配方固态物消耗计数及恢复畅通后停止清槽。与 R2-P0-04/P0-05 的修复一起落地。

- [ ] **R2-P1-09 报告对零观测窗口误报欠压，并把 1 拍断电舍成 0 秒漏报**
  - 原因/现状：`aic-sim/src/metrics.rs` 在 `m.ticks == 0` 时用 `max(1)` 当分母、平均发电为 0，于是 `duration_secs=0` 或 `warmup_secs >= duration_secs` 会提示“平均发电低于额定耗电”；`blackout_secs = blackout_ticks / 2` 对单个 0.5 秒断电拍舍为 0，后续 `if blackout_secs > 0` 不告警。
  - 修复与验收：未进入计量窗口时不计算功率/断电诊断并明确显示“未采样”；保留 tick 数做告警或以不超过 0.5s 的粒度展示，不要截断后丢事件。补 `duration=0`、`warmup == duration`、`blackout_ticks=1/2/3` 的报告测试。

- [ ] **R2-P1-10 `net_warehouse_per_min` 把库存变化、开采、重建交付混成一个指标**
  - 原因/现状：`metrics.rs` 的公式 `warehouse_in - warehouse_out + mined + rebuilding` 不是真实仓库存量净变化；重建交付物品并未入仓，源物品出仓也已计入 `warehouse_out`。另有 `stock_delta = final_stock - warehouse_at_measure_start`，两者不可对账。测试还断言重建交付 30/min 会使 `net_warehouse_per_min==30`，固化混用。
  - 修复与验收：拆成“实际仓库净变化（可对账 `stock_delta`）”与“净交付/净产出（可含重建交付）”两个命名清楚的口径，或改名并完整写明公式；同步协议/CLI/前端/测试并补库存差分与指标对账断言。

- [ ] **R2-P1-11 `recipes_producing` 的“净产出”漏扣同物品激活消耗**
  - 原因/现状：`aic-data/src/catalog.rs` 的说明写“净产出为正（输出速率 > 输入速率）”，实现只比较 `output_rate_per_min > input_rate_per_min`，而 `input_rate_per_min` 明确只算工艺进料不含激活消耗。有两条配方产出自身激活物（息壤气 30/min 同时激活消耗 6/min；液化息壤同理），真实净产应为 24/min，却被按 30/min 归类。
  - 修复与验收：为配方提供真正的每物品净产出（输出减工艺输入，再减同物品激活消耗）或把现查询/注释/测试改名成“不含激活的工艺毛差额”；补两条自激活配方的净产断言与潜在环检测测试。当前 30>0 尚未翻转，但未来调整产量/激活量会误分类。

- [ ] **R2-P1-12 `sewage` 等多候选副产物没有显式优先级，默认顺序由文件/枚举顺序决定**
  - 原因/现状：`sewage` 有 3 条净产出为正的配方（均为副产物、`primary=false`），但 `DEFAULT_PRIORITIES` 没有 `sewage` 规则；`default_recipes_for(Sewage)` 回退到 `recipes_producing` 的生成顺序。测试注释宣称“所有多配方物品均已显式声明优先级”，实际只检查有主产物的物品，且用 `output_rate_per_min > 0` 而非净产出。
  - 修复与验收：明确副产物物品策略——要么加 `PriorityRule` 显式排序，要么让默认主候选查询跳过“仅副产物”并要求副产物逻辑接管；收紧测试为“所有多候选物品要么有显式规则，要么在明确副产物 allowlist，规则须净产出>0且目标确为 primary”。

### 规划器、蓝图与 CLI

- [ ] **R2-P1-13 建筑上限截断诊断只记录一个建筑，且固定宣称“下一顺位已承接”未必为真**
  - 原因/现状：`resolver.rs` 在循环多个受限建筑时后一个更紧约束覆盖 `capped_building`（等值约束只留先遇到的），`report.rs` 的占位文案固定说剩余量“已自动回退至下一顺位配方”，但没有验证下一候选是否存在、是否同样被上限截断；若最终进入 `unmet_demands`，警告仍可能这样写。
  - 修复与验收：记录全部触顶建筑及各自剩余量，区分“本次被后一候选承接”“后一候选仍受限”“无候选而成为缺口”；组合工艺同时触多个上限时完整呈现，补无候选、仅一个候选、次候选再触顶、组合多建筑测试。

- [ ] **R2-P1-14 未知的禁用组合工艺 `disabled_recipes` 被静默忽略**
  - 原因/现状：`request.rs` 只验证 `recipe_overrides` 中引用的工艺存在且净产出目标，`disabled_recipes` 只用于集合过滤，写错 `ProcessId::Composite("typo")` 不报错也不生效，和覆写未知组合立即报 `UnknownCompositeRecipe` 不一致。
  - 修复与验收：注册完所有组合/原子工艺后逐个校验 `disabled_recipes` ID，存在未知项统一返回未知工艺错误；补 API 直调非法/未知/重复禁用项测试，并在验收中确认禁用确实影响候选选择。

- [ ] **R2-P1-15 配置名称解析有子串模糊回退，合法原子名会被解析成另一条组合工艺**
  - 原因/现状：`aic-cli/src/config.rs` 的 `resolve_process` 先调 `CATALOG.find_composite_recipe`（精确失败后做中文子串模糊查找），之后才查原子配方。原子配方中文名“壤晶废液”恰是内置组合名“壤晶废液（提纯闭环）”的子串，所以配置里写“壤晶废液”会命中组合工艺而非该原子配方；`recipe_overrides/disabled_recipes` 的意图可能完全反转，其他物品/建筑/配方解析也有未提示模糊回退。
  - 修复与验收：配置标识只接受唯一精确 ID 或唯一中文名，歧义/仅模糊命中时报错并列出候选；模糊搜索只保留给交互式 `aic data` 查询命令。补“壤晶废液”必须解析到原子配方、拼写不完整/多候选报错的测试，并验证非法项不修改状态。

- [ ] **R2-P1-16 同相位不同阶数阵列的发射器分组规则与文档“按相位”不一致**
  - 原因/现状：`docs/design/03-planner.md` 描述按明/晦/衡相位分开核算，`planner/formation.rs` 的 `build_formation_lanes` 实际按 `recipe.default_building()` 分组（同相位不同阶使用不同 `array_*_t?` 建筑），`collect_formation_emitters` 再逐 lane 相加，若通过覆写让同相位同时使用 3 阶和 4 阶配方会各自取整/算链并可能重复计发射器。
  - 修复与验收：与实机/需求确认“相位×阶数/兼容性”的跨区域共享/串链规则；按同一明确键聚合 lanes 或将其写入能力表禁止混用，并同步测试/文档。补同相位多层四合配方覆写、不同相位同阶、不同阶不可共享等断言。

- [ ] **R2-P1-17 多地区 `bp check`/`bp sim` 遇到首个地区失败就中止，后续地区结果丢失**
  - 原因/现状：`aic-cli/src/commands/blueprint/mod.rs` 对每个地区调用 `run_on_save`，后者遇阻塞错误 `bail!`，外层循环立即返回，后续地区不输出；与“支持多文件/通配符/目录按地区连续运行”的定位不符，用户一次看不全问题。
  - 修复与验收：循环收集每个地区的渲染结果与错误计数，全部处理完再返回非零退出码；对“第一地区坏、第二地区好/坏”写 CLI 集成测试，断言两侧报告都出现且退出非零，单地区行为不变。

- [ ] **R2-P1-18 阵列串链/相邻发射器/容量推演规则仍硬编码在规划器算法，而非数据能力表**
  - 原因/现状：`planner/formation.rs` 写死 `MAX_FORMATION_CHAIN_ZONES = 3`、`MAX_BIPOLAR_PER_ZONE_PAIR = 2`，`chain_emitters` 只按 `capacity` 为 1、2 或其他做分段近似，各阶公式也固定；`docs/design/01-architecture.md` 与 `07-production.md` 把阵列规则定位为数据/能力表。改规则必须改核心算法，易与 `aic-data` 的 `FORMATION_RULES` 脱节。
  - 修复与验收：将链长上限、每区对相邻发射器上限、容量适用规则放入 `aic-data` 的阵列/能力定义，规划器按数据驱动通用 DP；用“修改测试数据上限/容量而不改算法”单测证明可演进。

- [ ] **R2-P1-19 速率/台数极大有限值会饱和或溢出 u32，形成错误结果或 panic**
  - 原因/现状：`request.rs` 只校验目标速率有限且不低于 `1e-4`，没有上界；`safe_ceil` 对超大值 `as u32` 饱和到 `u32::MAX`，`report.rs` 的 BOM 合并用普通 `u32 += actual_machines`，多配方时 debug 可 panic、release 回绕；约 `2e11/min` 即可触发荒谬台数。
  - 修复与验收：为速率、倍率、台数定义可接受上界并做统一校验；`safe_ceil`、台数汇总、功率/数量乘法全部改 checked 运算，溢出返回中文强类型 `PlanError`，不静默饱和；补 `1e-4±ε`、0/负数/NaN/±Inf、超大有限值、次正规正数、多目标累计溢出测试，并验证失败不会产生部分结果。

- [ ] **R2-P1-20 环境/阵列缺口只藏在中文 warnings，缺少可供 UI/测试消费的结构化结果**
  - 原因/现状：`PlanResult` 没有环境/阵列缺口字段，所需/分配/缺口数量只拼进 `warnings[].message`（`environment.rs`/`report.rs`）；集成测试因此只断言包含“环境设备”“缺口”等文案子串，改一句话就误报，真实数量变化反而可能漏测。
  - 修复与验收：在 `PlanResult` 暴露结构化的环境/阵列缺口（所需、分配、地区上限、缺口、状态枚举/来源域），渲染器只负责从结构生成中文文案；测试断言数量与枚举，保留一条渲染文案测试，补超限/刚好满足/无需求等边界。

- [ ] **R2-P1-21 前端规划请求/报告 TS 类型缺少后端已有可选字段**
  - 原因/现状：`web/src/domain/planTypes.ts` 的 `PlanRequest` 没列 `production_targets/custom_composites/building_limit_overrides/resource_limit_overrides`（后端已有，当前 UI 暂未用）；手写镜像没有契约检查。短期缺字段不会在现有 UI 报错，但任何新调用方/后端字段改名都可能静默 undefined。
  - 修复与验收：主方案随 R2-P1-38 类型生成解决；在此之前补齐字段并在 HTTP 边界加 schema/运行时校验，给对应可选字段补类型与序列化样例测试，禁止新增未校验的 `as unknown as`。

### 会话、存档、服务端与桌面

- [ ] **R2-P1-22 `StepTicks` 在所有者异步任务里同步跑最多 1200 拍，阻塞调度且与前端超时失配**
  - 原因/现状：`runtime.rs` 的 `step_ticks_inner` 在 Tokio actor 任务中同步循环 `step_all_regions_once`，不像磁盘 I/O 走阻塞池；前端 `gameTransport.ts` 固定 8 秒等待 `ack`。大存档/慢机/调试构建时可能先报“操作响应超时”，后端实际仍在跑/已完成，用户重试会叠加。
  - 修复与验收：保留单所有者串行语义，把重计算移到阻塞线程池（临时移交所有权并归还）或分有上限的小批让出调度；让前端超时与最坏耗时匹配或增加进度/完成回执。补 1200 拍真实耗时与并发响应性测试，确认超时后不重复步进。

- [ ] **R2-P1-23 `CreateSaveParams` 混合存档输入、蓝图目录路径和流程开关，并接受非法 `paused=true, load=false`**
  - 原因/现状：`runtime.rs` 中 `CreateSaveParams` 同时含 `builtin_blueprints_dir: PathBuf`、`load`、`paused`；`load=false, paused=true` 被接受后静默丢弃 paused，路径适配也混入领域参数。错组合只在运行时显形，后续换蓝图标源/持久化要改整条签名。
  - 修复与验收：拆成 `CreateSaveInput`（名称/种子等）与 `OpenSessionOptions`（`StayIdle | Load { paused }`），蓝图目录作为种子加载器/端口注入；若保留扁平参数至少入口拒绝 `paused && !load`。补非法组合、加载/不加载两种路径的显式测试并同步文档。

- [ ] **R2-P1-24 活跃存档改名后不通知当前 WebSocket 连接，状态依赖前端本地打补丁**
  - 原因/现状：`runtime.rs` 的 `RenameSave` 更新活跃会话 `active.save_name` 后不发送任何消息，`ServerMessage` 没有改名事件；前端仅因本页 `renameSave` 成功而 patch `session.save_name`。其他连接、重连或未来客户端会看到旧标题，和各处都从权威帧推导的原则冲突。
  - 修复与验收：增加带 `save_id/name` 的权威事件或重发修订后快照；客户端按 session/save 身份过滤过期事件并删除本地补丁；补“改名后当前连接收到新名、旧事件/旧 id 被忽略、重连拿到新名”的运行时/WS 集成测试。若明确不做事件，应在协议文档写明并去掉本地补丁依赖之前重新评估。

- [ ] **R2-P1-25 桌面端仍先绑定再释放端口探测，存在 TOCTOU 且探活无法确认自家 sidecar**
  - 原因/现状：`desktop/src/main.rs` 的 `reserve_local_port` 先绑定端口再释放，子进程按该数字重新绑定；`wait_for_server` 只验证 TCP 可连接，可能探到其他本机程序刚抢占的端口或以错误页面就绪。频率低但属于真实启动竞态。
  - 修复与验收：让 `aic-server` 支持 `--port 0` 自绑定并通过受控 stdout/父子 IPC 上报真实监听地址，父进程据此打开窗口并校验（PID/随机令牌/只接受本机），删除先绑后放与单纯 TCP 探测；补端口占用/冲突/子进程异常退出启动测试。

- [ ] **R2-P1-26 自动存档裁剪删除失败被吞掉，无日志且仍返回成功**
  - 原因/现状：`saves/store.rs` 的 `prune_auto_snapshots` 对每个旧自动快照执行 `let _ = fs::remove_file(path)`，失败完全忽略，函数仍 `Ok(())`；`07-saves.md` 却称裁剪失败只记录警告。磁盘只读/文件占用时自动存档不再受 10 份上限约束，用户与日志都看不到堆积。
  - 修复与验收：逐份带 `snapshot_id`、路径与错误原因 `warn!`，定义部分失败返回值语义（汇总错误或明确“保留旧档并告警”），不要无条件成功；补只读/占用/删除中途失败测试，断言上层能观察或至少测试捕获日志与保留数量。

- [ ] **R2-P1-27 槽内“最新存档”和自动裁剪依赖墙钟 `created_at_ms`，时钟回拨会删除新进度**
  - 原因/现状：`saves/store.rs` 的排序/保留由墙钟毫秒主导，序号仅在同毫秒打破平局；系统时钟校准、虚拟机休眠后回拨会让刚保存的快照时间小于旧快照，变成“最旧”被优先裁剪，“加载最新”也回到旧进度。
  - 修复与验收：在槽内引入持久化单调提交序号（或用不倒退的逻辑时钟并严格处理同毫秒），所有排序/最新选择/裁剪/列表使用该顺序；补时钟回拨、两次同毫秒、跨重启读旧存档后继续保存的测试，确保新状态不会被裁剪或误判旧。

- [ ] **R2-P1-28 历史快照解码只检查 `version`，容量/计数/相位不变量可被篡改并静默修正**
  - 原因/现状：`aic-game/src/history.rs` 解码后不验证各 `VecDeque` 是否超过 60/24/14、`pending_1h.count < 60`、`pending_12h.count < 12`、`ticks_since_sample < 120` 及 `pending_1m_*` 与零相位一致性；`HistoryTracker::new` 用 `% 120` 静默纠正非法值，u8 计数累计也无溢出保护，debug 可能 panic。
  - 修复与验收：解码/加载后验证全部历史结构不变量与计数，非法整档拒绝或显式列出错误，不在构造器里悄悄回退；计数使用安全宽度/checked 逻辑。补容量越界、半桶余数错位、相位越界、pending 计数不一致、重复采样等篡改测试。

- [ ] **R2-P1-29 观测层有半成品：节点速率无人消费，反应池“有界永久”读档后丢失，两种永久语义不一致**
  - 原因/现状：`telemetry/mod.rs` 每拍为全部节点维护 `RateWindow`，但 `node_rate_per_min` 全仓无调用、`SimFrame` 无节点速率字段，`node_passed_total` 也是白算；`reactor` 的“6 条 LRU 永久记忆”只在当前会话内存存在，`channels.rs` 读档只从活跃通道重建，非活跃历史记忆消失；单通道却通过 `SaveSnapshot.last_recipe` 跨档保留。文档却把两者都叫永久。
  - 修复与验收：做明确取舍并实现完整：节点速率要么接协议/前端展示并定义清空与停流语义，要么删除相关每拍成本；反应池记忆要么持久化入档并限界（LRU、失效清理），要么改称“会话级记忆”并在 UI/文档/测试说明不跨读档。补节点速率投影、反应池容量/LRU/读档消失或恢复、单通道跨档保留测试。

- [ ] **R2-P1-30 环境满足标记与 `activated` 的去抖名为去抖、实际立即直通；环境实时闪烁仍是开放问题**
  - 原因/现状：`StableState<T>` 文件头宣称覆盖设备状态、环境满足标记、阵列阶数等，但 `telemetry/mod.rs` 的 `observe` 中环境 `state.update(active, active)`、`activated.update(raw_activated, raw_activated)` 都把 `immediate=true`，等于每个原始变化当拍直通；只有 `status` 等部分字段有 3 拍迟滞。旧 REVIEW 的“根治环境闪烁”与 TODO 仍列的环境实时闪烁相矛盾。
  - 修复与验收：先为每个 `StableState` 字段写预期真值表（恢复是否需要即时、异常降级要几拍、手动关闭是否立即），测试环境/激活/状态/断电/阵列各自的边沿行为；需要保持的字段按真值表修实现，不需要的字段修正注释/文档，不再宣称已覆盖。继续把环境闪烁列为已知待复现问题，按实机画面确认与颜色/图层重建是否也有关。

### 前端状态、领域双写、引擎与测试

- [ ] **R2-P1-31 前端 `frame` 只校验 `session_id/layout_rev`，重连或切基地时可能接受错地区/错基地帧**
  - 原因/现状：`gameStore.ts` 收到 `frame` 只要 session/layout_rev 匹配就写入 `simFrameBuffer` 并更新仓库/功率/设备详情，没有校验 `frame.region === viewRegion && frame.zone === viewZone` 或订阅请求代次。重连时服务端先发默认视角首帧，客户端 `applySnapshot` 保留旧视角再异步补发 `subscribe`，窗口期会把错误地区的库存/功率/设备状态写进来；`simItemsLayer` 自行过滤只掩盖画面，仍可能让 HUD 闪烁或停留错误状态；`selectView` 失败也只写错误不回滚。
  - 修复与验收：帧入站同时匹配当前 region/zone 与最近一次订阅代次；为 subscribe 维护请求代次/回执，切基地失败时回滚本地视角或保持旧数据，旧代次帧丢弃；补“非默认基地重连收到默认首帧”“切基地旧帧迟到”“subscribe 失败/超时”测试。

- [ ] **R2-P1-32 TS 路径展开对空点集/斜线静默截断，和 Rust `expand_path` 返回 `InvalidPath` 不一致**
  - 原因/现状：`geometry.ts:342-362` 对空 `pts` 直接返回 `[]`，斜向线段 `continue` 跳过继续拼剩余段，而 `aic-sim/src/factory/geometry.rs` 对 `pts.is_empty()` 和斜线返回 `InvalidPath`。前端预览/静态拓扑因此会把非法蓝图画成缺一段的合法路径，并可能错连；文件头却声称严格对齐 Rust。
  - 修复与验收：TS 几何解析返回显式错误列表/结果类型，在预览与校验显示而不静默；长期由 Rust 导出解析后的权威几何/共享样例。补空路径、非相邻点、斜线、重复点、边界坐标的 TS/Rust 对照测试，确保相同输入同时接受/拒绝。

- [ ] **R2-P1-33 前端管道层归属仍按 `role.logistics.channel==='pipe'` 特判，与统一 `HeightRange` 空间规则分叉**
  - 原因/现状：`geometry.ts` 的 `isPipeLayerBuilding/isPipeHeightBand`、`buildingLayer.ts`、`logisticsLayer.ts` 仍按角色猜管道层，只有局部再查高度；文档却主张按建筑 `height_range` 相对管道高度判断。当前数据里高度 3–3 的只有两个 `pipe_*` 定义所以巧合一致，一旦新增非物流的 3–3 设备或调整高度，就会错误进入 ground 占用表或被画到错误层，造成假冲突/错误层级。
  - 修复与验收：占位归属与绘制带统一由 `height_range`/管道高度推导（`below/pipe/above`），仅路径本体绘制按物流通道区分；补 1–3 带支架分流器、3–3 悬空管道准入口、3–3 非管道设备、1–3 生产设备与跨层管道在 TS/Rust 中的一致性测试。

- [ ] **R2-P1-34 删除存档/快照后没有失效在途详情请求，迟到响应可回写已删对象；全局 `actionBusy` 归属不清**
  - 原因/现状：`gameStore.ts` 的 `loadSaveDetail` 用 per-save 请求序号防乱序，但 `removeSave/removeSnapshot` 成功后只清部分字段，不递增该 save 的序号/取消请求，也不清理 `saveDetailLoading/Errors`，删除前发出的详情响应回来后仍通过序号检查写入幽灵详情；一个 `actionBusy` 服务创建/打开/保存/重命名/删除/退出等所有动作，各动作 catch/成功后直接置 false，后发动作的 busy 可被更早动作迟到响应清掉，store 本身无法识别重叠。
  - 修复与验收：每个资源维护独立请求代次/`AbortController`，变更/删除时递增并清空关联 loading/error/detail，迟到响应一律丢弃；mutation 使用 scoped busy/error 或动作令牌，不共享一个布尔。补“详情未返回时删除 save”“删除快照后列表/详情刷新”“慢保存与快删/快退出竞态”的 store 测试。

- [ ] **R2-P1-35 `gameStore.ts` 仍混合五类职责，全局忙碌/错误状态串扰**
  - 原因/现状：约 820 行同时持有 WebSocket 连接与重连、实时帧/检视/仓库、视口图层/相机、本地存档列表/详情/CRUD（含手写序号）、桌面退出能力五类状态；文件头注释仍称“权威保存版本”，该字段早已不存在。随着编辑命令增加会继续膨胀，是旧 REVIEW 的核心判断且仍成立。
  - 修复与验收：拆成 `gameSessionStore`（连接、会话、实时帧/检视/仓库/播放）、`savesStore`（列表/详情/CRUD/各自 action 状态）、`viewportStore`（视图/图层/相机），建立 store 间单向依赖或显式服务边界；按资源分离 busy/error 并同步 `docs/design/09-frontend.md`。补拆后各 store 独立交互测试与现有 gameStore 行为等价回归。

- [ ] **R2-P1-36 `TopDownViewport` 生命周期/资源所有权脆弱：`host.innerHTML`、初始化失败泄漏、销毁不完整、未拆 controller**
  - 原因/现状：`TopDownViewport.tsx:539` 在 `app.init` 成功后直接 `host.innerHTML=''` 再 append canvas，清空 React 拥有的宿主节点（当前恰好无 React 子节点所以没立刻报错，但所有权危险）；`app.init` 抛错直接 return 不销毁可能已部分创建的 Application/WebGL 资源；清理只在 `appRef.current` 存在时 destroy，且 never 调用 `simItemsLayer.destroy()`；反复重建静态/overlay 层用 `destroy({children:true})`，无法区分共享 `GraphicsContext` 与自有上下文，Pixi 8 下部分自有资源不能被正确释放，目前靠整个 app 销毁兜底。
  - 修复与验收：React 渲染专用子节点容器/ref 挂 canvas，不用 `innerHTML`；init 用 `try/finally` 在失败/卸载竞态销毁半成品；卸载显式清理监听、ResizeObserver、ticker、matchMedia、store 订阅及 `simItemsLayer`；明确 owned/shared 图形资源释放规则。抽出 `ViewportController`/相机与交互纯逻辑，补初始化中卸载、init 失败、重挂载、destroy 次数和共享图标不被错误销毁测试。

- [ ] **R2-P1-37 `simItemsLayer` 过大且混职责：硬编码颜色、双重图标加载、模块级缓存、2Hz 每帧全量重画外观**
  - 原因/现状：`simItemsLayer.ts` 约 657 行混合在途插值/离队状态机、16 个硬编码流体物品色（`FLUID_ITEM_COLORS/CATEGORY_DOT_COLORS`）、设备状态微灯、全局纹理缓存；同一图标准备用 `Assets.load` 又 `new Image()` 再次解码采样；`redrawAppearance` 在每个新帧因外观版本变化对全部可见物品 `tile.clear()` 重画八边形等，哪怕只是冷却变化、物品外观未变；`textureCache/color` 模块级缓存跨组件驻留。
  - 修复与验收：拆独立状态微灯层、把流体/分类色迁回 `aic-data` 或导出展示元数据；图标一次加载/复用同一纹理采样，缓存有清晰生命周期和失败重试；按 `(itemId, LOD, alpha 等)` 缓存外观，只在视觉属性变化时重画 Graphics，位置随时间只更新 transform；补 sync 对相同外观不重画、不同 LOD/压暗重画、离队/转化/clear/destroy 测试及满载性能基准。

- [ ] **R2-P1-38 Rust→TS 协议/报告类型纯手工镜像，构建门禁不能防字段漂移**
  - 原因/现状：`web/src/domain/types.ts/gameTypes.ts/planTypes.ts` 全部手写并声称严格镜像 Rust serde；`planTypes` 已有未同步字段；`catalogData.ts` 用 `as unknown as ItemDef[]` 对生成 JSON 直接断言，没有运行时/生成期 schema 校验。`just catalog-check` 只比对 Rust 导出与 JSON 文件一致，不检查 TS 类型与 JSON/Rust 一致；测试也在手写 TS fixture 上自洽，无法发现与真实协议整体偏离。
  - 修复与验收：用 `ts-rs` 等从 Rust 导出协议/报告/CLI 编辑命令类型，纳入 `just check` 与 `catalog` 生成校验；至少对生成目录、HTTP 响应、WS 消息加运行时 schema/契约测试与 golden JSON（覆盖 `idle/snapshot/frame/ack/auto_saved/pong` 与所有 ClientMessage 变体、可选字段省略、snake_case 枚举、数值范围）。移除 `as unknown as` 双重断言，字段变更必须让构建失败而非靠记忆同步。

- [ ] **R2-P1-39 前端测试体系分层缺失：现有 Node 纯测不错但太窄，组件/DOM/Pixi/浏览器全空白**
  - 原因/现状：`web/vitest.config.ts` 固定 `node` + `include: ['tests/**/*.test.ts']`，99 条用例覆盖 `simMotion/gameStore/geometry/recipes/itemTree/gallery` 等，核心数值测试如 `simMotion.test` 质量高，但 89 个 TSX 无任何渲染测试，`topology.ts`（约 525 行）零直接测试、`camera.ts/tween.ts/preview.ts/blueprintStore.ts/galleryStore.ts/usePlanSolve.ts` 零测试；无 jsdom/RTL/user-event/axe/Playwright/coverage provider，布局、焦点、Radix 组合、Pixi 生命周期、真实 WS 接管全部靠人工。部分现有测试脆弱：`itemTree.test` 硬编码约 20 个真实配方/物品 ID，`planStore.test` 只测 reset 且中段操作未断言生效，`formations.test` 绑定“4阶阵列”中文名，`canvasPresentation.test` 颜色采样只有一个有效像素无法证明 alpha 加权，`gameStore.test` 四份复制粘贴 `FakeSocket` 且不驱动 `onmessage`。
  - 修复与验收：建立三层：`test:unit` 保留 Node 快速纯逻辑，先补 `topology.test.ts`（桥接/方向/暗管/仓库存取线/链路追踪）、`camera.test.ts`（四角逆变换/缩放锚点/pan/fit）、`blueprintStore.test.ts`（缓存/合并/迟到响应/非法 intended）、`gameTransport.test.ts`（共享完整 FakeWebSocket：500ms→4s 退避、ack 超时、非法帧、4001、旧代次）；扩 `displayPrefs`（非法返回值/并发保存）、`geometry`、`recipes`、`planFormat`、`usePlanSolve`（假时钟+abort+去抖）及 `usePageBack`。`test:component` 新增 jsdom/happy-dom + RTL + user-event + jest-dom，include `.test.tsx`，覆盖 EntityDialog/图层 Popover/仓库 Esc 与草稿/设置失败/检视终态/断线冻结/键盘 Shell。`test:e2e` 用 Playwright 独立配置：真实 Chromium+Pixi 初始化/绘制/选择/缩放/旋转/resize/卸载、真实 WS 双页 4001 接管、核心页面流程、固定 viewport 关键区视觉基线（无动画、遮动态 tick）、axe 与键盘冒烟。新增依赖只进 devDependencies；先对 domain/engine 设局部覆盖率阈值，不追求全局数字。按测试专项审查的优先级实施，避免继续堆更多只读当前目录快照的测试。

- [ ] **R2-P1-40 `pnpm dev/build` 不会自动生成/校验 `catalog`，与设计文档承诺不符**
  - 原因/现状：`docs/design/02-data.md` 称前端开发/生产构建都先跑 catalog；实际只有 `just web/web-build/web-check` 在调用 `pnpm` 前跑 `catalog`，`web/package.json` 的 `scripts.dev` 只是 `vite`、`build` 只是 `tsc -b && vite build`。直接 `pnpm dev/build` 会用旧/不存在的 `web/src/generated`，更新 `aic-data` 后可能调试或打包旧目录。
  - 修复与验收：让 `pnpm dev/build/typecheck/test` 通过显式脚本检查生成目录哈希/自动运行 catalog（注意不要破坏纯前端可离线模式），或在文档明确只保证 `just` 入口并在直接 pnpm 时给出清晰失败提示；CI 继续保留 catalog-check，补“干净检出不先跑 just 也能得到提示/生成物”的验证。

- [ ] **R2-P1-41 开始界面把存档列表读取失败伪装成“暂无可用存档”**
  - 原因/现状：`refreshSaves()` 失败会写 `savesError` 并保持 `saves=[]/loading=false`；`GameStartScreen` 不读 `savesError`，继续按钮只显示“正在读取存档…”或“暂无可用存档”，`GamePage` 的浮条也不显示它。网络/本机服务异常时用户会以为存档丢了，且没有重试入口。
  - 修复与验收：开始界面呈现明确的加载失败状态、错误原因与“重试/查看存档页”入口，仅在请求成功且列表为空时显示“暂无可用存档”；统一与 SavesPage 的列表错误来源，补加载中/成功空/失败重试状态测试。

- [ ] **R2-P1-42 设置页数据状态读取/恢复结果不诚实，失败仍报成功且丢弃后端原因**
  - 原因/现状：`SettingsPage` 的 `fetchDataStatus()` 失败直接 `setDataStatus(null)`，加载中/失败/确实无数据都显示“当前没有可恢复的内置蓝图”；恢复操作始终可点，`restoreBundledData` 成功后 `await loadBlueprints(true)` 的布尔结果被丢弃，即使列表刷新失败也显示“已恢复 N 份”并成功分支；渲染恢复失败只显示固定“请稍后重试”，不展示后端保存的具体 message。
  - 修复与验收：将 status 改成 `loading/error/ready(data)` 三态，加载完成前禁用恢复，显示错误与重试；恢复后区分“服务端已覆盖但列表重载失败”，失败时保留后端错误文本并给出下一步；补每个失败分支的状态测试与防重复提交行为。

- [ ] **R2-P1-43 仓库弹窗的数量编辑 Esc 会关闭整个弹窗，右上角关闭还会带回旧草稿**
  - 原因/现状：`WarehouseDialog` 输入框 `onKeyDown` 在 Esc 时 `stopPropagation()` 并清 `editingItem`，但 Radix Dialog 的 `DismissableLayer` 在 document 捕获阶段监听 keydown，早于 React 冒泡处理；`Dialog.Content.onEscapeKeyDown` 只在 `entityOpen` 时阻止默认，没检查 `editingItem`，所以按 Esc 会直接关闭整个仓库。`onOpenChange(false)` 路径会清 editing/draft，但右上角 X 直接 `setWarehouseOpen(false)`，弹窗组件常驻不卸载，重新打开会回到旧编辑态/旧 `draftValue`，可能误提交过期草稿。
  - 修复与验收：抽出唯一 `closeWarehouse()` 清理编辑状态与草稿，X、Esc、遮罩、外部 store 关闭全部走同一路径；在 `Dialog.Content.onEscapeKeyDown` 优先检测编辑态并只取消本次编辑；编辑态随弹窗内容卸载也可。补键盘 Esc/遮罩/X/成功后重开、草稿不残留的组件交互测试。

- [ ] **R2-P1-44 断线期间通道进度仍按本地 rAF 推进，显示虚假的 100% 和 0 秒**
  - 原因/现状：`ChannelProgressRow` 只要 `detail.status==='working'` 且无停滞原因，就持续用 `sampleSimElapsedTicks(performance.now())` 扣减剩余拍；WebSocket 进入 `reconnecting/superseded/idle` 时只更新 `wsStatus`，不清空/冻结帧缓冲，旧帧 `paused=false` 时本地时间无限增长，最终显示 100%、剩余 0 秒，重连后又跳回。
  - 修复与验收：插值时钟绑定“connected 且帧未超过生命周期/时间阈值”，断线或超时冻结进度、停止 rAF 并显示“同步中断/数据陈旧”；恢复连接后以权威新帧重新锚定。补断线/重连/页面隐藏再回来/超时测试，确保不伪造完成。

- [ ] **R2-P1-45 `PageHeader` 左区不可收缩，长蓝图名/多标签把右侧操作挤出视口**
  - 原因/现状：`ui/PageHeader.tsx` 左侧容器 `shrink-0`，其中 `h1.truncate` 与完整 `subtitle`（蓝图预览直接拼接 tags 或完整 ID）没有最大宽度约束；只有子元素有截断声明，父容器按 max-content 占位且不能收缩；右侧 `actions/children` 为单行。长用户名称、多个标签或长 ID 在 1024/1280 宽下会把状态标签、筛选/搜索按钮挤出可见区。
  - 修复与验收：左区改 `min-w-0 flex-1` 并给标题/副标题/标签宽度预算与截断 `title`，窄屏按断点隐藏次要信息或允许换行；补超长名称+多标签在 1024/1280 视口的布局/截图回归，确认右侧操作始终可点击可见。

- [ ] **R2-P1-46 多处必要文字对比度低于 WCAG AA**
  - 原因/现状：`index.css` 的 `--muted-foreground:#666e7a` 在纯白约 5.15:1，但 `placeholder:text-muted-foreground/70` 在白底/灰底约 2.7–2.8:1，新游戏名称、仓库搜索等三处 placeholder 承载必要说明；`--destructive:#d92d20` 在白底约 4.83:1，在 `bg-destructive/5`/`/10` 红底上约 4.08–4.47:1，而 11–12px 错误条、Badge 多为常规字重，低于小字号 AA 4.5:1。
  - 修复与验收：placeholder 不再降低必要文字透明度或单独定义更深 placeholder token；加深 destructive 文字或调整红底透明度使 5–10% 底上达 4.5:1；补一个对比度计算测试覆盖常用 token/组合，避免后续调色回归。

- [ ] **R2-P1-47 计划/图鉴 Tabs 的 `aria-controls` 指向不存在的面板，游戏侧栏页签是半套手写 ARIA**
  - 原因/现状：`PlanPage`、`GalleryPage` 只把 `Tabs.List/Tabs.Trigger` 放进 `Tabs.Root`，条件渲染的表格/列表在 Root 外，没有 `Tabs.Content`，Radix 生成的 aria-controls 指向不存在 id，也没有 tabpanel；`GameDeviceSidebar` 手写 `role=tablist/tab/aria-selected`，没有 tabpanel 关联、roving tabIndex 或左右方向键处理，三个页签都常驻 Tab 序列。
  - 修复与验收：把实际内容纳入真正 `Tabs.Content`（外层 Root 包住触发器与内容），侧栏复用 `ui/Tabs` 或实现完整 WAI-ARIA tabs（方向键、Home/End、roving、`aria-controls/labelledby`、tabpanel）；若只是互斥按钮组则改 `aria-pressed` 控件组，不冒充 tabs。补键盘导航与可访问树测试。

- [ ] **R2-P1-48 补 Rust 机制/边界回归测试并修复依赖缺陷的夹具**
  - 背景与原因：本轮实测 Rust 158 条全过，但审出的多个 P0 正处于未覆盖区：`restore.rs` 未测零拍快照/伪造环境/节点脏字段；`initial_items` 只测非法物态不测容量；反应池自动清槽只看 `overflow_cleared>0` 不锁阶段/精确清槽；`mechanics.rs` 大量武陵夹具靠“无总线跳过校验”成立；planner 长黄金用例缺通用守恒/错误枚举/溢出；blueprint `LayoutOnly` 测试样本无 core。
  - 修复与验收（按修复 P0 先后补失败测试）：①新增 `restore_contracts` 负向矩阵（tick=0 空设备清预装、篡改 `active_environment`/供气不匹配、准入口窗口/累计/不适用字段、非法 outcome/重复 offset/冷却）；②新增满仓策略参数化矩阵（`OutBeforeIn/MultiPassConverge/SinglePassStrict`）与反应池清槽逐拍阈值/精确清槽件数/同拍新料/产物不重复计消耗；③规范武陵连通总线夹具替换依赖漏洞的测试，补零组件/断链/IO 不贴合反例；④`initial_items` 0/恰满/+1/共享槽/双燃料边界与 `rate` 边界表驱动；⑤planner 全部错误枚举+不修改输入、速率/上限溢出、逐物品/配方/BOM/功率/资源/告警结构化守恒断言，仅保留少量命名清楚的长毕业黄金回归；⑥blueprint 有/无/非法 core 的 `LayoutOnly` 坐标一致性、四角旋转带路径与空/单路径边界。

- [ ] **R2-P1-49 补 CLI/Server/Game/Desktop 进程级与失败注入测试**
  - 背景与原因：`aic-cli` 只有 6 条解析/渲染单元测试，没有 `tests/` 真实二进制测试，输出覆盖输入这类数据丢失不会被发现；`aic-game/tests/runtime.rs` 只测正常状态/旧连接拒绝，错误参数、写盘失败、自动存档与手动保存并发、WS 完整载荷均无检查；`aic-server` 只测路由/quit 通知，不启动 main，不测信号保存与失败保留；`desktop` 仅 2 条文案单元测试且被排除主 workspace、`just check` 也不跑其测试。
  - 修复与验收：①新增 `aic-cli/tests/commands.rs` 用 `env!("CARGO_BIN_EXE_aic-cli")` 起真实进程，临时目录覆盖 TOML 合法/别名歧义/错误、`--out/--save-out` 冲突与失败字节级保留、检查有错仍输出并返回非零、export 增量/差异/缺失、成功原子替换；②`aic-game` 新增 `runtime_failures`/`ws_protocol` 测写盘/删除失败无副作用、保存/关闭/切档/自动存档/删除交错、非法/缺失命令参数、所有响应载荷字段/顺序、重连 ping-pong 与 4001、改名/订阅错误；③`aic-server` 真实进程测活跃会话 quit/信号退出前保存、失败保留/告警、启动绑定失败、日志轮转、quit 与信号并发；④`desktop` 给 `request_quit` 起本地 HTTP 服务测 2xx/4xx/非 JSON/断连/超时，并用可控子进程测启动就绪/端口占用/异常退出/关窗保存失败保持窗口；在 justfile 增加 `desktop-test` 并纳入 check 或明确平台 CI。

- [ ] **R2-P1-50 消除测试确定性与运行成本风险**
  - 原因/现状：`aic-game/tests/runtime.rs` 用两次真实 `thread::sleep(2ms)` 强制时间排序，自动存档测试虽暂停时间却用 `spawn_blocking(sleep 10ms)` 迭代轮询最多百次，依赖慢盘/高负载时序；`aic-server/tests/game_session.rs` 原始 WS 握手循环无超时，逐字节 `read_exact` 在服务不响应时可能挂死；测试临时目录自行拼 PID/进程路径，无 RAII，断言失败留下残留；`sim_integration.rs` 8 条约 16.7s 主要长仿真，`just test` 固定承担，而快的边界单测很少。
  - 修复与验收：用可控时钟/持久化提交序号替代真实 sleep 排序，自动存档轮询改用 fake clock/确定性 I/O 同步；原始 WS 握手/读帧统一套 `timeout` 并加半帧/不响应负例；改用 `tempfile::TempDir` RAII 与可读失败上下文；慢毕业仿真保留少量验收并单独 task，常规 test 跑快核心+短拍边界；评估 `just check` 中 `tsc --noEmit` 与 `tsc -b` 重复耗时后优化。

### 数据、模型与工程边界（P1）

- [ ] **R2-P1-51 传输接管与连接状态命名契约仍有未统一项**
  - 原因/现状：前端 `GameSessionTransport` 实现只按 WebSocket close code `4001` 判“被接管”，`gameTypes.ts` 注释/旧设计还写 `reason==='superseded'`；`09-frontend.md` 与注释把连接态写为 `open`，代码实际是 `connected`；`types.ts` 文档区把区域字段写成 `supports_luminance_projection` 而真实生成字段是 `supports_formations`。这些字段/状态名是文档和调试的契约，不统一会让人按错误条件实现接管或查错字段（`WarehouseBusSpec` 的 JSON 特例单列在 R2-P2-13）。
  - 修复与验收：决定接管以关闭码 4001 为唯一权威（那就删掉 reason 分支承诺）或代码兼容 `event.reason==='superseded'` 并补测试；文档与类型注释统一为 `connected`、`supports_formations` 等真实标识符，随 R2-P1-38 契约测试/生成类型一起防漂移。
- [ ] **R2-P2-21 清理重复实现/近似旧模块，避免两套口径长期共存**
  - 现状与原因：`aic-cli/src/render/tree.rs` 重新实现 `fmt_num`，近整数阈值 `1e-4` 且去尾零，而 `render/fmt.rs` 的 `format_compact_num` 阈值 `1e-6` 且固定两位，同数值在规划树/表格与仿真/数据表显示不同；`aic-sim/factory/grid.rs` 的 `BaseGrid`/`factory_inspect` 仍按地面/高架两张表展开，但实际上只给 CLI 预览用，名称/模块注释却容易被当成校验模型；`recipes.ts` 的 `recipePrimaryOutput` 注释存在不实回退，`histories`/sprites 等旧描述也在 P2-09。重复格式化/旧展示结构继续被新代码引用会扩大“两个口径”。
  - 修复与验收：统一使用 `render/fmt.rs` 一套数值格式化并明确精度规则，`tree.rs` 复用；为阈值邻近值、极大有限值（当前 `fmt_num` 可能 i64 饱和）补测试。在 `factory/grid.rs`/CLI 注释明确 `BaseGrid` 仅终端展示投影、不是碰撞/校验依据，后续若能直接用 `ValidationReport`/新布局视图替代则删除重复路径；同步移除无调用或误导性的旧 helper/文案，变更前 grep 消费方确认。

---

## 四、P2 — 文档、数据卫生、架构拆分、可访问性与清理

### 文档与注释（先写当前事实，不写过程日记）

- [ ] **R2-P2-01 设计文档的会话/观测/帧字段仍停在旧模型**
  - 现状与原因：`docs/design/06-session.md` 仍写 `RegionRuntime` 有 `recent_channels/recent_activations`，通道字段仍写 `blocked/stale`、单通道一槽、60 秒过期；`09-frontend.md` 也保留旧 `blocked/stale`。源码已经是 `SessionTelemetry`（`StableState`、永久单通道 + 有限 LRU 反应池、`ChannelHaltReason`、`missing_inputs`、`last_recipe` 等）与 `SimFrame.departed_items/formations[].channels`。`06-session.md` 还有部分新模型与旧段落并存。
  - 修复与验收：以源码协议为基准重写会话帧章节，逐字段写清永久/有界永久通道、6 条 LRU、单通道 `last_recipe` 入存档而反应池非活跃记忆仅在会话内、`halt/missing_inputs`、`departed_items`、`formation.channels`；删除旧字段/60 秒描述，并与实际 WS 协议样例或生成类型测试绑定，避免再次漂移。

- [ ] **R2-P2-02 全仓统一阵列术语与真实类型/字段名**
  - 现状与原因：`docs/design/02-data.md`、`03-planner.md`、`04-blueprint.md` 和旧 TODO 中大量出现不存在的 `FormationPhase`、`RecipeKind::Formation { phase }`、`EnvironmentMaintenance { gas }`、`projections`、`supports_luminance_projection`、`formation_phase`；源码真实名是 `FormationKind/FormationPolarity`、`RecipeKind::Formation { kind }`、`EnvironmentMaintenance { environment }`、`FormationRequirement { kind, units }`、`formations`、`supports_formations`、`formation_kind` 及新增的 `FormationMaintenance` 依赖图节点/边。文档还漏列了 planner 输出新增的 `FormationMaintenance` 节点边类型。
  - 修复与验收：统一用源码真实标识符重写受影响的类型/字段/枚举说明，中文规则统一“阵列类型/阶数（相位）”并给一次映射；删除旧名和“投影域”残留，更新 `03-planner.md` 的 GraphNodeKind/GraphEdgeKind 清单。长期减少逐字段抄结构体，改稳定契约/不变量并链接到自动生成 schema。

- [ ] **R2-P2-03 激活模型与三阶段时序文档仍描述旧倒计时/旧阶段**
  - 现状与原因：`docs/design/05-simulation.md`、`docs/game/07-production.md`、`08-tick.md`、`10-saved-state.md` 与 `aic-sim/src/world.rs` 的注释中仍有“最多 5 个待结算通道/激活倒计时归零续期/10s 周期与待结算数”等旧实现描述；当前源码是单槽能量 `activation_energy` 漏桶（`ACTIVATION_SLACK=2`、能量每拍按档位漏速扣减、续期可累计多件至上限 100，存档存 `activation_energy`/`last_recipe`）。同时 `settle_formation` 在 Phase C、`settle_post_transfer_devices` 补结算的阶段说明在文档/代码注释也不一致。
  - 修复与验收：游戏文档只保留玩家可观察规则（6–30/min、上游供应决定实际消耗、10s 阵列转化），设计文档写清当前能量模型、漏速档位/上限/存档字段与三阶段顺序；删除不存在的“5 个待结算通道”等描述。与 R2-P0-04/P1-07 完成后的最终阶段定义一起同步并加文档关键字检查。

- [ ] **R2-P2-04 速率/流量口径文档前后矛盾，TODO 自身也需保持单一事实**
  - 现状与原因：`docs/game/05-logistics.md` 先写实际流量/激活速度按最近 10s、6/min 颗粒度显示，紧接着又写管道实际流量与历史统计“本轮搁置”；旧 TODO 既把 RateWindow 当已完成又写管道实际流量未接。源码实际只把设备 `activation_speed_per_min` 投影给前端（20 拍窗+Median-3）；`node_rate_per_min` 无调用、协议无流量字段，传送带/管道实时流量和历史曲线、60m/24h/7d 展示都未接入。文档还把“60m 历史”误写成“60s 平均”。
  - 修复与验收：分成三句写清：静态容量（数据表）；当前仅激活速度使用 10s RateWindow+Median-3 且 6/min 步进；节点速率/传送带/管道实时流量及历史曲线尚未投影/展示，未来若接入仍用 10s 规则（历史长周期另算，不能混用）。删除“60s 平均”，让 TODO 只保留未完成项，不再出现“已完成”与“暂不接入”同时存在。

- [ ] **R2-P2-05 `docs/design/08-server.md` 的 WebSocket 章节仍是旧架构且与 06 文档矛盾**
  - 现状与原因：`08-server.md` 仍描述 `register_ws_connection()` 连接代次、`Broadcast` 滞后、每连接独立 `ViewSubscription`/检查点、`resync_after_lag`；当前源码没有这些符号，只有一个 `GameActor` 持有 `view/connection`，连接负责收发字节并转发消息，新连接接管旧连接收 `4001 (superseded)`。`06-session.md` 的新旧段落也需一起统一。另 `08-server.md` 与 `10-visual-and-canvas.md` 各有失效锚点 `#四实时阵列与协议`（实际标题已变为“四、实时帧与协议”）。
  - 修复与验收：重写 08 第三节为单所有者/单当前连接/旧连接被 kick/没有事件广播与重同步检查点/连接只转发；权威协议说明保留在 `06-session.md`，08 只写 HTTP/传输职责并正确链接。修两个失效锚点，并加本地 Markdown 相对链接/标题锚点自动检查。

- [ ] **R2-P2-06 游戏规则漏项、用户说明与已知缺陷不一致**
  - 现状与原因：`docs/game/00-overview.md` 只写供电桩覆盖 12×12，实际 `aic-data/src/buildings/power.rs` 中 `RelayTower/RelayTowerXiranite` 为 12×12，`RelayPole/RelayPoleXiranite` 为 7×7，均为 `Intersects`（`06-power.md` 也未列全）。总览/`09-frontend.md` 写点击传送带/管道等任意对象可查看运行态，但 8 类 1×1 物流功能件当前无详情永久加载；TODO 旧“环境实时帧闪烁”“阵列转化重影”的原因猜测也与现状不符（环境标志并不去抖；阵列旧 `spawnDepartingItems` 已删除，现用显式 `departed_items`，测试断言原地转化不发离队事件）。
  - 修复与验收：补全供电覆盖表与“相交即覆盖”说明；修正任意对象查看运行态的承诺（待 R2-P0-02 修复后写实际终态）；三条用户已知故障统一写成症状/复现/当前结论/待确认点，不写未证实的旧根因。同步 `00-overview` 与 `09-frontend` 的“当前实现边界”。

- [ ] **R2-P2-07 自动存档等重复事实源过多，逐字段抄结构体造成漂移成本**
  - 现状与原因：600 秒/暂停也计时/自动保存最多 10 份/保存失败行为至少重复在 `docs/README.md`、`01-architecture.md`、`06-session.md`、`07-saves.md`、`00-overview.md`、`10-saved-state.md` 六处，改一个值需要全改，新增观测层时已经漏同步；大量设计文档逐字段复述 Rust serde 结构体（`02-data.md`、`05-simulation.md`、`06-session.md`、`07-saves.md` 等），类型一改就过期（`FormationPhase` 即实例）。
  - 修复与验收：自动存档完整规则只留 `07-saves.md` 为主源，其余只写玩家可见结果并链接，关键常量（600s/10 份）用测试/代码校验；设计文档只保留稳定接口契约、不变量与流程，字段清单改为引用生成 schema 或明确“实现快照，以代码为准”并缩到少量核心契约，减少维护面积。

- [ ] **R2-P2-08 子目录 README 与设计文档的安装/构建/零分配说明有误**
  - 现状与原因：`web/README.md` 与 `desktop/README.md` 写 `just setup` 会安装依赖并下载/补齐字体；实际 `justfile` 的 `setup: install`，字体是独立可选 `just fonts`，不下载也能构建运行（根 README 已正确）。`aic-data/README.md` 宣称 `CATALOG` 是“零分配查询接口”，实际字符串查询 `to_lowercase()` 分配、`search_*`/`recipes_producing/default_recipes_for` 返回 `Vec`；`recipes/mod.rs` 注释写“24 份配方表”，实际 `machines/mod.rs` 的 `RECIPE_GROUPS` 有 27 个分组（含 arrays）。`02-data.md` 把 catalog 自动同步说成前端 dev/build 自动具备，实际只有 `just` 包装任务。
  - 修复与验收：README 改“setup=install-web+install-desktop；字体可选另跑 just fonts”；`aic-data/README` 限定零分配仅针对按枚举 ID 的 O(1) 查询并准确说明 Vec/字符串分配；模块注释不写死 24/27 或与实际 `RECIPE_GROUPS.len()` 一致并加简单测试。`02-data` 与 R2-P1-40 保持一致。

- [ ] **R2-P2-09 清理源码陈旧注释与不存在概念**
  - 现状与原因：`aic-game/src/history.rs` 文件头/注释仍称保存到独立 `history/<region>.json`，实际已入统一快照；`saves/model.rs` 仍写每个时间点目录/目录名；`session/protocol.rs` 注释称 `layout_rev` “每次布局变动递增”，实际当前恒为 1（应为未来布局变更预留并解释）；`gameStore.ts`/`GamePage.tsx` 文件头仍提不存在的“权威保存版本”；`domain/recipes.ts` 的 `recipePrimaryOutput` 注释称无显式主产物时回退唯一产物，实现只是 `.find(output.primary)`；`engine/sprites/index.ts` 的“53 座+8 件+2 通道=63/63 覆盖”与实际 70 建筑/60 套矢量/10 虚拟/物流定义不符；`engine/layers/zoneLayer.ts`、`domain/palette.ts` 仍用“投影/明晦投影/明晦阵列”旧术语。
  - 修复与验收：逐处改写成当前代码行为与真实数据计数（或删除容易失真的具体数字），术语统一为“阵列区/阵列类型/阶数/激活”，不把阵列叫环境或投影域；在相关模块拆分（P2-22..28）时顺手清理同一文件内过时注释并同步测试。

- [ ] **R2-P2-10 全仓文字去掉过程辩解、黑话与过度钉死**
- 现状与原因：代码与文档中仍残留“根治/双胞胎/止血/跑车/铁律/永远不要/绝不会”“本轮搁置/不再叠阴影/不会调用/只写数字不写文字/原…移到这里”以及 `aic-data/src/tests.rs` 的“本轮裁定/与轮次一致”、`priorities.rs` 的“枢纽 A 锁定/彻底断环/毕业方案”等表述，把阶段性讨论写成永久规则或口号；与 `AGENTS.md`“文档写当前做法+理由、可演进、少堆权威禁令”相冲突。
  - 修复与验收：改成中性现在时描述：当前做什么、为什么、边界与验证方式；阶段性取舍用“当前/默认/建议”，真实物理/安全不变量才用“必须/禁止/不得”；把迁移历史/过去问题留给提交或评审归档，不写进玩家文档与代码注释；同步清理本轮合入后 TODO 的旧措辞，并在文档审查时做关键词巡检。

- [ ] **R2-P2-11 统一页面加载/错误/等待文案与语言层级**
  - 现状与原因：`App.tsx` 懒加载 `LOADING...`、`PlanPage` `SOLVING...`、蓝图预览空数据“暂无可用地区蓝图”等仅英文或答非所问；重要等待态没有 `role=status`，而界面其他部分中文为主，英文装饰点缀零散不统一。`GameBottomHud.tsx` 头注释声称“只保留物体旋转 R”，`Shell` 并无 R 键处理，文档也明确旋转快捷键尚未实现，注释描述未来而非现状。
  - 修复与验收：加载态改成带对象的中文（如“正在加载配方分析…”）并加状态语义；装饰性英文只保留少数品牌/编码标签，信息性文案中文优先；错误提示不暴露未经翻译的内部黑话或隐藏原因；修 `GameBottomHud` 注释，统一页面空态/错误态/等待态组件或文案规范，补文案快照仅针对稳定契约。

- [ ] **R2-P2-12 对齐规划/蓝图/CLI 文档与实现细枝，避免读者按文档写错代码**
  - 现状与原因：`03-planner.md` 称建筑上限为 0 的配方在剪枝阶段不可用，但 `prune_allowed_atomic` 普通配方过滤不看上限，只有环境/阵列发射器可用性看上限；文档称“被需物品无候选且非外部/副产返回 NoAvailableRecipe”，实现只检查顶层目标/生产目标，上游缺口进入 `unmet_demands`；文档称 `CycleNotConverged` 带环路路径，外层不收敛实际返回固定无路径文案；资源上限实际只做占比/告警不参与截断。`04-blueprint.md` 说 `bounds()` 只由建筑/路径/暗管端点计算，实际还含 `requirements.core`；说 rotate_cw 后 requirements 原样保留，实际改写 core pos/rot；核心 kind 实际还须匹配主/副基地的 `intended`。`12-cli.md` 宣称通配符支持 `[]` 字符类，实际只实现 `*`、`?`。
  - 修复与验收：与作者确认最终契约后同步文档或实现：写清哪些约束参与剪枝/截断、哪些只报告；NoAvailableRecipe 的精确检查范围；外层不收敛文案与实际负载；资源上限只作报告不回写需求。蓝图文档注明包围盒/旋转/核心类型规则（或随 P0-09 把布局与核心解耦后改文档）。CLI 要么实现字符类并测，要么删承诺；`scenario.rs` 加载目录要区分“目录无 JSON/无匹配地区/某文件解析失败/无权限”，错误带文件路径，避免无关损坏 JSON 阻断当前地区加载却被误报 `EmptyDirectory`。

### 数据与测试卫生

- [ ] **R2-P2-13 统一 `WarehouseBusSpec` 的 JSON 命名，去掉前端 PascalCase 特判**
  - 现状与原因：`aic-data/src/regions/schema.rs` 的 `WarehouseBusSpec` 是少数无 `#[serde(rename_all="snake_case")]` 的枚举，生成 `regions.json` 为 `{"FixedPerimeter":{"edges":[...]}}`/`"BuildableComponents"`，其他枚举（BuildingMode/BuildingRole/WarehouseRole/PowerProfile/RecipeKind）都 snake_case；前端 `types.ts/gridLayer.ts/blueprintStore.ts` 被迫以 `'FixedPerimeter' in bus`、`'BuildableComponents'` 特判。
  - 修复与验收：给枚举统一 `snake_case`（或改为带 `kind` 标签对象），重新生成 JSON 并同步 TS 类型、图层/store/测试，增加 JSON 标签命名检查，避免同类例外再出现。

- [ ] **R2-P2-14 消除阵列配方中 `FormationKind` 双份权威与按数组下标的硬编码**
  - 现状与原因：`FormationRequirement` 与 `RecipeKind::Formation { kind }` 各存一份 `FormationKind`，`formation_rule(kind)` 不按传入 `kind` 查找而是硬编码 `FORMATION_RULES[0/1/2]`，映射依赖枚举顺序与数组顺序；当前 20 条配方两处 kind 恰好一致，但没有断言保护。
  - 修复与验收：去掉重复字段（由一类单一来源推导）或在编译/测试中严格断言二者一致；`formation_rule` 改为按 `kind` match/查表返回命名规则，不靠切片下标；补 `RecipeKind::Formation.kind == formation.kind` 与 20 条数据测试，未来重排枚举不应静默错配。

- [ ] **R2-P2-15 清洗假/脆弱断言、夸大测试名与过拟合数据快照**
  - 现状与原因：`RecipeBuildings::is_empty()` 恒为 false 让 `assert!(!r.buildings.is_empty())` 永远通过；`catalog_devices.rs` 的 `compiled_modes==40`、`aic-server` 内置蓝图数 7/3 等把目录数量写死，新增合法数据即假失败；`save_to_file_uses_atomic_replace...` 只在不存在的新路径保存一次，从未覆盖已有文件、目标只读或 rename 失败；`every_candidate_recipe_settles_its_products` 只遍历 Machine/Reactor/Thermal 且只取 `outputs.first()`，名称夸大覆盖范围；`formation_emitters_are_counted_per_phase` 实际只检查数据能力表；多处测试以中文文案子串为契约；`tests.rs` 用表下标 `[0]/[1]` 锁定发射器顺序。
  - 修复与验收：删除恒真断言或为 `RecipeBuildings` 写真实集合行为测试；目录数量改从 `CATALOG`/目录扫描派生或显式 allowlist；补原子保存成功覆盖旧文件、只读/不可写/rename 失败后旧文件字节不变且无 `.tmp`；`every_candidate...` 遍历每个 outcome index、验证完整产出集合/无多余产物/输入消耗/完成计数，并补阻塞与 enable 条件/概率分支；测试优先断言 `IssueCode`、严重级别、坐标、结构化数值，文案只保留独立渲染测试；能力测试按 `BuildingId` 查表而非切片下标并改准确名称；保留少量明确命名的真实目录黄金回归，不把每次数值调优变成重写整份测试。

- [ ] **R2-P2-16 补齐数据不变量与负向断言**
  - 现状与原因：现有 `aic-data` 19 条测试覆盖 ID 唯一、版本排序、端口/模式等，但还缺：地区 `resource_limits` 必须引用自然资源、有限非负、无重复；`warehouse_cap_per_item > 0`；`building_limits` 的 kind 合法且限额为正、无重复；每条 `EnvironmentMaintenance/FormationMaintenance` 配方与每个 `EnvironmentEmitter/FormationEmitter` 建筑双向登记；每个能力域 `preferred` 恰好一个；阵列规则 `rule.kind` 与配方声明一致；组合配方成员、`primary_output` 确由成员产生并标 primary、台数为正且对应净增产；端口坐标必须位于指定方向外边缘；同模式不得重复逻辑端点（Reactor 共享 `solid` 槽是显式例外）。
  - 修复与验收：把上述写成可失败的数据不变量测试，豁免项（Reactor 同名 solid 槽、作物/副产物专属边等）显式列数据而非整项跳过；把“零分配/节点容错”等注释描述与实际测试分开，防止测试只验证当前表能过。

- [ ] **R2-P2-17 满仓拒收计数单位统一按件，避免报告量级失真**
  - 现状与原因：`tick/begin.rs` 与 `tick/finish.rs`、`ledger.rs` 的事件注释都写“拒收一件物品”，但自然资源入库只把 `grant.min(space)` 记为入库、超出部分完全没有 `WarehouseFullRejected`；协议储存箱批量上传即使剩余几十件也只记一次拒收；普通逐件搬运则每件记一次。报告的 `warehouse_full_rejects` 同时混用“件/批/不记”，用户无法据此判断爆仓量。
  - 修复与验收：明确 metric 单位为件，所有拒绝路径（自然矿裁剪、储存箱批量、普通搬运/注入）统一按件数累计，事件字段保持同一口径；补各类满仓场景的计数断言与报告字段一致性测试。

- [ ] **R2-P2-18 修正存档版本错误文案与实际接受范围**
  - 现状与原因：`aic-sim/src/error.rs` 的 `UnsupportedSaveVersion` 文案写“当前仅支持版本 1..={supported}”，但 `from_json_str` 要求 `save.version == SAVE_FORMAT_VERSION`（当前只接受精确版本 2），旧版本 1 实际会拒绝，用户会误判兼容性；测试只测了 999 未测 1。
  - 修复与验收：文案改为“仅支持版本 {supported}”；补版本 1、2、999 的精确错误消息测试，若未来支持范围再随实现同步。

- [ ] **R2-P2-19 清理“双层空间碰撞”旧命名，并显式处理调度表平局**
  - 现状与原因：`aic-sim` 的 `factory/mod.rs`、`lib.rs`、`README.md` 仍把静态校验称“双层空间碰撞/双层网格校验”，实际已统一 `HeightRange::overlaps` 的同一格占位表；`BaseGrid` 的 ground/pipe 双表只是终端展示投影。另 `compiler/schedule.rs` 对相同 `placement_order` 的稳定排序依赖节点/设备插入顺序，隐含基地/实例次序。
  - 修复与验收：文档/注释统一为“按建筑 `HeightRange` 的同格占位碰撞”，明确 `BaseGrid` 只是视图投影不再作为校验依据；调度 key 显式加入基地/节点序号决胜并补“同 `placement_order` 跨基地/同基地节点与设备”顺序测试，防止插入顺序变化引起调度漂移。

- [ ] **R2-P2-20 前端脆弱、过浅与重复测试治理**
  - 现状与原因：详见 R2-P1-39。具体包括 `itemTree.test.ts` 硬编码约 20 个真实配方/物品 ID 并依赖真实目录（换推荐配方就失败，却没有先证明测试的是祖先环）；`planStore.test.ts` 只对导出预设字面量自证 reset，且 add/select 等中段操作没有断言生效；`formations.test.ts` 断言占位中文名“4阶阵列”；`blueprintViewStore.test` 与 `layers.test` 有重复联动；`canvasPresentation.test.ts` 只有一个有效红色像素无法验证 alpha 加权，并用 `as unknown as` 残缺布局绕过类型检查；`gameStore.test.ts` 四份复制 `FakeSocket` 且不驱动 `onmessage`，没有覆盖正常重连/退避/ack 超时；`simMotion.test.ts` 覆盖强但缺少 radius 0/负值、其他三向转弯、`sampleDepartingCellPose`/空 departed/clear 幂等边界。
  - 修复与验收：`itemTree` 拆“合成目录算法测试”（固定小 fixture 验祖先环、深度 12 截断、非法 override、并列优先级、byproduct-only 叶、折叠计数、精确布局）与极小的真实目录无环 smoke；`planStore` 测 add/setTargetRate/重复 add/最后一项不可删/override/external/seedForItem 等行为；`formations`/`routes` 等改不变量或表驱动；合并重复联动用例保留 reset 等独有行为；颜色测试用两枚不同 alpha 的彩色像素真证明加权并移除 `as unknown`；抽共享 FakeWebSocket 后把传输测试独立；`simMotion` 补上述边界。新增/改写测试必须先能暴露对应实现缺陷，而非只固化当前输出。

- [ ] **R2-P2-35 Rust 断言/测试组织规范与分层**
  - 现状与原因：粗略扫描约 873 个断言宏中 458 个无自定义失败说明；`aic-data/tests.rs` 已有较多中文说明但很多循环/数值边界/状态断言仍只是裸 `assert_eq!`，失败只知道数字不知道具体 recipe/phase/设备。`sim_integration.rs`/`mechanics.rs`/`planner_integration.rs`/`blueprint_model.rs` 是数百到两千行大文件，重复夹具/请求 builder 多，测试名宣称范围常大于实际断言；`sim_integration` 8 条长仿真约 16.7s，而 restore/validate 边界很少。
  - 修复与验收：关键循环/不变量/协议状态/失败路径加中文失败上下文，优先结构化断言（问题码/级别/坐标/数值），纯值相等不堆模板；按行为拆测试文件并抽共用 fixture/helper，删除恒真/重复断言；保留少量命名准确的黄金验收，通用守恒/边界/属性检查覆盖更多输入；不新增生产依赖，新增测试库仅进 `[dev-dependencies]`。

### 架构拆分与复用（先补行为测试，分小步可回归）

- [ ] **R2-P2-22 `aic-planner/src/graph.rs` 约 1400 行，依赖图/共享分析/多树展开/文案高度耦合**
  - 现状与原因：同一文件含原子依赖图构建、Kahn 拓扑、多树入口、递归展开、共享节点分析、环路倍率与展示文案；展开函数约 300 行，靠 `prefix_label/is_hoisted_root` 布尔参数与可变 `expanded_items` 控制折叠/共享/多来源，多个提前返回分支，难以单独验证。
  - 修复与验收：拆 `graph/dependency.rs`、`tree/analysis.rs`、`tree/expand.rs`（或等价模块），用显式枚举替代布尔开关，公开最少必要结果；为共享抽树、环折叠、控产/缺口/多来源写独立测试，保持现有集成黄金输出等价。

- [ ] **R2-P2-23 `aic-planner`: 环境与阵列发射器共享流程但保留语义类型分离，消除对称重复与重复选型**
  - 现状与原因：`environment.rs` 与 `report.rs`/`graph.rs` 多处重复“维持配方→首选的可用发射建筑/实际发射器”“所需/分配/缺口”选型与账单逻辑；`EnvironmentAllocation/FormationAllocation` 对称。注意最新架构方向明确“环境≠阵列、不共用通用领域类型”，不能再按旧 REVIEW 把两者混成一套 `Projection` 类型。
  - 修复与验收：保持 `EnvironmentKind` 与 `FormationKind`/阵列独立语义，只抽共享的通用流程函数/数据结构（可用性查询→候选排序→需求汇总→上限扣减→维持配方执行建筑解析），让 `report/graph` 复用已解析结果；检查未来同一建筑既生产又作发射器时生产/附加上限是否共享预算，当前数据可先加数据断言。用两个域各自的回归测试保证各自规则不被抽象扭曲。

- [ ] **R2-P2-24 `aic-sim`: 拆 `restore.rs`/`validate.rs` 巨型函数与重复设备规则**
  - 现状与原因：`save/restore.rs` 约 1045 行，`restore_single_device` 约 300 行混合清空/行为分支/容量裁剪/环境激活校验/游标冷却/中文告警拼装；`factory/validate.rs` 约 969 行，`factory_validate` 约 250 行、`validate_building_config` 约 275 行混合字段/总线/空间/电容/上限。设备接收白名单、容量、槽位规则在 `world.rs`（预装）、`tick/transfer.rs`（送达）、`restore.rs`、`compiler/devices.rs`（校验）四处各写一套，已导致 R2-P0-05 等不一致。
  - 修复与验收：先补 R2-P0-04/05/06、P1-04/05/06/08 的失败测试钉住行为，再抽按 `DeviceBehavior` 的小规则函数/策略（可接收原因、槽位约束、可写入量），让校验/构造/搬运/恢复共用；拆分长函数为设备行为/配置/总线/空间/告警 helper，按行为重组过大的测试文件；避免为了去重引入过度泛型 trait 而牺牲可读性。

- [ ] **R2-P2-25 `aic-game/src/runtime.rs` 约 1492 行，仍同时承担句柄/命令/会话/连接/计时**
  - 现状与原因：`runtime.rs` 仍包含 `GameRuntime` 门面、十余个 `Command` 及处理分支、`ActiveSession`/`RegionRuntime`/`Connection`/WS 连接、自动存档计时、帧投影入口等；旧 REVIEW 的“500 行先拆再写编辑命令”判断仍成立，后续编辑期继续加命令会失控。
  - 修复与验收：拆为 `runtime/{mod,actor/commands,saves,session}`（或等价），保留单所有者命令队列语义；先补 R2-P1-22/23/24 等行为测试，再逐块迁移保持外部 API 稳定。与 `desktop`/server 事务收尾公共函数协调，避免一次性大爆炸重写。

- [ ] **R2-P2-26 抽取无框架耦合的 `init_logging` 共用模块，并处理无界消息队列**
  - 现状与原因：`aic-server/src/main.rs` 与 `desktop/src/main.rs` 各约 50 行重复日志初始化（ANSI、file appender、EnvFilter 回退细节），修轮转/过滤器容易漏一端；但 `desktop` 依赖 `aic-server` 会引入 Tauri/服务器依赖链，所以应抽轻量共享模块而非直接复用 server crate。命令通道与 WS 下行通道当前无界，慢/挂起客户端会让 `send_message` 无法感知消费端速度而无限堆积帧。
  - 修复与验收：抽共享轻量日志初始化/格式化配置（保留两端默认过滤差异）并测文件轮转/终端回退；实时帧通道设有界队列，定义慢客户端断开→客户端重连重同步（或合并最新帧）策略，命令队列限制突发并测背压。`server/main.rs` 与 `desktop` 的信号退出/关闭保存收尾（R2-P0-11）用同一生命周期函数。

- [ ] **R2-P2-27 拆 `GameDeviceRuntimePanel.tsx` 并共享实体/设备详情骨架，消除多套模板漂移**
  - 现状与原因：前端 `GameDeviceRuntimePanel.tsx` 约 996 行，混合角色判定、槽位计数、可启停判断、配置字段推导、物品候选生成、只读开关/下拉/分段按钮、rAF 通道进度、缓存/环境 UI；`GameFormationPanel` 反向 import 其中的 `ChannelProgressRow`，二者应是并列视图而非页面大文件依赖。蓝图 `FormationDetail` 与游戏阵列详情、`ItemView/ChainView/AssetDetailDrawer`、`RecipeView/RecipeDetailBody` 各自复制头部/规格/字段，已出现图鉴物品/合成树缺燃料信息，实体配方缺功率/维持作用等漂移。
  - 修复与验收：把静态配置推导/角色判定移入 `domain/deviceConfig.ts` 等纯模块并单测；将 `ChannelProgressRow`、`BufferSection`、`EnvironmentStatusRow`、配置控件行拆共享组件/模块，游戏设备/阵列与蓝图详情共用骨架只注入实时字段或静态态；统一物品/配方头与规格派生，补两入口字段一致性测试。

- [ ] **R2-P2-28 大页面与返回来源收口**
  - 现状与原因：`SavesPage.tsx`、`BlueprintLibraryPage.tsx` 等页面仍偏大，部分子组件/命名不统一（`AssetDetailDrawer` vs 其他命名）；四张规划分析表各写列定义/样式；页面返回来源依赖全局 `entryOrigin`（`usePageBack`）而非 React Router `location.state`，文档已承认此处是待收口债务；`GamePage`/`Settings` 等状态与展示耦合继续膨胀。
  - 修复与验收：按页面功能拆子组件/钩子，统一抽屉命名；分析表列定义收口 `Column[]` 配置与共享样式；返回来源改为 `location.state`（或明确保留的方案）并补直接 URL 进入/主菜单/游戏返回测试，同步 `docs/design/09-frontend.md`。拆 `usePageBack`/`Shell` 键盘优先级为可单测纯函数再回挂监听。

### 前端交互、可访问性与传输健康

- [ ] **R2-P2-29 图层按钮的 Tooltip 与 Popover 共用触发器存在组合风险**
  - 现状与原因：`LayerVisibilityPopover` 把 TooltipTrigger(asChild)→Popover.Trigger(asChild)→Button 串在一起，两者各自维护独立 open 状态；按安装的 Radix 实现，popover 打开后 pointerdown 清掉触发器“已移入”标记，指针仍在按钮上轻动可能重新调度 Tooltip，而 tooltip 层级 `z-[70]` 高于 popover 的 `z-30`，可能盖住弹层；tooltip 关闭逻辑不感知 popover 开着。
  - 修复与验收：不要让一个按钮同时受 Tooltip/Popover 两套开放状态管理：Popover 打开时禁用或受控关闭 Tooltip，或直接去掉该按钮 Tooltip（按钮已有“图层 N”文字）；补指针停留/移动/点击打开/键盘 Esc 的组件交互测试（jsdom 与真实浏览器各一）。

- [ ] **R2-P2-30 可访问性：动态通知、输入命名、状态不只靠颜色、开关语义**
  - 现状与原因：`GamePage` 自动保存/通知/错误浮条无 `role=status/alert` 或 `aria-live`，3 秒自动消失屏幕阅读器可能听不到；`WarehouseDialog` 搜索框、`SavesPage` 保存点名称输入只有 placeholder 没有 label/aria-label；蓝图库损坏状态只用 2×2 红色圆点+title，色觉障碍/键盘不可见；`Tooltip`/`Tabs`/`Dialog` 等基础组件缺集中可访问性测试。
  - 修复与验收：按严重度给通知/错误使用 `role=status`/`alert` 与 `aria-live`（足够阅读时间或手动关闭），为输入补可见 label 或 `aria-label`，损坏/告警同时用文本/图标而非仅颜色；开关/切换按钮保留 aria-checked/pressed 并补 axe 与键盘焦点测试。`TooltipProvider` 的层级/延迟与 Radix 包裹层统一规范，避免再出现自造半套 ARIA。

- [ ] **R2-P2-31 数值输入与时间格式的边界体验**
  - 现状与原因：`PlanSidebar.tsx` 目标产速是受控 number input，`onChange` 对空字符串/未完成输入直接 return，用户无法退格清空重输；`min=0.5`/`step=1` 只存在 HTML 属性且实际允许任意小数/无上界，非法值静默不更新或到求解阶段才报泛化错误；`formatTicks` 取分钟后再四舍五入余秒，119.6s 会显示“1 分 60 秒”，rAF 插值期间可能瞬间跳变。
  - 修复与验收：数字输入采用字符串草稿，在 blur/Enter 时解析并校验有限值、范围、步进，非法保留文本并就地中文错误，空值行为明确；统一与后端 `1e-4`/范围约束。`formatTicks` 先把总秒数取整（向下或明确的统一规则）再拆分钟/秒，补 59.5/60/119.5/119.9/239.9 单测；其它数值显示/占位符保持一致精度规则。

- [ ] **R2-P2-32 规划求解中状态反馈与过期结果标注**
  - 现状与原因：`PlanPage.tsx` 在 `loading && plan` 时仅给旧结果容器加 `opacity-60`，没有“正在更新/基于上次结果”文案、`aria-busy` 或禁用会叠加请求的控件；用户看不出是在求解、被阻塞还是已报错，连续切换工艺/供给会叠发多个请求；`usePlanSolve` 的取消/序列化/旧结果隔离缺测试。
  - 修复与验收：页头/结果区显示紧凑的“求解中…”并设 `aria-busy`，明确旧结果为上次结果及何时失效，必要时暂时禁用依赖旧结果的操作；首次无结果 `SOLVING...` 改中文并加状态角色；补 fake timers + abort + 连续变更只提交末次 + 失败/成功清理 loading + 过期响应不落地的单元测试。

- [ ] **R2-P2-33 传输层心跳/半开连接/接管状态契约对齐**
  - 现状与原因：协议与 TS 类型定义 `ping/pong`，`gameStore.applyServerMessage` 只忽略 `pong`，全前端从未发送 ping，也没有帧龄/最后消息时间超时看门狗；WebSocket 半开或休眠/网络切换时可能长期显示 `connected` 却不再收帧，退避重连也是无抖动固定指数。旧文档写 `open`，代码状态实际 `connected`；关闭接管代码只检查 `event.code===4001`，文档还提 `reason==='superseded'`。
  - 修复与验收：按固定周期发送应用层 ping，任意服务端消息更新最后活动时间，超阈值主动关闭并重连，退避加随机抖动；用 fake timers 与 mock socket 覆盖重连/超时/心跳/手动 disconnect 清理/旧代次事件，文档与注释只写当前状态名与真实 close 契约（若支持 reason 则代码同时处理并测试）。

- [ ] **R2-P2-34 桌面 CSP 与前端兜底/测试小项**
  - 现状与原因：`desktop/tauri.conf.json` 的 `csp: null` 仍未配置明确安全策略（旧 TODO 已记录）；桌面 `request_quit` 与启动/端口/异常退出无自动化测试；全局 `ErrorBoundary` 成功后只有 console，路由/弹窗/画布没有分层恢复。`SettingsPage`、`SavesPage`、`GamePage` 的空/错/加载与自动存档通知设计可统一为共享状态组件减少重复。
  - 修复与验收：按 Tauri/CSP 要求配置并验证打包后正常加载（含内联/字体/资源策略）；随 R2-P1-49 补桌面测试；随 R2-P0-01 完成分层边界/日志/重载后清理对应旧待办条目。
