# 本地多存档、提交与历史

本文对应 `crates/aic-game/src/saves/`、`history.rs` 与 `runtime.rs`。说明磁盘上保存什么、保存/读档/删除怎么做；游戏玩法视角见 [../game/10-saved-state.md](../game/10-saved-state.md)。

---

## 一、目录结构与叫法

根目录由 `GameRuntime::new(saves_dir)` 指定：

```text
<saves_dir>/
└── save_<unix_ms>_<seq>/                 # 存档槽：归类与展示名
    ├── save.json                         # 槽位元信息
    └── snapshots/
        ├── <unix_ms>_<seq>_manual.json   # 一份完整存档（一个原子单位）
        └── <unix_ms>_<seq>_auto.json
```

- 存档槽（`save_id`，`save_<unix_ms>_<进程内递增序号>`）只是归类与显示名容器；一份时间线记录是 `snapshots/` 下的单个 JSON 文件。
- **一份快照就是一个文件**：`meta`（元信息与地区摘要）、`regions`（各地区 `RegionSave`）、`histories`（各地区 `RegionHistory`）、`favorite_items`（当前存档收藏的物品）都在同一个文档内。没有跨文件引用，不会出现“元信息已写入、地区文件只写了一半”的中间状态。
- 文件内层结构是 `{ "meta": SnapshotMeta, "regions": {...}, "histories": {...}, "favorite_items": [...] }`。
- `snapshot_id` 为 `<unix_ms>_<进程内递增序号>_<manual|auto>`；`label` 是玩家可见备注，与 ID 分开。
- 前端的 `tick` / `world_secs` 属于每份快照，不放在槽位上；`created_at_ms` 是现实时间戳，两者无关。
- 所有 JSON 经 `aic_sim::atomic_write_string` 写入：同目录隐藏临时文件 → `sync_all` → 原子重命名。

---

## 二、磁盘字段

当前 `GAME_SAVE_FORMAT_VERSION = 5`，`version` 在槽位与快照中都是必填字段，缺失或不是当前版本即按损坏处理。

### 1. 槽位 `save.json` → `SaveSlotMeta`

| 字段 | 类型 | 含义 |
| :--- | :--- | :--- |
| `version` | `u32` | 存档格式版本，当前 5 |
| `id` | `String` | 存档槽标识，与目录名一致 |
| `name` | `String` | 玩家可读的存档槽名称 |
| `created_at_ms` | `u64` | 建档时间 |
| `updated_at_ms` | `u64` | 建档或改名写入的时间；列表读取时再与最新快照的 `created_at_ms` 取最大值 |

追加快照不改 `save.json`。最新一份与自动裁剪顺序由快照内单调递增的提交序号 `seq` 决定，不依赖系统墙钟。

### 2. 快照 `*.json` 内嵌 `SnapshotMeta`

| 字段 | 类型 | 含义 |
| :--- | :--- | :--- |
| `version` | `u32` | 当前 5 |
| `id` | `String` | 快照标识，与文件名主体一致 |
| `seq` | `u64` | 槽内单调递增提交序号（从 1 开始），用于最新选择、排序与自动裁剪 |
| `kind` | `manual` / `auto` | 手动保存或自动存档（初始建档是 `manual`） |
| `label` | `Option<String>` | 备注名称，默认按来源填 |
| `created_at_ms` | `u64` | 保存时间 |
| `tick` | `u64` | 全游戏统一游戏拍号（0.5s/拍） |
| `world_secs` | `u64` | `tick / 2` 折算的游戏持续时间（秒） |
| `active_region` | `RegionId` | 保存时查看的地区（读档后的默认地区） |
| `active_zones` | `Map<RegionId,String>` | 各地区最近查看的基地 `zone` |
| `regions` | `Map<RegionId, SnapshotRegionSummary>` | 每地区概况；与 `regions` 的键集合相同 |

### 3. 地区存档与统计历史

- `regions` 映射的值是 `aic_sim::RegionSave`：地区、共享总仓库存、各基地工厂布局、可选 `WorldSnapshot` 运行态。正常保存时 `runtime` 是完整运行态。
- `histories` 映射的值是 `aic_game::RegionHistory`：`buckets_1m`（60）、`buckets_1h`（24）、`buckets_12h`（14）、`pending_1h`、`pending_12h`、`ticks_since_sample`、`pending_1m_*`。每个 `HistoryBucket` 存 `end_tick` 与只含非零项的 `produced` / `consumed`。
- `favorite_items` 是当前存档的 `BTreeSet<ItemId>`：通过生产报表行首星标即可收藏/取消，随每次快照写入；没有该字段的旧快照按空集合读取，回档到某份快照会恢复那份快照的收藏。
- `HistoryTracker` 随保存保留半桶累计，任意拍存读档后分钟相位与历史不丢。详见 [../game/10-saved-state.md](../game/10-saved-state.md)。
- 一份快照是整游的：全部地区各自完整的 `RegionSave` 与 `RegionHistory`。不含剪贴板、纯界面选择、相机或连接状态。

