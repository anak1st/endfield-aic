# 三层多存档、历史与保存事务

本文对应 `crates/aic-game/src/saves/`、`history.rs`、`runtime.rs` 以及会话驱动中的自动存档部分，说明**磁盘上究竟保存了什么、保存/读档/删除逐步怎么做、当前代码的锁与提交规则**。游戏玩法视角的状态说明见 [../game/10-saved-state.md](../game/10-saved-state.md)。

---

## 一、目录结构

根目录由 `GameRuntime::new(data_dir/saves)` 指定的 `saves_dir` 决定：

```text
<saves_dir>/
└── <save_id>/
    ├── save.json                         # 第一层：槽位元信息 + 最新快照指针
    └── snapshots/
        └── <snapshot_id>/
            ├── snapshot.json             # 第二层：保存点元信息
            ├── regions/
            │   ├── valley_iv.json        # 第三层：RegionSave
            │   └── wuling.json
            └── history/
                ├── valley_iv.json        # 第三层：RegionHistory
                └── wuling.json
```

- `save_id`：`save_<unix_ms>_<进程内递增序号>`。
- `snapshot_id`：`<unix_ms>_<进程内递增序号>_<manual|auto>`。名称/备注（`label`，如「初始建档」「手动保存」「自动存档」）与 ID 不同，可自定义。
- 写入中的临时快照目录名以 `.` 开头：`.<snapshot_id>.<pid>.<seq>.tmp`，列表与完整性扫描跳过以 `.` 开头的目录。
- 所有 JSON 文件通过 `aic_sim::atomic_write_string` 原子替换（同目录隐藏临时文件 → `sync_all` → rename）。

---

## 二、磁盘字段

### 1. 第一层 `save.json` → `SaveSlotMeta`

当前 `GAME_SAVE_FORMAT_VERSION = 2`。

| 字段 | 类型 | 含义 |
| :--- | :--- | :--- |
| `version` | `u32` | 存档格式版本；当前写入 2 |
| `id` | `String` | 整个槽位一个 ID，目录名一致 |
| `name` | `String` | 玩家可读的存档展示名（唯一可自由改名的地方） |
| `created_at_ms` | `u64` | 建档时间 |
| `updated_at_ms` | `u64` | 最近一次成为最新快照或重命名的时间 |
| `latest_snapshot_id` | `Option<String>` | 槽位时间线的最新快照 ID；旧数据为空串时反序列化为 `None` |
| `latest_session_id` | `Option<String>` | 写入上述最新指针时的来源会话 ID |
| `latest_state_rev` | `u64` | 写入上述最新指针时的会话 `state_rev` |

这几个字段的用途不同：

- `latest_snapshot_id` 是槽位时间线上的“最新”指针：默认读档（未指定快照时）选它，界面/接口据此标示最新，自动清理必须跳过它，指针失效会使整档判为损坏。
- `latest_session_id` 与 `latest_state_rev` 不参与展示，只是当前并发写入方式的防乱序记录：`write_snapshot_inner` 发现同会话的 `state_rev` 更小时不推进最新；换了会话则视为新分支推进。它们并不表示“当前活跃会话”。保存统一进生命周期事务、写盘顺序不再交错后，这两个字段没有存在必要，可以删除。

### 2. 第二层 `snapshot.json` → `SnapshotMeta`

| 字段 | 类型 | 含义 |
| :--- | :--- | :--- |
| `version` | `u32` | 当前写入 2 |
| `id` | `String` | 快照 ID（与目录名一致） |
| `kind` | `manual` / `auto` | 手动保存或自动存档（初始建档是 `manual`） |
| `label` | `Option<String>` | 备注名称，默认按来源填入 |
| `created_at_ms` | `u64` | 拍摄/保存时间 |
| `tick` | `u64` | 全游戏统一会话拍号（0.5s/拍） |
| `world_secs` | `u64` | `tick / 2` 折算的统一世界秒数 |
| `state_rev` | `u64` | 拍摄时的会话状态版本 |
| `session_id` | `Option<String>` | 拍摄来源会话 ID（初始建档为 `None`） |
| `active_region` | `RegionId` | 拍摄时查看的地区（回档后的默认地区） |
| `active_zones` | `Map<RegionId,String>` | 各地区各自最近查看的基地 `zone` |
| `regions` | `Map<RegionId, SnapshotRegionSummary>` | 每地区概况：`region_name`、`base_count`、`building_count`、`warehouse_item_kinds`；同时是载入时校验的地区清单 |

