# TODO — 进度与下一步路线图

本文件是项目唯一的进度与待办清单；架构、游戏模式与界面规范见 [docs/README.md](./docs/README.md)。

---

## 一、实时游戏主线（`/` 主舞台）

> 详细玩法流程见 [docs/game/00-overview.md](./docs/game/00-overview.md)，实时界面与交互见 [docs/design/09-frontend.md](./docs/design/09-frontend.md)。

- [ ] **Phase 2 · 设备实时详情与运行态控制**
  - 单击画布设备弹出实时运行态详情（当前配方、进度条、各槽物品数量、运行状态灯）
  - 接入运行态控制：启停开关、切模式、选品配置、从共享总仓手动塞料/取料
- [ ] **Phase 3 · 单件建造与物流连线**
  - 底部横向设备与物流快捷栏；放置模式（`R` 旋转、幽灵预览、连续放置）
  - 传送带与管道正交拖拽铺设（`R` 切换弯折方向）、自动分流/汇流/跨桥与基础撤销/重做
  - 地图常驻协议核心只允许移动与旋转，不提供删除；每座基地始终恰好保留一台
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

- [ ] **2D 俯视结构图完善**：继续补全建筑独立核心机芯矢量，并让建筑产物角标更清晰地呈现当前配方（见 [docs/design/10-visual-and-canvas.md](./docs/design/10-visual-and-canvas.md)）
- [ ] **武陵外围资源带核查与建图（暂缓）**：待能绘制自然地图后，再核对武陵 5 座基地周边水体、酸液池与气井配额，并支持自然资源点与外置净水节点
- [ ] **农业环境条件建模**：把水蒸气提供的湿润环境与息壤气提供的息壤环境接入农田生长规则；当前只完成了气体散布与环境定义
- [ ] **前端状态与交互打磨**
  - 为桌面端 `desktop/tauri.conf.json` 配置显式 CSP 策略
  - 桌面 sidecar 跨平台验证与异常退出加固：实测 Windows/Linux 的启动、退出与孤儿进程回收（Windows 可评估 Job Object）
  - `gameStore` 按需进一步拆分存档 CRUD 与会话状态并消除单一 `actionBusy` 串扰
  - 四张分析表列定义收口为 `Column[]` 配置
  - 页面返回来源改用 React Router `location.state` 替代全局 `entryOrigin`；补齐 Radix `Select` / `Tabs` 完整键盘与无障碍语义；按需拆分偏大的 `SavesPage` / `BlueprintLibraryPage` 并统一 `AssetDetailDrawer` 命名

---

## 三、存档与会话

- [ ] **逐条确认仍保留的“兜底”**

  2026-12-17 的重构已取消缺失地区自动补空白，以及非法 `active_region` / `active_zones` 回落（这些情况现在使整个加载失败），也移除了缺失 `version` 的默认补齐。仍需确认：`restore_world_snapshot` 对溢出槽位、非法物品/配方、异常配额余数的清洗只写告警；列表扫描忽略点开头的临时/回收目录与非法命名的顶级目录；自动存档失败只写日志、前端没有失败提示。需要逐条确认哪些保留、哪些改成严格报错或界面提示。

- [ ] **补充失败路径与并发测试**

  现有测试覆盖同一命令队列下的并发读取、自动存档计时（暂停也计时）、同档加载最新幂等、旧连接命令拒绝、切档先保存、退出先保存、活跃存档删快照、最新按时间取与自动裁剪。仍缺：写盘失败时留在原会话/原存档的具体断言、自动存档与手动保存同时到达的确定时序、多进程同时写同一数据目录的处理（当前没有跨进程互斥）。

- [ ] **存档术语与代码名统一**

  文档已经把槽位下的原子单位叫“存档”，代码类型仍叫 `SnapshotMeta` / `snapshot_id` / `snapshots/`。需要在后续外观与接口命名重构中决定是否统一，不影响当前行为。

---

## 四、最近四天改动的最终状态审查（2026-12-17）

> 只审查最近四天涉及文件在 HEAD 的最终代码、注释、文档与接口设计，不记录提交过程。`just check` 已全部通过；以下问题未被现有门禁发现。

### 数据、并发与规则一致性

