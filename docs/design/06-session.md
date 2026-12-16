# 实时会话与 WebSocket 同步

实时游戏模式在同一份进程内同时维护四号谷地与武陵的完整物理解算，但每个地区拥有独立的 `SimWorld`；`GameSessionManager` 负责把这些世界、统一时钟、连接和定时自动存档组织起来。

代码：`crates/aic-game/src/session/{manager,projection,protocol}.rs`，HTTP/WS 暴露在 `crates/aic-server/src/routes/session.rs`。

---

## 一、会话状态结构

### `GameSessionManager`

| 字段 | 说明 |
| :--- | :--- |
| `host: Arc<Mutex<SessionHost>>` | 活跃会话、驱动启动标志、关闭标志、唯一连接句柄 |
| `save_store: SaveStore` | 后台自动存档使用（与运行时共享同一写锁） |
| `signals: broadcast::Sender<SessionSignal>` | 轻量事件广播，容量 128 |
| `wakeup: Arc<Notify>` | 唤醒/打断等待的驱动循环 |

`SessionHost`：`active: Option<ActiveSession>`、`driver_started: bool`、`shutdown: bool`、`active_ws: Option<(u64, oneshot::Sender<()>)>`。连接代次由 `WS_CONN_SEQ` 递增；新连接注册时替换旧连接并触发旧连接的关闭信号。

### `ActiveSession`

- 身份：`session_id`（`sess-<unix_ms>-<seq>`）、`save_id`、`save_name`、最近保存/加载的快照 ID `latest_snapshot_id`。
- 版本：`state_rev`、`saved_rev`、`layout_rev`（当前恒为 1，尚无游戏内布局编辑）。
- 播放：`paused`、`speed`（`1/2/4`）、`unified_tick`、`last_region`。
- 地区：`regions: BTreeMap<RegionId, RegionRuntime>`。每个 `RegionRuntime` 保存 `last_zone`、`ordered_zones`、`bases`、`validations`、`world: SimWorld`、`history: HistoryTracker`。
- 计时：`auto_save_elapsed_ms`（仅在非暂停推进时累加）。

`is_dirty = state_rev > saved_rev || save_id.is_none()`。`state_rev` 在每次 `step_all_regions_once` 和 `adjust_warehouse` 时 `+1`；会话刚加载时为 0。

### `CapturedSessionState`

`capture_state()` 在会话短锁内复制一份完整且不可变的副本：`session_id`、`state_rev`、`save_id`、`save_name`、`tick`、`active_region`、`active_zones`、各地区 `RegionSave`（`world.capture_save(bases)`）与 `RegionHistory`。调用方离线写盘时不再持有会话锁。`into_draft(kind,label)` 把它转为 `SnapshotDraft`。

---

## 二、从存档启动会话

`GameRuntime::load_save(save_id, snapshot_id?, paused)` 在生命周期锁下：

1. `SaveStore::load` 读取目标快照的槽位元信息、全部地区 `RegionSave` 与历史。
2. `GameSessionManager::load_from_snapshot(loaded, start_paused)`（运行在阻塞线程池）：
   - 补齐当前目录中所有地区（缺失地区用 `RegionSave::new_blank_region(region)` 和空历史）。
   - 对每个地区 `validate()`；有校验错误时整个加载失败；每个地区的 `ordered_zones` 取校验报告的 `zone` 顺序，必须非空。
   - `region_save.into_world(SimOptions { stop_on_blackout: false, ..Default::default() })`：严格电网（不终止会话）、默认种子 42、默认满仓策略。
   - 恢复每个地区的历史采样器：`HistoryTracker::new(history, &world)`。
   - `last_zone` 取快照 `active_zones[region]`（若仍在有序基地中），否则取第一个有序基地；`last_region` 取快照 `active_region`（若存在），否则取编译地区第一个。
   - `unified_tick = snapshot.tick`；`state_rev = saved_rev = 0`、`dirty = false`、`layout_rev = 1`、`speed = 1`、`paused = start_paused`。
   - 生成新的 `session_id`，替换 `host.active`；如果驱动尚未启动则启动，并 `wakeup.notify_one()`；广播 `SessionSignal::SnapshotChanged { session_id, layout_rev: 1, session_replaced: true }`。
3. 返回 `SessionSnapshot`（静态骨架）。

`create_save` 的初始建档不是一次“加载最新快照再覆盖”：`GameRuntime::create_save` 在生命周期锁下生成包含地区初始空白/蓝图基地的 `SnapshotDraft` → `store.create_save`；若 `load=true` 再以同一 `load_from_snapshot` 进入会话。

新建存档的初始快照字段：`session_id = None`、`state_rev = 0`、`kind = manual`、`label = "初始建档"`、`active_region` 取请求值、`active_zones` 取各地区默认基地（取 `save.ordered_bases()` 第一个，失败时退回 `region_def.bases[0].zone`）、`tick = 0`、`histories` 默认空。`Blank` 种子由 `RegionSave::new_blank_region` 生成（每座基地居中放一台对应的协议核心/次级核心）；`Blueprint` 种子通过 `BlueprintCache::load_region_seed`（见 [04-blueprint.md](./04-blueprint.md)）。