`SnapshotRegionSummary` 只是概览；真实数据在每个快照的 `regions/*.json`（`RegionSave`）与 `history/*.json`（`RegionHistory`）中。`snapshot.regions` 的键集合决定了一份快照声明自己包含哪些地区；载入时每个声明地区都必须存在对应文件。

### 3. 第三层：地区存档与历史

- `regions/<region>.json` 是 `aic_sim::RegionSave` 序列化：地区、共享总仓库存、各基地工厂布局、可选 `WorldSnapshot` 运行态。字段与拍摄范围见 [05-simulation.md](./05-simulation.md)。对一次正常保存来说，这个 `RegionSave.runtime` 已由 `SimWorld::capture_save` 填入完整运行态（不是冷启动空档）。
- `history/<region>.json` 是 `aic_game::RegionHistory` 序列化：

| 字段 | 内容 |
| :--- | :--- |
| `version` | 历史格式版本（当前 1） |
| `buckets_1m` | 最近 60 个 1 分钟桶（最多 60 点） |
| `buckets_1h` | 最近 24 个 1 小时桶（最多 24 点） |
| `buckets_12h` | 最近 14 个 12 小时桶（最多 14 点） |
| `pending_1h` | `PendingRollup { count, bucket }`，累计尚未凑满 60 个 1 分钟桶的汇总 |
| `pending_12h` | `PendingRollup`，累计尚未凑满 12 个 1 小时桶的汇总 |
| `ticks_since_sample` | 当前 1 分钟桶内已推进拍数（`% 120`） |
| `pending_1m_produced` / `pending_1m_consumed` | 当前未满分钟里各物品已累计的产出/消耗件数（只记非零） |

每个 `HistoryBucket` 存 `end_tick`、非零的 `produced: Map<ItemId,u64>` 与 `consumed: Map<ItemId,u64>`。`HistoryTracker` 随每次保存记录这些半桶累计，所以任意拍存读档后分钟相位与历史不会丢。历史桶的详细规则见 [../game/10-saved-state.md](../game/10-saved-state.md)。

### 4. 快照总大小与内容

一份快照是**整游**的：两个地区（`CATALOG.regions()` 的全部地区）各自完整的 `RegionSave` 与 `RegionHistory`，加上一份槽位记录和来源元信息。不是只存当前查看地区，也不存剪贴板、纯界面选择、相机/缩放、连接状态。

---

## 三、槽位与快照的读写操作

`SaveStore` 是可克隆的 `(dir, write_lock: Arc<Mutex<()>>)`。所有写操作（建档、追加快照、重命名、删档、删快照）在 `write_lock` 内执行；列表、详情、加载**不获取该锁**。读取通过目录扫描和 JSON 解析进行。

### 1. `create_save(name, draft) -> LoadedSnapshot`

1. 校验名称 `trim` 非空；在写锁内生成 `save_id` 与 `now`。
2. 生成 `SnapshotMeta`（`version=2`，`id` 为 `generate_snapshot_id(kind)`，各项摘要）与初始槽位（`latest_snapshot_id=None`、`latest_session_id=None`、`latest_state_rev=0`）。
3. 调用 `write_snapshot_inner(slot, draft)` 写快照目录并更新槽位，返回 `LoadedSnapshot { slot, snapshot, regions, histories }`。

初始建档草稿来自 `GameRuntime::create_save`：`session_id=None`、`state_rev=0`、`kind=manual`、`label=Some("初始建档")`、各地区默认基地、`tick=0`。`load=true` 时随后加载成会话。

### 2. `append_snapshot(save_id, draft) -> SavedSnapshot`

1. 校验 `save_id`；在写锁内要求 `save.json` 存在，否则 `NotFound`（不会为已删存档复活目录）。
2. 读 `save.json` 并校验版本；调用 `write_snapshot_inner`。

`write_snapshot_inner`：

