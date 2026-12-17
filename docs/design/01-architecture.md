# 程序架构与模块边界

本文是程序设计的入口：说明仓库由哪些 crate 组成、各自负责什么、包之间的真实依赖方向，以及一次操作从入口到存储会经过哪些层。

---

## 一、Cargo 工作区与依赖

主工作区在根目录 `Cargo.toml`，包含 `crates/` 下七个包；桌面壳 `desktop/` 有独立的工作区，不参与主工作区的测试，也不把 Tauri 平台依赖带给核心库。

```text
aic-data ──▶ aic-sim ──▶ aic-blueprint ──▶ aic-game ──▶ aic-server
   │            ▲                              ▲             ▲
   ├──▶ aic-planner ───────────────────────────┼─────────────┤
   └───────────────────────────────────────────┴──▶ aic-cli ──┘
```

- `aic-data` 只依赖 `serde`。
- `aic-sim` 运行期只依赖 `aic-data`、`serde`、`serde_json`、`thiserror`；`aic-blueprint` 只出现在它的测试依赖中，用来复用内置蓝图。
- `aic-blueprint` 依赖 `aic-data` 与 `aic-sim`，把蓝图落成 `BaseFactory` 并用工厂校验器检查。
- `aic-planner` 只依赖 `aic-data` 和 `serde`，不依赖仿真或运行时。
- `aic-game` 依赖 `aic-blueprint`、`aic-data`、`aic-sim`，再加 `serde`/`serde_json`/`tokio`/`tracing`。
- `aic-server` 汇聚 `aic-game`、`aic-planner`、`aic-sim`、`aic-blueprint`、`aic-data`，使用 Axum、Tokio、Tower HTTP 提供传输壳。
- `aic-cli` 汇聚 `aic-data`、`aic-planner`、`aic-sim`、`aic-blueprint`，使用 Clap 提供命令行壳。

**方向约束**：静态定义在最底层；计划、校验、仿真是不接触 HTTP/界面表现的计算层；`aic-game` 把静态规则、仿真世界和本地持久化组成单人游戏运行时；`aic-server` 只做协议映射和资源托管，不重新实现领域规则。

---

## 二、每个 crate 的职责

### `aic-data`（静态数据）

- 定义强类型 ID：`ItemId`、`BuildingId`、`RecipeId`、`RegionId`。
- 维护物品、建筑、配方、地区与默认优先级的全部手工数据。
- 维护跨数据的规则表：`ENVIRONMENT_DOMAINS`（哪些发射设备提供哪类环境、容量、维持配方、默认优先设备）、`FORMATION_RULES`（明/晦/衡阵列的周期、每层投影单位、转化比例与物品映射），以及物流速率与燃料常量。
- 提供 `CATALOG` 统一目录与校验测试；运行期不读取外部数据文件。

### `aic-sim`（单地区仿真内核）

- `factory`：`BaseFactory`/`BuildingPlacement` 等基地实体表示，及静态校验 `factory_validate`（碰撞、边界、端口、供电覆盖、配置、地区/建筑上限）。
- `compiler`：一次性的冷路径编译，把实体坐标与物流折线展开为 `CompiledRegion`（设备行为、端口与端点连接、暗管、投影区、物流节点、逆拓扑调度表）。
- `world`：`SimWorld` 与紧凑数组运行态、随机数、配额池、满仓策略、运行选项。
- `tick`：2Hz 三阶段推进 `tick_step`。
- `save`：`RegionSave`/`WorldSnapshot` 的拍摄、鲁棒恢复、读写，以及 `validate`/`inspect`/`compile`/`simulate` 统一入口。
- `metrics`：稳态报告 `SimReport`。
- `ledger`：统计计量事件 `LedgerEvent` 与采样窗口 `Meter`。

### `aic-blueprint`（蓝图文档）

- `model`：`Blueprint` 由 `placement`、`info`、`requirements` 三段组成；实现包围盒、归一化、旋转、BOM 与结构校验。
- `ops`：落位 `stamp`/`stamp_with_mode`、整基地转工厂、从基地框选提取 `capture`/`from_factory`。
- `scenario`：按 `requirements.intended` 把多个文件/通配符/目录里的蓝图分组到地区和基地，生成完整初始 `RegionSave`。

### `aic-planner`（静态规划）

- `request`：请求字段、原子/组合工艺单元 `ProcessDef`、地区限制与用户覆写合并后的 `EffectiveRules`。
- `resolver`：两层不动点求解（内层连续流量分配与外层激活/环境需求回灌）。
- `graph`：从稳态解生成 `DependencyGraph` 与面向界面的 `Vec<TreeNode>`。
- `environment`/`formation`/`workload`：激活与环境维持、阵列直穿过带、设备或阵列用量。
- `report`/`cycle`/`error`：结果汇总、循环诊断与错误。

