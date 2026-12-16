# 本地多存档、提交与历史

本文对应 `crates/aic-game/src/saves/`、`history.rs`、`runtime.rs` 与会话计时器。说明磁盘上保存什么、保存/读档/删除怎么做。游戏玩法视角见 [../game/10-saved-state.md](../game/10-saved-state.md)。

---

## 一、目录结构与叫法

根目录由 `GameRuntime::new(data_dir/saves)` 决定：

```text
<saves_dir>/
└── save_<unix_ms>_<seq>/                # 存档槽：只是归类
    ├── save.json                        # 槽位元信息
    └── snapshots/
        └── <unix_ms>_<seq>_<manual|auto>/   # 一份完整存档（原子单位）
            ├── snapshot.json            # 存档元信息与地区摘要
            ├── regions/
            │   ├── valley_iv.json       # RegionSave：当前运行状态
            │   └── wuling.json
            └── history/
                ├── valley_iv.json       # RegionHistory：统计与历史合在一起
                └── wuling.json
```

- 存档槽（`save_id`，`save_<unix_ms>_<进程内递增序号>`）只是归类与显示名容器；真正的一份存档是 `snapshots/` 下的时间戳目录，对应代码类型 `SnapshotMeta`。
- 每份存档是**多文件**，不是一个 JSON：`regions/` 存当前运行状态，`history/` 存统计与历史；**统计与历史在同一份 `history/<region>.json` 里，不分成两个目录**。
- `snapshot_id`：`<unix_ms>_<进程内递增序号>_<manual|auto>`。名称/备注是 `label`，与 ID 分开。
- 一份存档内写「游戏持续时间」的 `tick` / `world_secs`（按引擎 tick 推进）；存档目录的 `unix_ms` 是现实时间戳，两者无关。`tick` 属于每份存档，不放在槽位上。
- 写入中的临时快照目录名以 `.` 开头：`.<snapshot_id>.<pid>.<seq>.tmp`，列表扫描跳过以 `.` 开头的目录。
- 所有 JSON 由 `aic_sim::atomic_write_string` 原子替换（同目录隐藏临时文件 → 落盘 → 重命名）。

---

## 二、磁盘字段

### 1. 槽位 `save.json` → `SaveSlotMeta`

当前 `GAME_SAVE_FORMAT_VERSION = 3`。

| 字段 | 类型 | 含义 |
| :--- | :--- | :--- |
| `version` | `u32` | 存档格式版本；当前 3 |
| `id` | `String` | 存档槽标识，与目录名一致 |
| `name` | `String` | 玩家可读的存档槽名称 |
| `created_at_ms` | `u64` | 建档时间 |
| `updated_at_ms` | `u64` | 最近写入或改名时间 |

最新就是 `snapshots/` 下 `created_at_ms` 最大、同毫秒时序号最大的那一份。

### 2. 存档 `snapshot.json` → `SnapshotMeta`

| 字段 | 类型 | 含义 |
| :--- | :--- | :--- |
| `version` | `u32` | 当前 3 |
| `id` | `String` | 存档标识（与目录名一致） |
| `kind` | `manual` / `auto` | 手动保存或自动存档（初始建档是 `manual`） |
| `label` | `Option<String>` | 备注名称，默认按来源填 |
| `created_at_ms` | `u64` | 保存时间（现实时间戳，不参与游戏时间） |
| `tick` | `u64` | 全游戏统一游戏演出拍号（0.5s/拍） |
| `world_secs` | `u64` | `tick / 2` 折算的游戏持续时间（秒） |
| `active_region` | `RegionId` | 保存时查看的地区（读档后的默认地区） |
| `active_zones` | `Map<RegionId,String>` | 各地区各自最近查看的基地 `zone` |
| `regions` | `Map<RegionId, SnapshotRegionSummary>` | 每地区概况：`region_name`、`base_count`、`building_count`、`warehouse_item_kinds`；同时是载入时校验的地区清单 |

每份存档记录保存时间、游戏持续时间与查看位置。

### 3. 地区存档与统计历史

- `regions/<region>.json` 是 `aic_sim::RegionSave`：地区、共享总仓库存、各基地工厂布局、可选 `WorldSnapshot` 运行态；正常保存时 `runtime` 是完整运行态，不是冷启动空档。
- `history/<region>.json` 是 `aic_game::RegionHistory`，统计与历史在同一份文件中：`buckets_1m`（60）、`buckets_1h`（24）、`buckets_12h`（14）、`pending_1h`、`pending_12h`、`ticks_since_sample`、`pending_1m_produced` / `pending_1m_consumed`。每个 `HistoryBucket` 存 `end_tick` 与只含非零项的 `produced` / `consumed`。
- `HistoryTracker` 随保存记录半桶累计，任意拍存读档后分钟相位与历史不丢。详见 [../game/10-saved-state.md](../game/10-saved-state.md)。
- 一份存档是**整游**的：两个地区各自完整的 `RegionSave` 与 `RegionHistory`。不含剪贴板、纯界面选择、相机或连接状态。