1. 校验 `draft.regions` 非空；创建 `snapshots/`。
2. 生成 `snapshot_id`、`created_at_ms=now`；由草稿地区计算 `SnapshotRegionSummary` 与 `SnapshotMeta`。
3. 在临时目录写 `snapshot.json`、对每个地区写 `regions/<r>.json` 与 `history/<r>.json`（缺失历史用默认空历史）。写失败清理临时目录并返回错误。
4. 将临时目录原子重命名为正式 `snapshots/<snapshot_id>`。到这里文件已经完整，但槽位指针未变。
5. 计算 `same_session = slot.latest_session_id.is_some() && draft.session_id.is_some() && slot.latest_session_id == draft.session_id`；`became_latest = slot.latest_snapshot_id.is_none() || !same_session || draft.state_rev >= slot.latest_state_rev`。即：无最新指针、换了一个会话（例如读历史快照后新开分支）、或同一会话版本不倒退时推进最新。
6. 当 `became_latest` 为真：更新 `slot.latest_snapshot_id = Some(snapshot_id)`、`latest_session_id = draft.session_id`、`latest_state_rev = draft.state_rev`、`updated_at_ms = now`，写 `save.json`。
7. 如果 `draft.kind == Auto`：调用 `prune_auto_snapshots`，扫描全部快照，按 `created_at_ms`、`id` 倒序排列自动快照；超过 `AUTO_SAVE_MAX_COUNT = 10` 的旧自动快照逐个删除目录，但永远跳过当前 `latest_snapshot_id`。手动快照永不自动裁剪。删除失败被忽略。
8. 返回 `SavedSnapshot { loaded: LoadedSnapshot { slot, snapshot, regions: draft.regions, histories: draft.histories }, became_latest }`。

注意：`append_snapshot` 即使结果 `became_latest=false` 也**已经把快照写入了磁盘**，只是槽位最新指针未改变；这是一条历史时间线记录，不会在列表详情里消失。

### 3. `rename(save_id, new_name) -> SaveSlotMeta`

写锁内读取并校验槽位，`name = trim` 非空，设 `updated_at_ms = now`，原子写回 `save.json`，返回更新后的槽位。

### 4. `delete_save(save_id)`

写锁内确认目录存在后 `remove_dir_all(save_dir)`，整档删除（包括损坏存档亦可清理）。

### 5. `delete_snapshot(save_id, snapshot_id)`

写锁内：

1. 确认快照目录存在；严格读取槽位（要求整档当前有效）。
2. 若快照总数 `<= 1` 返回 `InvalidInput("不能删除存档内唯一保留的快照")`。
3. 删除目标快照目录。
4. 如果删的是 `slot.latest_snapshot_id`：重新扫描剩余快照（按时间倒序）；取第一份作为新的 `latest_snapshot_id`，同时把 `latest_session_id`、`latest_state_rev` 回退为那份快照的 `session_id`/`state_rev`，`updated_at_ms = now`，写 `save.json`。
5. 如果删的是非最新快照，不改 `save.json`。

### 6. 读路径

- `list()`：扫描 `saves_dir` 的直接子目录，跳过非目录、以 `.` 开头或非合法 ID（`[a-z0-9_-]{1,64}`）的项。对每个目录 `inspect_slot` 严格读取；单个存档出错时仍列入一个 `GameSaveSummary { valid: false, error: Some(reason), id/name 使用目录名, latest: None, ... }`，不影响其他存档。最后按 `updated_at_ms` 倒序、`id` 升序排列。
- `get_detail(save_id)`：要求目录存在；`read_verified_slot` 后返回槽位与按时间倒序的全部快照元信息。
- `load(save_id, snapshot_id?)`：无参数则读 `slot.latest_snapshot_id`，指定则取该 ID；要求快照目录存在、`snapshot.json` 合法且 `regions` 非空；逐个地区解析 `regions/<r>.json`（`RegionSave::from_file`）与 `history/<r>.json`（校验 `version == HISTORY_FORMAT_VERSION`）；返回 `LoadedSnapshot`。

### 7. 整档 fail-closed（`read_verified_slot` / `scan_snapshots_strict`）