---

## 三、SaveStore 的操作

`SaveStore` 只持有 `dir: PathBuf`，内部没有读写锁。所有生产调用都由 [06-session.md](./06-session.md) 的单所有者任务串行发起；`SaveStore` 自己的方法不会互相竞争，也可以被测试单独同步调用。

### 1. `create_save(name, draft) → LoadedSnapshot`

1. 校验名称 `trim` 非空、草稿至少包含一个地区且地区与历史清单一致；生成 `save_id` 与 `now`。
2. 在临时目录中写入 `save.json` 与首份单文件快照。
3. 将临时目录整体匿名重命名为 `<save_id>/`；失败则清理临时目录。
4. 首份快照为 `kind=manual`、`label="初始建档"`、`tick=0`，各地区使用默认基地与空历史。

初始地区由 `GameRuntime::create_save` 生成：`Blank` 使用 `RegionSave::new_blank_region`；`Blueprint` 使用 `BlueprintCache::load_region_seed`（见 [04-blueprint.md](./04-blueprint.md)）。

### 2. `append_snapshot(save_id, draft) → LoadedSnapshot`

1. 要求存档目录与 `save.json` 存在（已删存档不会复活目录），校验 `save.json` 版本。
2. 构造完整快照文档，用一个 `atomic_write_string` 写入 `snapshots/<snapshot_id>.json`。**成功返回即提交成功**；不修改 `save.json`，没有第二段写入。
3. 若 `kind=auto`，扫描所有快照，保留最新 `AUTO_SAVE_MAX_COUNT = 10` 份自动快照，删除更旧的自动快照；手动快照不受影响。裁剪失败只记录警告，不回滚已成功提交的快照。
4. 返回 `LoadedSnapshot { slot, snapshot, regions, histories, favorite_items }`；其中的 `slot.updated_at_ms` 按最新快照时间调整，但磁盘上的 `save.json` 不变。

写盘期间状态所有者不推进 tick、不处理其他命令。不会发生“写完了才发现会话已经换了”的回写。

### 3. `rename(save_id, new_name) → SaveSlotMeta`

读取并校验 `save.json`、把名称 `trim` 后写回，同时更新 `updated_at_ms`。若该存档活跃，运行时同步更新内存中的 `save_name`。

### 4. `delete_save(save_id)`

确认目录存在后，把整个槽位目录原子重命名为隐藏的 `.trash-<save_id>-<seq>`；随后尽力删除回收目录。逻辑上删除立即生效，清理失败只留下列表不可见的垃圾。运行时会禁止删除当前活跃存档。

### 5. `delete_snapshot(save_id, snapshot_id)`

1. 严格读取整个槽位（全部快照必须可解析）。
2. 若快照总数 `<= 1` 返回 `InvalidInput`。
3. 直接删除目标快照文件。没有最新指针要改；删除最新后，剩余快照中时间最大的一份自然成为最新。

活跃会话不随删除历史快照关闭。

### 6. 读路径与校验

- `list()`：扫描 `saves_dir` 的直接子目录，跳过非目录、`.` 开头或非法 ID 的目录。每个目录都完整解析并校验；单个槽位出错时仍列入 `GameSaveSummary { valid: false, error, latest: None, ... }`，不影响其他存档。按 `updated_at_ms` 倒序、`id` 升序。
- `get_detail(save_id)`：返回槽位信息与全部快照元信息；不返回地区数据。
- `load(save_id, snapshot_id?)`：未指定时取按时间排序的第一份；指定时取该 ID。返回 `LoadedSnapshot`，包含完整 `regions`、`histories` 与 `favorite_items`。
- 扫描 `snapshots/` 时只接受 `<合法 snapshot_id>.json` 普通文件；其他非隐藏文件（包括旧版快照目录）会作为不支持格式报错。
- **整档 fail-closed**：下列任一条件都使整个槽位不可用，不返回部分数据：
  - `save.json` 缺失、JSON 损坏、版本不是 5，或 `id` 与目录名不一致；
  - `snapshots/` 为空，或任一快照 JSON 损坏；
  - 快照的 `version` 不是 5、`id` 与文件名不一致、`seq` 为 0 或槽内重复、`regions` 为空或缺少当前地区、存在静态阻塞布局错误；
  - `regions` / `histories` 的键集合与 `meta.regions` 不一致，或 `active_region` 不在地区清单中；
  - 任一 `RegionSave.version` 不是 `SAVE_FORMAT_VERSION`、`region` 与键不一致，或任一 `RegionHistory.version` 不是 `HISTORY_FORMAT_VERSION`。