---

## 三、时钟、驱动与推进

- 每拍 0.5 秒（2Hz）。驱动循环由 `ensure_driver_started` 懒启动，在 `tokio::spawn` 中周期运行：
  - 无活跃会话或已暂停：清除计时，等待 `wakeup.notified()`；
  - 未暂停：等待 `tick_interval_for_speed(speed)`（1×=500ms，2×=250ms，4×=125ms），被 `wakeup` 打断则重算；
  - 到点后持 `host` 锁，对每个地区调用 `world.step()`；会话统一拍号 `unified_tick += 1`；每个地区独立 `history.on_tick(&world, unified_tick)`；`state_rev += 1`；累加 `auto_save_elapsed_ms += interval_ms`；
  - 到 600000ms 且 `save_id` 存在时，重置计时并复制 `CapturedSessionState`，随后在线程池 `append_snapshot`；
  - 释放锁后广播 `SessionSignal::Tick { tick }`。
- `step_ticks(ticks)`：校验 `1..=1200`，持锁对全部地区循环 `step_all_regions_once`，广播 `Tick`。手动步进不受暂停状态限制，也不累加自动存档计时。
- `set_playback(paused?, speed?)`：校验倍速仅 `1/2/4`；更新后唤醒驱动并广播 `Tick`。
- 暂停时若需要推进，只能用 `step_ticks`；恢复后驱动继续。
- 各地区 `SimWorld.tick` 保持自身恢复后的物理拍号，并随 `step()` 独立递增；`unified_tick` 只由会话统一维护并写入快照，用作历史桶 `end_tick` 和前端世界时钟。

### 停止与销毁

- `close()`（仅运行时调用）：`host.active = None`，唤醒驱动，广播 `SessionSignal::Closed`。驱动继续驻留等待。
- `Drop`：置 `shutdown = true` 并唤醒驱动退出。服务端 `AppState` 销毁时随进程结束。

---

## 四、实时投影与协议

### 下行消息 `ServerMessage`（JSON，`type` 标签）

| `type` | 字段与含义 |
| :--- | :--- |
| `idle` | 当前无活跃会话 |
| `snapshot` | 扁平展开的 `SessionSnapshot`：`session_id`、`save_id?`、`save_name`、`latest_snapshot_id?`、`dirty`、`state_rev`、`saved_rev`、`layout_rev`、`default_region`、`default_zone`、`paused`、`speed`、`tick`、`world_secs`、`regions: Map<RegionId, SessionRegionSnapshot>` |
| `frame` | 扁平展开的 `SimFrame`（见下） |
| `ack` | `{ req_id?, ok, error?, layout_rev? }`，响应带 `req_id` 的上行命令 |
| `auto_saved` | `{ save_id, snapshot_id, tick, saved_rev, dirty }`，自动存档完成 |
| `pong` | 心跳响应 |

`SessionSnapshot.regions[*]` 含：`region`、`region_name`、`default_zone`（该地区记录的默认基地）、`ordered_zones`、`bases: Map<zone, BaseFactory>`、`validations: Vec<ValidationReport>`。它只发送静态布局，不包含运行态。

### `SimFrame`（每拍 / 操作后的动态帧）

- 会话头：`session_id`、`tick`（统一拍号）、`world_secs`、`layout_rev`、`state_rev`、`saved_rev`、`dirty`、`paused`、`speed`。
- 订阅视角：`region`、`zone`；当前地区的 `power_generation_w`、`power_demand_w`、`power_outage`、`warehouse`（非零库存表）、`warehouse_cap`。
- 当前订阅基地的 `cell_items`：每个非空物流格 `{ channel, x, y, item_id, cooldown }`；`device_statuses`：`{ pos, kind, status }`；`status ∈ working/idle/blocked/unpowered/disabled/passive`。
- 若订阅带 `inspect = Some([x,y])` 且找到设备，附带 `inspected_device: DeviceRuntimeDetail`：`region/zone/pos/kind/status/activated/activation_remaining_ticks/inputs/outputs/activation/channels`；通道为 `{ recipe, remaining_ticks, total_ticks, blocked }`，槽为 `{ item, count }`（输入/输出按 `item.index()` 排序）。

`project_frame` 只读取当前订阅地区及当前基地；切区/切基地只是改变 `ViewSubscription`，不改物理世界。

### 上行 `ClientMessage`