满足任一条件就把整个槽位判为损坏、不返回部分数据：

- `save.json` 缺失、JSON 损坏、版本不在 `1..=2`（HEAD 当前实现的版本范围；见文末待确认项）。
- `snapshots/` 下没有任何有效快照目录，或任一非隐藏快照目录缺 `snapshot.json`、版本不合法、`regions` 为空。
- 任一快照声明的地区缺 `regions/<r>.json` 或 `history/<r>.json` 文件。
- `save.json` 的 `latest_snapshot_id` 缺失、为空串，或不指向扫描到的任一有效快照。

扫描不校验被引用地区 JSON 的语义内容（这由后续 `load` 解析、校验或 `GameSessionManager` 的静态校验处理）。`.tmp` 等点开头目录不参与扫描。

---

## 四、内存会话与保存回写

运行时会话对象字段见 [06-session.md](./06-session.md)。与存档直接相关的流程如下（对应 `GameRuntime`）：

| 操作 | 锁 | 流程 |
| :--- | :--- | :--- |
| `create_save(load=false)` | 不取 `lifecycle_lock` | 建档并落初始快照，不激活会话 |
| `create_save(load=true)` | `lifecycle_lock` | 建档 → `load_from_snapshot` → 返回 `SessionSnapshot` |
| `load_save` | `lifecycle_lock` | `SaveStore::load` → `load_from_snapshot` → 返回骨架 |
| `save_active_session(label)` | **不取** `lifecycle_lock` | 见下 |
| `rename_save` | **不取** `lifecycle_lock` | `store.rename` → `session.sync_save_name`（活跃同名存档时同步 `save_name`） |
| `delete_save` | `lifecycle_lock` | `session.is_active_save` 为真则 `InvalidInput`；否则 `store.delete_save` |
| `delete_snapshot` | `lifecycle_lock` | `store.delete_snapshot`；**不通知会话**，即使删的是当前最新快照 |
| `close_session` | `lifecycle_lock` | `session.close()` 清空活跃会话并广播 `Closed`；**不保存** |

### 手动保存（`save_active_session`）

1. 调 `session.capture_state()`，必须存在活跃会话；若 `captured.save_id` 为 `None` 返回 `InvalidInput("当前存档已不存在，无法保存")`。复制发生在取磁盘写锁之前、也在 `lifecycle_lock` 之外。
2. `label`：去空白；空或未提供则为 `"手动保存"`。
3. `captured.into_draft(Manual, label)`，线程池 `store.append_snapshot(&target_id, draft)`。
4. 写盘成功后 `session.mark_saved(session_id, captured.state_rev, slot.id, slot.name, snapshot.id, saved.became_latest)`：
   - 若当前活跃会话的 `session_id` 或 `save_id` 已不是捕获时那个 → 返回 `None` → 响应 `GameRuntimeError::Conflict`（HTTP 409）。
   - 若 `became_latest && saved_rev >= active.saved_rev`：设置 `active.saved_rev = saved_rev`、`active.save_name = slot.name`、`active.latest_snapshot_id = snapshot.id`、`auto_save_elapsed_ms = 0`。
   - 返回 `SaveCommitInfo { state_rev: active.state_rev, saved_rev: active.saved_rev, dirty: active.is_dirty() }`；若 `became_latest` 为 false 则不推进版本但仍返回当前提交信息。
5. 构造 `SaveSessionOutcome { session_id, slot, snapshot, became_latest, state_rev, saved_rev, dirty }` 返回。