### `aic-game`（本地游戏运行时）

- `saves`：存档槽与多文件存档的模型 `SaveSlotMeta`/`SnapshotMeta`/`SnapshotDraft`、读写器 `SaveStore`。
- `history`：`RegionHistory` 三档生产历史与逐拍采样器 `HistoryTracker`。
- `session`：`GameSessionManager`、后台 2Hz 驱动循环、`SimFrame`/`DeviceRuntimeDetail` 投影、WebSocket 消息与内部信号。
- `library`：蓝图目录指纹缓存 `BlueprintCache`、单图隔离摘要、蓝图种子存档读取。
- `runtime`：`GameRuntime` 门面，持有存储、会话与缓存；通过可等待的生命周期事务串行化保存/读档/创建/重命名/删除/关闭等会改变会话或存档的操作，列表与详情由 `SaveStore` 读写锁支持并发。

### `aic-server`（传输壳）

- `routes/*`：把 HTTP/WS 请求翻译为 `aic-planner::plan`、`BlueprintCache`、`GameRuntime` 调用并映射错误码。
- `lib.rs`：`AppState`、本机 Origin 校验、CORS、压缩、Trace、静态文件与 SPA 回退。
- `error.rs`：领域错误到 HTTP 状态码与 `{ "error": "中文说明" }` 的统一映射。

### `aic-cli`（命令行壳）

- 四组子命令：`data`、`plan`、`blueprint`（别名 `bp`）、`sim`。
- 参数解析与终端输出在 CLI；计算与文件格式全部来自库。

### `web` 与 `desktop`

- `web/` 只通过本机 HTTP 与 WebSocket 和 `aic-server` 通信。
- `desktop/` 是 Tauri 2 壳：启动时以子进程方式拉起随包的 `aic-server`（同目录可执行文件，随机本机端口），打开指向该地址的窗口，并随包携带静态前端和 Release 版 CLI/Server。

---

## 三、运行时对象关系

```text
aic-server::AppState
├── data_dir / bundled_dir
├── quit_signal 宿主退出信号（可选）
├── game: GameRuntime
│   ├── save_store: SaveStore（内部 RwLock<()> 多读单写）── <data_dir>/saves
│   ├── session: Arc<GameSessionManager>
│   │   ├── host: Mutex<SessionHost>（active、driver_started、shutdown、active_ws）
│   │   ├── signals: broadcast::Sender<SessionSignal>
│   │   ├── wakeup: Notify
│   │   ├── lifecycle_lock: Arc<tokio::sync::Mutex<()>>
│   │   ├── tick_paused: Arc<AtomicBool>
│   │   └── save_store（后台自动存档使用，共享同一读写锁）
│   └── blueprint_cache: Arc<BlueprintCache>
└── blueprint_cache()/session()/save_store() 访问器
```

- `GameRuntime::new` 只构造对象，不启动后台任务。
- 第一次 `load_from_snapshot`（在建档并加载或单独读档时）通过 `ensure_driver_started` 懒启动 2Hz 驱动循环，整个管理器生命周期只有一条驱动任务。
- `close_session` 清空活跃会话并广播 `Closed`；驱动循环继续存在，停在 `Notify` 上等待下一次加载唤醒，直到运行时销毁时 `shutdown` 置位。

---

## 四、核心数据流

### 1. 静态规划

```text
HTTP POST /api/plan 或 CLI plan
→ PlanRequest（地区、目标、控产、覆写、禁用、外供、上限）
→ EffectiveRules::build 合并地区限制并建立候选工艺
→ resolver 两层收敛
→ graph 依赖图与多树 → report::PlanResult
→ JSON / 终端报表
```

不读写任何用户文件，不修改游戏状态，结果由请求完全确定。

### 2. 蓝图到地区存档、再到仿真

```text
蓝图 JSON → Blueprint::from_file（结构校验）
→ to_factory / to_test_factory / 地区场景 to_complete_save
→ BaseFactory / RegionSave（静态布局，runtime=None）
→ RegionSave::into_world → compile + 注入总仓 + 恢复 WorldSnapshot
→ tick_step × N
→ world.capture_save → 新 RegionSave（runtime=Some(WorldSnapshot)）
```

`warmup` 只控制统计窗口，不改变物理过程；`simulate_with_progress` 只输出报告和新存档，不自己写文件。

### 3. 实时会话启动与推进