- [x] **高｜当前活跃存档点「加载最新」会回退到旧快照，连续点击会在两条快照间往返（已修）**：同存档且未指定 `snapshot_id` 时现为幂等操作，不保存、不重载、不改暂停状态；显式选择历史快照才执行“保存当前 → 回档”。已补运行时测试。
- [ ] **高｜直接关闭桌面窗口不会保存当前会话**：`desktop/src/main.rs:44-56,359-364` 只在 `RunEvent::Exit` 中强杀并回收服务子进程，没有拦截关窗或先走 `close_session`；与 `docs/game/10-saved-state.md:91` 的“关闭应用前一定先保存”不符。需在壳层把原生关窗纳入保存优先流程。
- [x] **高｜追加快照不是整体提交（已修）**：快照收为单文件，一次原子替换即提交；追加快照不再修改 `save.json`，裁剪只发生在提交成功之后。文档已按当前写入顺序重写。
- [x] **高｜明、晦、衡三类投影需求被混算，阵列的炉台数被低估（已修）**：现已按明、晦、衡三张候选表分别核算；投影按斜向串链的几何限制计算，每条同相位链最多 3 个 5×5 区，出链后拆分。每对相邻区最多接两台分影明晦炉，单侧炉不跨区复用；三区四层明/晦各算 8 台，三区一层衡算 4 台，毕业预设合计 20 台、息壤气 279/min。见 `crates/aic-planner/src/environment.rs` 的链式折算与 `crates/aic-data/src/environment.rs` 的三张相位表。
- [x] **高｜部分重叠的投影区会把同一格当独立事件重复掷骰（已修，改走校验）**：不再允许部分重叠。`crates/aic-sim/src/factory/validate.rs` 的 `validate_projection_areas` 对相交但不完全相等的投影区报 `Overlap`；完全重合仍按同一区域叠层，离散仿真继续按投影区结算。高架管道穿过投影区不参与该限制。已补部分重叠、完全重合与管道穿越测试。
- [x] **中｜缺省 `version` 会被当成当前版本（已修）**：槽位、快照、地区存档与地区历史的版本字段都已去掉 serde 默认值；缺失即拒绝，存档格式版本升为 4，不提供兼容。
- [x] **中｜蓝图 `BoundaryRequirement.per_min` 在 capture → stamp 往返中丢失（已修）**：`per_min` 已收为整数并随边界要求写入建筑 `rate`，capture → stamp 往返有断言覆盖。
- [x] **中｜环境维持节点在规划图与报告中使用不同建筑口径（已修）**：图上环境维持节点改为经 `AuxiliarySummary::maintenance_emitter` 取实际回退后的发射设备，与报告/BOM 一致，并有回退测试。
- [x] **中｜蓝图结构校验漏检建筑摆放旋转（已修）**：普通建筑与协议核心共用旋转合法性校验，并补了非法旋转测试。
- [ ] **中｜同一类“存档无法加载”错误的 HTTP 分类不一致**：`crates/aic-game/src/runtime.rs:304-309` 将 `load_from_snapshot` 的校验/编译错误映射为 `InvalidInput`（400），而 `runtime.rs:244-249` 的建档路径映射为 `Storage`（500）。建议增加独立的存档不可加载错误类别。
- [ ] **中｜随包内置数据恢复不是原子替换，也未与读者协调**：`crates/aic-server/src/routes/data.rs:187-195,231-242` 直接 `fs::copy` 覆盖本地蓝图，并发列表或蓝图开局可能读到截断文件/新旧混合集合。应临时文件原子替换并纳入缓存失效或生命周期互斥。
- [ ] **中｜自动生成用户蓝图 ID 可能同毫秒碰撞并静默覆盖**：`crates/aic-server/src/routes/blueprints.rs:155-174` 只用 `bp-<current_unix_ms()>`，没有进程内序号或排他创建；并发保存会互相覆盖，可复用存档侧的序列 ID 方案。
- [x] **中｜总仓调节的 `set` 与 `delta` 同时提供时静默丢弃 `delta`（已修）**：两者同时提供现在返回 `InvalidInput`，不会改变总仓；已补断言。
- [x] **中｜`SnapshotChanged` 携带的会话身份未被消费，快照与首帧也非同一次读取（已修）**：服务端已移除 `SessionSignal` 与连接本地视角；快照与首帧由 `GameActor` 在同一状态上连续产生并写入同一有序队列。前端同时加入 `session_id` / `layout_rev` 校验与快照到达时的旧帧清空。
- [ ] **中｜生产态前端目录缺失时回退到构建机仓库路径**：`desktop/src/main.rs:67-79` 在非开发态仍回退 `CARGO_MANIFEST_DIR/../web/dist`，安装不完整时不会触发启动失败提示，而是得到不可移植的空白页；应仅开发态允许该回退。

### 前端交互与状态