这套流程存在已知的跨层竞态：保存写盘完成后才发现会话已经切换，但磁盘快照已经写入；并且 `save_active_session` 与 `load_save`/`close_session` 不共用生命周期锁。详细改动方向见 [TODO.md](../../TODO.md#三存档与会话收口)。

### 自动保存

后台 2Hz 驱动直接持有 `SaveStore` 克隆，流程见 [06-session.md](./06-session.md#五自动存档会话内流程)。每 10 分钟非暂停运行触发一次；写入 `kind=auto`、`label="自动存档"`；只在 `became_latest` 且当前会话仍是捕获时那个时推进 `saved_rev` 并广播 `AutoSaved`；失败仅日志。

### 保存来源与命名默认值

| 来源 | `kind` | 默认 `label` | 触发 | 展示保留 |
| :--- | :--- | :--- | :--- | :--- |
| 初始建档 | `manual` | `初始建档` | 新建存档 | 永久保留，直到手动删除 |
| 手动保存 | `manual` | `手动保存` 或用户输入 | `/api/session/save` | 永久保留 |
| 自动存档 | `auto` | `自动存档` | 后台驱动每 600s 非暂停时长 | 最多 10 份自动存档，裁剪最旧，不删最新 |

---

## 五、历史桶的生成与归并

`HistoryTracker::on_tick` 每拍按 `world.metrics()` 的累计产/消数组做差，把增量加到 `pending_1m_*`；`ticks_since_sample += 1`。到 `120` 拍（1 分钟）时生成 `HistoryBucket { end_tick: unified_tick, produced, consumed }`，清空分钟累计并 `push_1m_bucket`：

1. 把该分钟桶推入 `buckets_1m`（容量 60，超出丢最旧）。
2. 把该分钟桶 merge 到 `pending_1h.bucket`，`pending_1h.count += 1`；满 60（1 小时）时取出作为 1 小时桶推入 `buckets_1h`（容量 24），再 merge 到 `pending_12h.bucket`，`pending_12h.count += 1`；满 12（12 小时）时推入 `buckets_12h`（容量 14）。
3. 每档只记录非零物品；`end_tick` 是该桶最后结算的统一拍号；未凑满上级桶的中间值随 `pending_1h`/`pending_12h`/`ticks_since_sample`/`pending_1m_*` 写入 `history/<region>.json`，读档后继续累计。

`RegionHistory` 的 `push_1m_bucket` 还用于测试中批量构造历史，验证 60×1m→24×1h→14×12h 的容量与聚合。

---

## 六、当前实现边界（与已确认规则的对照）

以下按代码事实列出，尚需在实现阶段收口，避免文档把临时行为当规则：

- **版本兼容**：HEAD 的 `validate_save_format_version` 接受 `1..=GAME_SAVE_FORMAT_VERSION`（当前 2），对版本 1 没有专门迁移逻辑；已确认的规则是“不兼容旧格式、旧资料直接显示损坏”。代码尚未按该规则收紧。
- **生命周期锁覆盖**：`save_active_session`、`rename_save`、读操作与自动存档不经 `lifecycle_lock`；`create_save(load=false)` 也不取。保存与切档/关闭可穿插，写完后才在 `mark_saved` 发现会话不符。已确认的方向是统一的保存/生命周期事务。
- **删除当前快照**：store 允许删除活跃存档的历史快照（含当前最新）；运行时只删文件，不改活跃会话的 `latest_snapshot_id` 或脏状态。已确认规则是游玩中可删任意历史快照、至少保留一份、删整个活跃存档禁止。
- **退出保存**：`close_session` 清空会话而不保存；已确认规则是退出必须保证当前状态先保存成功。
- **存储格式**：`latest_snapshot_id: Option<String>`、`latest_session_id`、`latest_state_rev` 与空字符串反序列化是 HEAD 当前字段。已确认存档必须至少有一条快照；是否继续显式保存最新指针，还是直接按时间戳顺序推导最新，尚未拍板（见本轮对 `latest_snapshot_id` 的讨论）。本文记录现状，不把兼容分支当成必须保留的设计。
- **读锁**：`SaveStore` 只有写锁；读操作可以在写快照/删快照的过程中进入，极端时序可能观察到中间的 `save.json` 与目录状态。`read_verified_slot` 的 fail-closed 会使这类瞬间表现为损坏。
- **多进程**：写锁是进程内 `std::sync::Mutex`，两个进程同时写同一 `saves_dir` 没有互斥。
- **`Playback` 的 paused 不影响 `Step`**：手动单步总会推进，即使处于暂停态；`auto_save_elapsed_ms` 只在背景驱动非暂停时累计。
- **初始化 / 恢复**：`load_from_snapshot` 对缺失地区自动补空地区，对缺失 `active_region` 自动落到已编译的首个地区；`active_zones` 非法则落到该地区首个基地。是否需要更严格拒绝，需要单独确认。