- 快照解析时用实际 `regions` 重新计算地区摘要，不信任可能过期的摘要值。列表/详情也走同一份严格扫描，**不会再把内容已损坏的槽位显示为 `valid: true`**。
- 地区不能缺失或自动补空白：`GameRuntime` 激活会话时要求当前 `CATALOG.regions()` 全部存在，`active_zones` 必须指向该地区真实基地；否则整个加载失败。
- 旧版本不兼容，没有隐式迁移。

### 7. 排序

按槽内提交序号 `seq` 倒序（不再依赖墙钟 `created_at_ms`，防止时钟回拨误删新进度）；没有其他“最新”记录。

---

## 四、与会话的衔接

`GameRuntime` 是一个命令句柄；`GameActor` 任务独占 `SaveStore`、活跃会话、当前视角、当前连接与计时截止时间。所有读写操作、tick 与自动存档都在同一个 `mpsc` 队列里按到达顺序执行，不再有生命周期互斥锁、`tick_paused` 或 `SaveStore` 的读写锁。

| 操作 | 流程 |
| :--- | :--- |
| `create_save(load=false)` | 生成初始地区草稿 → `SaveStore::create_save`，不激活会话 |
| `create_save(load=true)` | 若有活跃会话先追加“切换前保存” → 建档 → 在阻塞线程池编译恢复 → 激活并广播新会话 |
| `load_save`（同存档且无 `snapshot_id`） | 幂等：直接返回当前会话骨架，不保存、不重载、不改暂停状态 |
| `load_save`（其它存档或显式快照） | 先追加“切换前保存” → `SaveStore::load` → 编译恢复并激活；保存或加载失败时原会话保持 |
| `save_active_session(label)` | 捕获当前状态 → `append_snapshot(kind=manual)` → 返回 `session_id/slot/snapshot` |
| `rename_save` | `store.rename` → 同步活跃会话的 `save_name` |
| `delete_save` | 若为活跃存档返回 `InvalidInput`，否则把槽位移入隐藏回收目录 |
| `delete_snapshot` | 删除目标文件；不改活跃会话 |
| `close_session` | 若有活跃会话先追加“退出前保存”，成功后清空并发送 `idle`；失败留在会话 |
| 自动存档 | 状态所有者自己的计时截止时间到点后追加 `kind=auto` 快照；见 [06-session.md](./06-session.md#五自动存档) |

保存来源与默认标签：

| 来源 | `kind` | 默认 `label` | 触发 |
| :--- | :--- | :--- | :--- |
| 初始建档 | `manual` | `初始建档` | 新建存档 |
| 手动保存 | `manual` | `手动保存` 或用户输入 | `/api/session/save` |
| 切档前保存 | `manual` | `切换前保存` | 从当前会话加载另一份存档或显式历史快照前 |
| 退出前保存 | `manual` | `退出前保存` | `/api/session/close`、应用退出 |
| 自动存档 | `auto` | `自动存档` | 会话存活期间每 600s 真实时间（暂停也计时） |

列表、详情与读档也通过同一命令队列；它们可能排在一次保存后面等待，但不会互相改写状态，也不返回冲突错误。`SessionSnapshot` / `SimFrame` / `SaveSessionResponse` 只携带会话身份、当前状态与新存档元信息。

---

## 五、历史桶的生成与归并

`HistoryTracker::on_tick` 每拍按 `world.metrics()` 的累计产/消数组做差，把增量加到 `pending_1m_*`；`ticks_since_sample += 1`。到 `120` 拍（1 分钟）时生成 `HistoryBucket { end_tick: unified_tick, produced, consumed }`，清空分钟累计并 `push_1m_bucket`：

1. 把该分钟桶推入 `buckets_1m`（容量 60，超出丢最旧）。
2. 把该分钟桶 merge 到 `pending_1h.bucket`，`pending_1h.count += 1`；满 60（1 小时）时作为 1 小时桶推入 `buckets_1h`（容量 24），再 merge 到 `pending_12h.bucket`，`pending_12h.count += 1`；满 12（12 小时）时推入 `buckets_12h`（容量 14）。
3. 每档只记录非零物品；`end_tick` 是该桶最后结算的统一拍号；未凑满上级桶的中间值随快照的 `histories` 一起保存，读档后继续累计。

`RegionHistory::push_1m_bucket` 也用于测试中批量构造历史，验证 60×1m → 24×1h → 14×12h 的容量与聚合。