- [ ] **高｜仓库调节失败提示被弹窗遮罩盖住**：`web/src/pages/game/GamePage.tsx:212-234` 的错误浮条使用 `POPOVER`（`z-30`），`web/src/pages/game/WarehouseDialog.tsx:78-88` 的弹窗使用 `GAME_DIALOG`（`z-35`）；仓库内部没有错误区，失败时用户看不到反馈。应把错误呈现放进弹窗或提高层级，并补 pending/结果语义。
- [x] **中｜前端 `frame` 消息不校验 `session_id`/`layout_rev`（已修）**：不匹配当前会话或布局版本的帧被丢弃；收到任何权威 `snapshot` 时清空旧帧缓冲，并补了对应 store 测试。
- [ ] **中｜存档详情加载失败后页面永久显示“读取保存记录中…”**：`web/src/store/gameStore.ts:321-335` 失败只写 `actionError`，`web/src/pages/saves/SavesPage.tsx:103-107,387-390` 仅凭 `!selectedDetail` 显示加载态；需要按存档记录 loading/error 并提供重试。
- [ ] **中｜切换基地/地区后旧悬停格与设备摘要不清空**：`web/src/engine/TopDownViewport.tsx:591-606` 的 layout 变更 effect 不重置 hover，`web/src/pages/game/GamePage.tsx:74-78` 只清选中/选择器，导致新布局上残留旧高亮和 `GameBottomHud` 的旧建筑信息。
- [ ] **中｜画布拖拽未处理 `pointercancel`/`lostpointercapture`**：`web/src/engine/TopDownViewport.tsx:302-311,521-525` 只监听 down/move/up/leave/wheel，捕获被系统中断后 `dragging` 可能一直为 true；应统一重置拖动状态。
- [ ] **中｜共享控件可访问性契约不完整**：`web/src/ui/Select.tsx:49-70,86-108` 声明 listbox 但没有 `aria-expanded`/方向键/焦点管理；`web/src/features/canvas/LayerVisibilityPopover.tsx:225-251` 的图层按钮以及地区/倍率/仓库筛选按钮缺少 `aria-pressed` 或 `role=switch`。建议复用 Radix Select 或补全键盘与状态语义。
- [ ] **中｜`refreshSaves`/`loadSaveDetail` 缺少请求代次保护**：`web/src/store/gameStore.ts:307-335` 无序号或 Abort 守卫，自动存档、切页、手动保存可并发触发，旧响应会覆盖新列表/时间线；可沿用 `blueprintStore` 的序号模式。

### 文档与注释