---

## 三、SaveStore 的操作

`SaveStore` 持有 `(dir: PathBuf, io_lock: Arc<RwLock<()>>)`，克隆共享同一把读写锁：`list`、`get_detail`、`load` 取共享读锁，可彼此并行；`create_save`、`append_snapshot`、`rename`、`delete_save`、`delete_snapshot` 取独占写锁。公开方法各自在入口加锁，内部只调用不加锁的私有辅助函数，避免重入。磁盘锁与 [06-session.md](./06-session.md#一会话状态结构) 的生命周期事务配合：读取不进入生命周期事务，写盘期间读取等待锁而不是返回错误。

### 1. `create_save(name, draft) -> LoadedSnapshot`

1. 校验名称 `trim` 非空；生成 `save_id` 与 `now`。
2. 写临时快照目录：`snapshot.json`、`regions/<r>.json`、`history/<r>.json`（缺失历史用空历史），失败则清理。
3. 临时目录原子重命名为 `snapshots/<snapshot_id>/`。
4. 写 `save.json`（`updated_at_ms = now`）并返回 `LoadedSnapshot`。若写槽位元信息失败会清理刚建好的新存档目录。

初始草稿来自 `GameRuntime::create_save`：`kind=manual`、`label="初始建档"`、各地区默认基地、`tick=0`、各地区默认空历史。

### 2. `append_snapshot(save_id, draft) -> LoadedSnapshot`

1. 要求 `save.json` 存在（已删存档不会复活目录），读取并校验版本。
2. `write_snapshot_inner`：生成 `snapshot_id` 与 `created_at_ms`，计算地区摘要，写临时目录并整体重命名为正式快照目录。
3. 把 `slot.updated_at_ms` 设为 `now` 并写回 `save.json`；没有“最新指针”要改，因为读取时按时间取最新。
4. 若 `kind=auto`，扫描全部快照，按时间倒序；自动存档超过 `AUTO_SAVE_MAX_COUNT = 10` 时删除最旧的自动存档，跳过最新一份与所有手动存档。删除失败被忽略。
5. 返回 `LoadedSnapshot { slot, snapshot, regions, histories }`。

写盘发生在 `GameRuntime` 的生命周期事务内（tick 暂停），`SaveStore::append_snapshot` 取独占写锁；并发的列表/详情读取等待写锁而不失败。不存在“写完了才发现会话变了”的回写路径。

### 3. `rename(save_id, new_name) -> SaveSlotMeta`

读 `save.json`、校验版本、把名称 `trim` 后写回并设 `updated_at_ms = now`。

### 4. `delete_save(save_id)`

确认目录存在后 `remove_dir_all(save_dir)`；允许清理损坏存档。运行时另行禁止删除当前活跃存档。

### 5. `delete_snapshot(save_id, snapshot_id)`

1. 确认快照目录存在，严格读取整个槽位。
2. 若快照总数 `<= 1` 返回 `InvalidInput("不能删除存档内唯一保留的快照")`。
3. 删除目标目录；**不需要改任何最新指针**。最新一份也可以在游玩中删，删完再读就是剩下的时间最大的一份；活跃会话保持运行，不维护“是否已保存”状态。

### 6. 读路径

- `list()`：扫描 `saves_dir` 的直接子目录，跳过非目录、`.` 开头或非法 ID（`[a-z0-9_-]{1,64}`）。对每个目录 `inspect_slot` 严格读取；单个存档出错时仍列入一个 `GameSaveSummary { valid: false, error: Some(reason), id/name 使用目录名, latest: None, ... }`，不影响其他存档。按 `updated_at_ms` 倒序、`id` 升序排列。
- `get_detail(save_id)`：`read_verified_slot` 返回槽位元信息与按时间倒序的全部存档元信息。
- `load(save_id, snapshot_id?)`：未指定则取已排序列表的第一份；指定则取该 ID。要求快照目录存在、`snapshot.json` 合法且 `regions` 非空；逐个地区解析 `regions/<r>.json` 与 `history/<r>.json`（历史文件版本必须等于 `HISTORY_FORMAT_VERSION`）；返回 `LoadedSnapshot`。
- 排序：`created_at_ms` 倒序；同毫秒时比较 ID 第二段的序号；再同则比较完整 ID。没有其他“最新”记录。

### 7. 整档 fail-closed

满足任一条件就把整个槽位判为损坏、不返回部分数据：

- `save.json` 缺失、JSON 损坏、版本不等于 3；
- `snapshots/` 下没有任何有效快照目录，或任一非隐藏快照目录缺 `snapshot.json`、版本不合法、`regions` 为空；
- 任一存档声明的地区缺 `regions/<r>.json` 或 `history/<r>.json` 文件。

扫描不校验地区 JSON 的语义（由后续 `load` 与 `GameSessionManager` 的静态校验处理）。`.tmp` 等点开头目录不参与扫描。

---

## 四、与会话的衔接

`GameRuntime` 中会改变活跃会话或存档的操作都先取得同一个可等待的生命周期事务（`ArchiveTransactionGuard`），按取得顺序串行执行；列表与详情是纯读取，只走 `SaveStore` 读锁，不等待生命周期事务。自动存档只尝试立即取得事务，已有事务时跳过本轮。

| 操作 | 流程 |
| :--- | :--- |
| `create_save(load=false)` | 进入生命周期事务 → 生成地区初始数据 → `SaveStore::create_save`，不激活会话 |
| `create_save(load=true)` | 进入生命周期事务；若当前有活跃会话先保存一份“切换前保存”；建档 → `load_from_snapshot` → 返回 `SessionSnapshot` |
| `load_save` | 进入生命周期事务 → 先确定目标（无 `snapshot_id` 时取当时最新）→ 若有活跃会话先保存“切换前保存” → `SaveStore::load` → `load_from_snapshot` |
| `save_active_session(label)` | 进入生命周期事务 → `capture_state` → `append_snapshot(kind=manual)` → 返回 `session_id/slot/snapshot` |
| `rename_save` | 进入生命周期事务 → `store.rename` → 活跃会话同步 `save_name` |
| `delete_save` | 进入生命周期事务 → 若为活跃存档返回 `InvalidInput`，否则删除整个槽位 |
| `delete_snapshot` | 进入生命周期事务 → `store.delete_snapshot`；不改会话 |
| `close_session` | 进入生命周期事务 → 若有活跃会话先保存“退出前保存”，成功后关闭；失败留在会话 |
| 自动存档 | 计时器到点尝试立即进入生命周期事务，事务忙碌则跳过；见 [06-session.md](./06-session.md#五自动存档) |

`list_saves`、`get_save_detail` 不进入生命周期事务，直接调用 `SaveStore::list` / `get_detail` 的共享读锁，因此可以彼此并发，也可以在生命周期事务进行时读取；若恰逢写盘，则在读锁上等待写完。

`SessionSnapshot` / `SimFrame` / `SaveSessionResponse` 只携带会话身份、当前状态与新存档元信息。保存来源默认值：

| 来源 | `kind` | 默认 `label` | 触发 | 展示保留 |
| :--- | :--- | :--- | :--- | :--- |
| 初始建档 | `manual` | `初始建档` | 新建存档 | 永久保留，直到手动删除 |
| 手动保存 | `manual` | `手动保存` 或用户输入 | `/api/session/save` | 永久保留 |
| 切档前保存 | `manual` | `切换前保存` | 从当前会话加载另一份存档前 | 永久保留 |
| 退出前保存 | `manual` | `退出前保存` | `/api/session/close`、应用退出 | 永久保留 |
| 自动存档 | `auto` | `自动存档` | 会话存活期间每 600s 真实时间（暂停也计时） | 最多 10 份自动存档，裁剪最旧，不删最新 |

### `load_from_snapshot` 的现有补全

启动时仍会补齐当前 `CATALOG.regions()` 中缺失的地区（`RegionSave::new_blank_region` 与空历史）；`active_region` 合法时用它，否则取已编译的第一个地区；`active_zones` 项合法时用它，否则取该地区第一个基地。地区存档自身语义校验失败会使整个加载失败。这些补全是否需要改为严格拒绝，仍列在 [TODO.md](../../TODO.md) 的“兜底”核对项里。

---

## 五、历史桶的生成与归并

`HistoryTracker::on_tick` 每拍按 `world.metrics()` 的累计产/消数组做差，把增量加到 `pending_1m_*`；`ticks_since_sample += 1`。到 `120` 拍（1 分钟）时生成 `HistoryBucket { end_tick: unified_tick, produced, consumed }`，清空分钟累计并 `push_1m_bucket`：

1. 把该分钟桶推入 `buckets_1m`（容量 60，超出丢最旧）。
2. 把该分钟桶 merge 到 `pending_1h.bucket`，`pending_1h.count += 1`；满 60（1 小时）时取出作为 1 小时桶推入 `buckets_1h`（容量 24），再 merge 到 `pending_12h.bucket`，`pending_12h.count += 1`；满 12（12 小时）时推入 `buckets_12h`（容量 14）。
3. 每档只记录非零物品；`end_tick` 是该桶最后结算的统一拍号；未凑满上级桶的中间值随 `pending_1h` / `pending_12h` / `ticks_since_sample` / `pending_1m_*` 写入 `history/<region>.json`，读档后继续累计。

`RegionHistory::push_1m_bucket` 也用于测试中批量构造历史，验证 60×1m → 24×1h → 14×12h 的容量与聚合。