```text
浏览器/桌面
→ GET /api/session/ws 升级 → register_ws_connection
→ 推送 idle 或 snapshot + frame
→ 服务端 2Hz driver 每拍对全部地区 step_all_regions_once
→ SessionSignal::Tick → 当前连接按订阅视角 project_frame
→ WebSocket 下行 frame（传送带在途、设备状态、总仓、功率等）
```

命令通过同一 WebSocket 上行：`subscribe`、`playback`、`step`、`adjust_warehouse`、`ping`；有 `req_id` 时回报 `ack`。

### 4. 手动保存、自动存档与读档

```text
手动保存 POST /api/session/save
→ GameRuntime::save_active_session
→ 进入生命周期事务（并发请求在此排队）
→ capture_state 复制当前全部地区 RegionSave + 历史
→ SaveStore::append_snapshot 写快照目录与槽位元信息
→ 返回 session_id、槽位与新存档元信息

自动存档
→ 会话加载时启动的计时器每 600s 真实时间触发（暂停也计时）→ 尝试立即进入生命周期事务，已有事务则跳过本轮 → 同样 append_snapshot → AutoSaved 广播

读档 POST /api/session/load
→ 先确定目标；有活跃会话时先保存「切换前保存」
→ SaveStore::load 读目标快照全部地区与历史
→ load_from_snapshot 重建各地区 SimWorld、恢复历史
→ 新建 session_id，启动新的自动存档计时器
```

### 5. 本地文件写入

- `SaveStore` 自身以 `RwLock<()>` 保护文件访问：列表、详情与读档取共享读锁可并行，写盘取独占写锁；`GameRuntime` 另以可等待的生命周期事务串行化会改变会话或存档的操作。
- JSON 文件通过 `aic_sim::atomic_write_string` 写入：同目录隐藏临时文件 → `sync_all` → 原子重命名。
- 蓝图用户文件同样经过 `atomic_write_string`；内置蓝图只读。

---

## 五、并发与权威

| 状态/动作 | 保护方式 | 权威所在 |
| :--- | :--- | :--- |
| 活跃会话、视图、连接代次、驱动标志、快照捕获 | `std::sync::Mutex<SessionHost>` | `GameSessionManager` |
| 生命周期事务（创建/读档/保存/改名/删除/删除快照/关闭）与手动 step、改总仓 | 可等待的异步互斥锁 `lifecycle_lock`：并发请求排队等待；持有期间 `tick_paused` 暂停 tick；自动存档尝试立即占用，忙碌则跳过本轮 | `GameSessionManager` / `GameRuntime` |
| 存档文件读写（列表、详情、读档、写入、删除） | `SaveStore` 内部 `Arc<RwLock<()>>`：多读并行、单写独占，写盘期间读取等待锁 | `SaveStore` |
| 蓝图目录列表缓存 | `RwLock<HashMap<...>>` + 目录指纹 | `BlueprintCache` |
| 布局展开、选中、相机、图层 | 前端内存 | `web/src/store/*` |

软件定位是**单人单会话本地工具**：同一时刻至多一个活跃会话、一条活跃 WebSocket 连接；新的 WS 连接会接管旧连接并向旧连接发送 `4001 (superseded)`。多进程同时操作同一数据目录不在保护范围内。

---

## 六、数据归属与边界

| 类别 | 内容 | 存放位置 | 进入前端的方式 |
| :--- | :--- | :--- | :--- |
| 静态定义 | 物品、建筑、配方、地区、优先级、物流速率常量 | `crates/aic-data` 源码 | `aic-cli data export` 生成 `web/src/generated/*.json`，构建时打包 |
| 用户蓝图 | 用户自建蓝图 JSON | `<data_dir>/blueprints/user/<id>.json` | 蓝图 HTTP 接口 |
| 内置蓝图 | 随仓库携带的蓝图 | 仓库 `blueprints/builtin/`；桌面包随包资源；运行数据目录副本 | 蓝图 HTTP 接口 |
| 游戏存档 | 存档槽、历史与保存内容 | `<data_dir>/saves/` | 存档 HTTP 接口与会话接口 |
| 计算结果 | 规划结果、校验报告、实时帧与单机详情 | `aic-planner`/`aic-sim`/`aic-game` 进程内存 | HTTP 响应或 WebSocket |
| 界面状态 | 路由、选中的实体、弹窗栈、相机、图层、检查状态 | 浏览器/WebView 内存 | 不离开前端 |

接口只传内部 ID 与状态数据；中文名、图标、尺寸等由前端从生成的静态目录补齐。校验文案由后端统一生成，CLI 和网页共用同一句中文描述。

详细的数据目录格式见 [02-data.md](./02-data.md)；会话与存档协议见 [06-session.md](./06-session.md)、[07-saves.md](./07-saves.md)。