- [ ] **高｜工程文档写了不存在的 `rust-toolchain.toml`**：`docs/design/11-desktop-build.md:110` 声称 Rust 工具链由该文件固定，仓库内没有此文件；删除该断言或真正补上固定文件。
- [ ] **中｜前端生成目录“已提交”与仓库实际相反**：`docs/design/09-frontend.md:30` 称 `web/src/generated/*.json` 由 `just catalog` 生成并提交；实际 `web/.gitignore:5` 忽略该目录且未被跟踪，`web/README.md:18` 也写“不入库”。统一口径。
- [ ] **中｜阻尼规律 3 的无条件结论与调度键不符**：`docs/game/08-tick.md:72` 声称非汇流深度不大于汇流时该次 Push 必先于汇流 Pull；但 `crates/aic-sim/src/compiler/schedule.rs:46-49,73-77,92-96,109` 同层还要按 `(is_segment, placement_order)` 决胜，等深时以路径段开头的非汇流 Push 会晚于先注册的汇流 Pull。应补等深条件或改写规律，并补回归测试。
- [ ] **中｜蓝图三段的“是否参与校验”总表自相矛盾**：`docs/design/04-blueprint.md:11-15` 将 `info`/`requirements` 标为不参与校验，同文 `:38-44` 又列出核心、图标与引用校验；应区分“不参与几何落位/工厂静态校验”和“参与蓝图结构校验”，并改正把 `intended` 缺失归入结构错误的说法。
- [ ] **中｜文档仍列已删除的 `RecipeDef.default_building` 字段**：`docs/design/02-data.md:94` 把其当独立字段，当前 `crates/aic-data/src/recipes/schema.rs:343-366` 只有 `buildings` 与 `default_building()` 方法；字段表应随模型简化收口。
- [ ] **中｜总览仍描述旧 HUD 布局并声称存在世界时钟**：`docs/game/00-overview.md:64` 说底栏含世界时钟/播放控制/单步；实际 `web/src/pages/game/GameTopHud.tsx:2-7` 的播放控制在顶部，`web/src/pages/game/GameBottomHud.tsx:2-7` 是图层/设备栏/连接状态，且 `worldSecs` 没有 UI 消费。同步总览与 `docs/design/06-session.md:77`。
- [x] **中｜文档索引入口仍写已删除的“版本与脏标记”（已修）**：`docs/README.md` 的两行索引已改为单一所有者、命令队列与单文件快照。
- [ ] **中｜玩法文档存在绝对化、宣传式措辞**：`docs/game/09-overflow.md:17,25,87-89` 的“0 误触发、100% 自动泄洪、整厂保持 100% 满产、根治、彻底免疫”等缺少前提；`docs/game/08-tick.md:39,73` 的“玄学/最关键线索/截胡”不适合长期参考。应改成带约束条件的规则描述并补前提。
- [ ] **中｜同一实现细节在多篇文档重复且已开始漂移**：自动存档 600s/10 份/暂停计时至少重复在 `docs/README.md:62`、`docs/design/01-architecture.md:166`、`docs/design/06-session.md:129-139`、`docs/design/07-saves.md:95,142-159`、`docs/game/00-overview.md:72-76`、`docs/game/10-saved-state.md:81-86`；应指定一篇主文档，其余只链接，否则 HUD/旧字段类错误会继续出现。
- [ ] **中｜设计文档逐字段抄 Rust 结构体，维护成本过高**：`docs/design/02-data.md:26-32,52-63,90-100`、`docs/design/05-simulation.md:23-30,105-125`、`docs/design/06-session.md:11-20,31-41`、`docs/design/07-saves.md:37-65`；建议只保留稳定契约/不变量，或明确标注“实现快照，以代码为准”。
- [ ] **中｜“存档/快照”术语仍混用**：`TODO.md` 上文已记录，设计文档仍大量以“快照”指槽下的存档（如 `docs/design/07-saves.md:30,84,93,95` 与 `docs/README.md:75,91`）；需要定一套用户术语并保留代码名的单次映射。
- [ ] **中｜规划器文档的副产输入排序承诺未实现**：`docs/design/03-planner.md:61` 称副产输入工艺排在其提供者之前，`crates/aic-planner/src/resolver.rs:506-522` 实际仅按目标物品与 `ItemId::ALL` 枚举顺序排序；需要实现或改写文档。
- [ ] **低｜依赖清单漏 `thiserror` 等细节**：`docs/design/01-architecture.md:21-22` 对 `aic-planner`/`aic-game` 的依赖列举与各自 `Cargo.toml` 不一致；`docs/design/05-simulation.md:40` 写“四个入口”却列五项，`docs/design/06-session.md:61` 有“蓝图蓝图数据”，`crates/aic-planner/README.md:14-24` 与 `crates/aic-sim/README.md:69-71` 的目录树漏文件。
- [ ] **低｜接口字段名误写为内部参数名**：`docs/game/00-overview.md:45` 写请求字段 `default_seed`，HTTP `CreateSaveRequest` 实际为 `seed`（`crates/aic-server/src/routes/saves.rs:27-32`）；应改用协议字段名。
- [ ] **低｜恢复与测试注释里残留过程语言**：`crates/aic-game/tests/runtime.rs:125,247` 的“P1-1/P1-2”评审编号、`crates/aic-sim/src/save/restore.rs:206-211` 的多行推理式注释不属于当前代码语义；按“只解释现在做什么”收短。

### 命名、参数与可维护性