| `type` | 字段 | 行为 |
| :--- | :--- | :--- |
| `subscribe` | `req_id?`、`region`、`zone?`、`inspect?` | 校验地区/基地并设置提交给该连接的视角；回 `ack`，随后发一帧对应视角 |
| `playback` | `req_id?`、`paused?`、`speed?` | 设置全局暂停与倍率；回 `ack`（`layout_rev`） |
| `step` | `req_id?`、`ticks?`（默认 1，`1..=1200`） | 在阻塞线程池同步步进；回 `ack` |
| `adjust_warehouse` | `req_id?`、`region?`、`item`、`set?`、`delta?` | `set` 与 `delta` 二选一（必须提供其一）；按地区上限夹取后修改共享总仓；`state_rev +=1`，回 `ack` |
| `ping` | — | 回 `pong` |

`GameRuntime` 的 HTTP 接口另提供建档、读档、保存、删档、删快照、重命名，见 [07-saves.md](./07-saves.md) 与 [08-server.md](./08-server.md)。

### 单连接与检查点

- `/api/session/ws` 升级后调用 `register_ws_connection` 分配递增 `conn_id` 并取代旧连接；旧连接收到 WebSocket 关闭码 `4001`（reason=`superseded`）后前端进入 `superseded` 状态并停止自动重连。
- 连接维护本地 `view: Option<ViewSubscription>` 与 `sent_checkpoint: Option<(session_id, layout_rev)>`。初始推送 `push_initial_state`：若无会话发 `Idle`，否则发 `Snapshot` + 当前视角 `Frame`。
- 服务端 `signals` 广播：`Tick { tick }` → 当前连接按 `view` 投影 `Frame`；`SnapshotChanged` → 重设视角并重发 `Snapshot+Frame`；`AutoSaved` → 发 `auto_saved`；`Closed` → 发 `idle`。
- 如果订阅者处理滞后（`broadcast::error::RecvError::Lagged`），服务端按 `(session_id, layout_rev)` 检查点补发：会话变了或视角为空则重置到新会话默认视角并重发 `Snapshot+Frame`；同会话同布局则只重发当前 `Frame`。

---

## 五、自动存档（会话内流程）

当前实现在 `run_tick_driver` 中直接使用 `SaveStore` 克隆（它不是生命周期锁保护的保存路径）：

1. 非暂停运行累计 `auto_save_elapsed_ms` 到 `600_000` ms 且有 `save_id` 时，把它清零，并在持 `host` 锁期间复制 `ActiveSession::capture_state()`。
2. 线程池调用 `save_store.append_snapshot(save_id, draft)`；`kind = auto`、`label = "自动存档"`。
3. 若写入结果的 `became_latest = false`（同会话版本更旧）则不回写。
4. 成功后持 `host` 锁核对 `session_id`、`save_id`；若仍匹配且 `captured_state_rev >= active.saved_rev`，把 `saved_rev` 推进到该版本、`latest_snapshot_id` 设为新快照 ID，并以最新 `active.is_dirty()` 作为 `dirty`；随后广播 `SessionSignal::AutoSaved { save_id, snapshot_id, tick, saved_rev, dirty }`。
5. 任何 `SaveStore` 错误只 `tracing::warn!`，不向连接发送失败消息，也不阻止驱动继续。

手动保存走 `GameRuntime::save_active_session`：它与自动存档共用 `append_snapshot`，但会额外使用返回的 `session_id` 校验和 `mark_saved` 回写；若保存已切换/关闭，手动响应为 `Conflict`（HTTP 409），自动路径则静默丢弃回写。当前实现中 `save_active_session` **没有**获取 `lifecycle_lock`（详见 [07-saves.md](./07-saves.md) 的“当前实现边界”）。

---

## 六、历史采样与运行统计

- 每个地区 `RegionRuntime.history: HistoryTracker` 在每拍 `step_all_regions_once` 后调用 `history.on_tick(&world, unified_tick)`；它按 `ItemId::ALL` 对世界统计从上次基线到当前的 `produced`/`consumed` 增量累加到当前 1 分钟桶的日内累计器。
- 满 120 拍（1 分钟）时生成一个 `HistoryBucket { end_tick, produced, consumed }`，进入三档环形队列并向上归并；具体规律见 [07-saves.md](./07-saves.md) 的历史部分。
- 内存中的历史随 `capture_state` 进入快照；不写入前端帧的每拍数据（除非保存/历史接口）。

---

## 七、授权与并发要点

- HTTP `POST /api/session/save` 只提交 `label`，会话身份由服务器当前活跃会话决定；前端回写时核对响应 `session_id` 是否仍为当前会话，避免迟到响应污染切档后的页面。
- `GameRuntime` 用 `tokio::sync::Mutex<()>` 包住建档并加载、读档、删档、删快照、关闭会话；`GameSessionManager` 的 `host` 锁保护单拍与视图。
- 生命周期锁与 `host` 锁是两把不同的锁：保存流程先在释放 `host` 锁后写盘，再短暂取 `host` 锁回写；磁盘 IO 不在 `host` 锁内。当前手动保存没有拿生命周期锁，自动保存直接绕过它，这些是已知的待收口点（见 [TODO.md](../../TODO.md) 第三部分）。