- [ ] **中｜会话层仍以 `Result<_, String>` 暴露领域错误**：`crates/aic-game/src/session/manager.rs:630-645,669-730` 等与 `GameRuntimeError` 并存的字符串错误让 HTTP 映射只能靠上下文猜测（也导致上一节 400/500 不一致）；应统一为可分类的领域错误枚举，展示文案留给服务层。
- [ ] **中｜`CreateSaveParams` 把文件路径与流程开关混入领域参数**：`crates/aic-game/src/runtime.rs:35-52` 的 `builtin_blueprints_dir: PathBuf`、`load`、`paused` 分别属于存储适配、用例编排与会话启动选项，建议拆成种子来源对象与打开选项，避免非法组合 `paused=true,load=false`。
- [ ] **低｜`SaveStore::is_valid_id` 与 `BlueprintCache::is_valid_id` 重复**：`crates/aic-game/src/saves/store.rs:62-69`、`crates/aic-game/src/library.rs:92-99` 规则相同；可提成共享文件 ID 校验。
- [ ] **低｜`save_active_session` 的标签归一化有永远为 `Some` 的冗余 Option**：`crates/aic-game/src/runtime.rs:318-324` 先 `map/filter/or_else`，随后再次 `as_deref().unwrap_or`；直接得到 `String` 即可。
- [x] **低｜`AppState::save_store()` 暴露可绕过生命周期事务的原始存储句柄（已修）**：`AppState::save_store()`、`session()` 与 `GameRuntime::save_store()`、`session()` 均已删除；测试改为自己构造无锁的 `SaveStore` 或调用运行时命令。
- [ ] **低｜多个高参数/魔法兜底函数难维护**：`crates/aic-sim/src/factory/validate.rs:788-799`（9 参）、`crates/aic-sim/src/compiler/devices.rs:20-31,128-139`（8 参并 `allow(too_many_arguments)`）、`crates/aic-sim/src/save/restore.rs:534-547`（7 参）应收上下文结构；`crates/aic-planner/src/formation.rs:94-99` 的缺输入回退到硬编码 `Xiranite` 应改为数据校验失败；`crates/aic-planner/src/resolver.rs:17-21` 的 600/32/0.5/1e12 常量缺用途说明。
- [ ] **低｜容量判定与旋转公式重复**：`crates/aic-sim/src/world.rs:208-256` 手工重算槽位逻辑，已有 `SlotLimit::used_by`/`limit_for`（`:150-170`）；`crates/aic-blueprint/src/model/geometry.rs:126-143,164-177` 两段旋转公式并行，且与 `aic-sim` 的 `rotate_rect` 邻近重复。应各留一个来源。
- [ ] **低｜前端遗留测试专用/过时 API 与注释**：`web/src/domain/simBuffer.ts:54-65,94-115` 的订阅/版本/格内查询在 `src` 中无消费者，注释仍称“供 React `useSyncExternalStore`/悬停遥测消费”；`web/src/domain/itemDisplay.ts:1-3,40-55` 仍描述已被八边形底托替换的“沿流向矩形朝向”；应删未用 API 或真正接入并更新注释。
- [ ] **低｜前端仍有硬编码游戏静态数据**：`web/src/engine/layers/simItemsLayer.ts:43-68` 的流体颜色/分类色、`web/src/pages/plan/PlanSidebar.tsx:18-21` 的 `REGION_TABS` 不在 `aic-data` 单一来源内；建议导出展示元数据或复用地区列表，否则新增地区/物品会静默漏掉。
- [ ] **低｜前端代码风格小项**：`web/src/engine/TopDownViewport.tsx:39` 文件级 `eslint-disable react-hooks/exhaustive-deps` 范围过大；`web/src/store/gameStore.ts:635-643` 用解构加 `void` 去标签的写法累赘；`web/tests/canvasPresentation.test.ts:14-22` 的 `filled` helper 四个参数共用同一格，命名与参数语义仍可收口。
- [ ] **低｜测试存在时序假设与覆盖缺口**：`crates/aic-game/src/runtime.rs:446-473` 用 500/80ms `timeout` 断言“仍在等待”，`crates/aic-game/tests/runtime.rs:550-568,79-100` 用真实 sleep 轮询/错开毫秒；前端 Vitest 是 `environment: 'node'`，没有组件交互测试。需为当前存档加载最新、关窗保存、写盘失败、投影重叠、`set+delta`、帧身份、详情失败态和键盘交互补回归测试。

---

## 五、存档与服务端二次审查（2026-12-17）

- [x] **中｜存档列表/详情并非真正 fail-closed（已修）**：`list`、`get_detail`、`load` 现在共用同一份逐文件完整解析的严格扫描；任一快照 JSON、版本或清单异常都会让整个槽位无效。已补损坏快照与缺失地区的列表/详情断言。
- [x] **中｜WebSocket 接管后旧连接仍有短暂写权限（已修）**：连接任务只转发 `conn_id + text`；`GameActor` 在解析、执行前校验连接身份。`GameActor` 直接维护当前连接与视角，旧连接（包括迟到命令）无法写入；既有接管测试和新增旧连接步进拒绝测试通过。
- [x] **中｜删除快照或整个存档不是原子操作（已修）**：单文件快照删除是单个目录项操作；删除整个槽先原子重命名到隐藏回收目录再尽力清理。没有半删的多文件快照。
- [x] **低｜自动存档计时任务在会话切换后不会取消（已修）**：不再按会话 `spawn` 睡眠任务；`GameActor` 只持有一个 `auto_save_deadline`，加载时重设、关闭时清空，到点在同一个事件循环里执行。
- [x] **低｜异步请求取消会提前释放生命周期事务（已修）**：生命周期锁已删除；已入队的命令由所有者完整执行，调用方 future 被取消只会丢回复，不会再提前恢复 tick 或与后台写入交错。
