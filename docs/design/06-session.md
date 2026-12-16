# 实时会话与 WebSocket 同步

实时游戏模式在同一份进程内同时维护四号谷地与武陵的完整物理解算，但每个地区拥有独立的 `SimWorld`；`GameSessionManager` 负责把这些世界、统一时钟、连接与自动存档计时组织起来。

代码：`crates/aic-game/src/session/{manager,projection,protocol}.rs`，HTTP/WS 暴露在 `crates/aic-server/src/routes/session.rs`。

---

## 一、会话状态结构

### `GameSessionManager`

| 字段 | 说明 |
| :--- | :--- |
| `host: Arc<Mutex<SessionHost>>` | 活跃会话、驱动启动标志、关闭标志、唯一连接句柄 |
| `save_store: SaveStore` | 自动存档计时器落盘使用 |
| `signals: broadcast::Sender<SessionSignal>` | 轻量事件广播，容量 128 |
| `wakeup: Arc<Notify>` | 唤醒/打断 tick 驱动与写入后恢复推进 |
| `lifecycle_lock: Arc<tokio::sync::Mutex<()>>` | 串行化存档生命周期事务的异步互斥锁，后来者排队等待 |
| `tick_paused: Arc<AtomicBool>` | 生命周期事务进行期间暂停 tick 驱动推进 |

并发控制分为三层：

- 生命周期互斥：手动保存、读档、创建、删除、重命名、删除快照、关闭会话，以及手动 `step` 与调节总仓，通过可等待的 `lifecycle_lock` 串行执行；后来者等待前一个事务完成，不返回冲突错误。
- tick 暂停：持有生命周期事务期间 `tick_paused` 为真，tick 驱动暂停推进；释放时清零并 `wakeup.notify_one()` 恢复。
- 磁盘读写锁：`SaveStore` 内部以 `RwLock<()>` 允许列表、详情等只读任务并行，写盘独占；读取方在写盘进行时等待锁而不失败。列表与详情不进入生命周期事务。
- 自动存档：只尝试立即占用生命周期事务，已有事务时跳过本轮，不排队。

`SessionHost`：`active: Option<ActiveSession>`、`driver_started: bool`、`shutdown: bool`、`active_ws: Option<(u64, oneshot::Sender<()>)>`。连接代次由 `WS_CONN_SEQ` 递增；新连接注册时替换旧连接并触发旧连接的关闭信号。

### `ActiveSession`

- 身份：`session_id`（`sess-<unix_ms>-<seq>`）、`save_id`、`save_name`。
- 版本与播放：`layout_rev`（当前恒为 1）、`paused`、`speed`（`1/2/4`）、`unified_tick`、`last_region`。
- 地区：`regions: BTreeMap<RegionId, RegionRuntime>`。每个 `RegionRuntime` 保存 `last_zone`、`ordered_zones`、`bases`、`validations`、`world: SimWorld`、`history: HistoryTracker`。

最新一份存档直接按槽位内保存时间取；会话只保存身份、播放与地区运行态。

### `CapturedSessionState`

`capture_state()` 在会话短锁内复制一份完整且不可变的副本：`session_id`、`save_id`、`save_name`、`tick`、`active_region`、`active_zones`、各地区 `RegionSave`（`world.capture_save(bases)`）与 `RegionHistory`。`into_draft(kind, label)` 把它转为 `SnapshotDraft`。调用方离线写盘时已释放会话锁，仅持有生命周期事务；此时列表/详情读取仍可并行。

---

## 二、从存档启动与切档

`GameRuntime::load_save(save_id, snapshot_id?, paused)`：

1. 进入存档生命周期事务（已有事务时排队等待）。
2. 先确定目标（`snapshot_id` 为空时取该槽位按时间最新的那一份）；这样随后产生的“切换前保存”不会把本次目标改掉。
3. 如果当前有活跃会话，先在同一个生命周期事务内保存一份 `label = "切换前保存"` 的快照；保存失败则留在原会话，不加载。
4. `SaveStore::load` 读取目标快照，`GameSessionManager::load_from_snapshot` 在阻塞线程池中编译恢复：
   - 补齐当前目录中所有地区（缺失地区用 `RegionSave::new_blank_region(region)` 和空历史）；
   - 对每个地区 `validate()`；有校验错误时整个加载失败；
   - `RegionSave::into_world` 使用 `stop_on_blackout: false`、默认随机种子 42；
   - 恢复每个地区的历史采样器；
   - `unified_tick = snapshot.tick`；`layout_rev = 1`、`speed = 1`、`paused = start_paused`；
   - 生成新的 `session_id`，替换 `host.active`，确保 tick 驱动已启动，启动本会话的真实时间自动存档计时器并广播 `SnapshotChanged`。
5. 返回 `SessionSnapshot`（静态骨架）。

`create_save` 在进入生命周期事务后生成全部地区的初始空白/蓝图蓝图数据与 `SnapshotDraft` → `store.create_save`；若 `load=true` 且已有活跃会话，会先保存当前会话，再加载新存档。初始快照：`kind = manual`、`label = "初始建档"`、`active_region` 取请求值、`active_zones` 取各地区默认基地、`tick = 0`、`histories` 默认空。`Blank` 种子由 `RegionSave::new_blank_region` 生成；`Blueprint` 种子通过 `BlueprintCache::load_region_seed`（见 [04-blueprint.md](./04-blueprint.md)）。

退出与切档共用“保存优先”的顺序：`close_session` 也先进入生命周期事务、保存一份 `label = "退出前保存"` 的快照，成功后才清空活跃会话；保存失败就留在会话内。没有活跃会话时关闭是空操作。

---

## 三、时钟、驱动与推进

- 每拍 0.5 秒（2Hz）。驱动循环由 `ensure_driver_started` 懒启动，在 `tokio::spawn` 中周期运行：
  - 无活跃会话、已暂停或 `tick_paused` 为真：等待 `wakeup.notified()`；
  - 未暂停：等待 `tick_interval_for_speed(speed)`（1×=500ms，2×=250ms，4×=125ms），被 `wakeup` 打断则重算；
  - 到点后持 `host` 锁，对每个地区调用 `world.step()`；会话统一拍号 `unified_tick += 1`；每个地区独立 `history.on_tick(&world, unified_tick)`；
  - 释放锁后广播 `SessionSignal::Tick { tick }`。
- `step_ticks(ticks)`：校验 `1..=1200`，进入生命周期事务后对全部地区循环 `step_all_regions_once`，广播 `Tick`。手动步进不受暂停状态限制。
- `set_playback(paused?, speed?)`：校验倍速仅 `1/2/4`；更新后唤醒驱动并广播 `Tick`。
- 暂停时若需要推进，只能用 `step_ticks`；恢复后驱动继续。
- 各地区 `SimWorld.tick` 保持自身恢复后的物理拍号，并随 `step()` 独立递增；`unified_tick` 只由会话统一维护并写入快照，用作历史桶 `end_tick` 和前端世界时钟。它与存档的 Unix 时间戳不是同一个概念。

### 停止与销毁

- `close()`：清空 `host.active`，唤醒驱动，广播 `SessionSignal::Closed`。驱动继续驻留等待。
- `Drop`：置 `shutdown = true` 并唤醒驱动退出。服务端 `AppState` 销毁时随进程结束。

---

## 四、实时投影与协议

### 下行消息 `ServerMessage`（JSON，`type` 标签）

| `type` | 字段与含义 |
| :--- | :--- |
| `idle` | 当前无活跃会话 |
| `snapshot` | 扁平展开的 `SessionSnapshot`：`session_id`、`save_id?`、`save_name`、`layout_rev`、`default_region`、`default_zone`、`paused`、`speed`、`tick`、`world_secs`、`regions: Map<RegionId, SessionRegionSnapshot>` |
| `frame` | 扁平展开的 `SimFrame`（见下） |
| `ack` | `{ req_id?, ok, error?, layout_rev? }`，响应带 `req_id` 的上行命令 |
| `auto_saved` | `{ save_id, snapshot_id, tick }`，自动存档完成 |
| `pong` | 心跳响应 |

`SessionSnapshot.regions[*]` 含：`region`、`region_name`、`default_zone`（该地区记录的默认基地）、`ordered_zones`、`bases: Map<zone, BaseFactory>`、`validations: Vec<ValidationReport>`。它只发送静态布局，不包含运行态。

### `SimFrame`（每拍 / 操作后的动态帧）

- 会话头：`session_id`、`tick`（统一拍号）、`world_secs`、`layout_rev`、`paused`、`speed`。
- 订阅视角：`region`、`zone`；当前地区的 `power_generation_w`、`power_demand_w`、`power_outage`、`warehouse`（非零库存表）、`warehouse_cap`。
- 当前订阅基地的 `cell_items`：每个非空物流格 `{ channel, x, y, item_id, cooldown }`；`device_statuses`：`{ pos, kind, status }`；`status ∈ working/idle/blocked/unpowered/disabled/passive`。
- 若订阅带 `inspect = Some([x,y])` 且找到设备，附带 `inspected_device: DeviceRuntimeDetail`：`region/zone/pos/kind/status/activated/inputs/outputs/channels`；通道为 `{ recipe, remaining_ticks, total_ticks, blocked }`，槽为 `{ item, count }`（输入/输出按 `item.index()` 排序）。激活槽位不随帧下发库存件数或剩余拍数，对外只表达 6~30/min 的速度。

`project_frame` 只读取当前订阅地区及当前基地；切区/切基地只是改变 `ViewSubscription`，不改物理世界。

### 上行 `ClientMessage`

| `type` | 字段 | 行为 |
| :--- | :--- | :--- |
| `subscribe` | `req_id?`、`region`、`zone?`、`inspect?` | 校验地区/基地并设置提交给该连接的视角；回 `ack`，随后发一帧对应视角 |
| `playback` | `req_id?`、`paused?`、`speed?` | 设置全局暂停与倍率；回 `ack`（`layout_rev`） |
| `step` | `req_id?`、`ticks?`（默认 1，`1..=1200`） | 进入生命周期事务后同步步进；回 `ack` |
| `adjust_warehouse` | `req_id?`、`region?`、`item`、`set?`、`delta?` | `set` 与 `delta` 二选一；按地区上限夹取后修改共享总仓；回 `ack` |
| `ping` | — | 回 `pong` |

### 单连接与检查点

- `/api/session/ws` 升级后调用 `register_ws_connection` 分配递增 `conn_id` 并取代旧连接；旧连接收到 WebSocket 关闭码 `4001`（reason=`superseded`）后前端进入 `superseded` 状态并停止自动重连。
- 连接维护本地 `view: Option<ViewSubscription>` 与 `sent_checkpoint: Option<(session_id, layout_rev)>`。初始推送 `push_initial_state`：若无会话发 `Idle`，否则发 `Snapshot` + 当前视角 `Frame`。
- 服务端 `signals` 广播：`Tick { tick }` → 当前连接按 `view` 投影 `Frame`；`SnapshotChanged` → 重设视角并重发 `Snapshot+Frame`；`AutoSaved` → 发 `auto_saved`；`Closed` → 发 `idle`。
- 如果订阅者处理滞后（`broadcast::error::RecvError::Lagged`），服务端按 `(session_id, layout_rev)` 检查点补发。

---

## 五、自动存档

自动存档由独立于 tick 驱动的真实时间计时器触发，不看游戏时间、暂停状态或是否有改动：

1. `load_from_snapshot` 为新会话 `spawn` 一个计时任务；它只做 `tokio::time::sleep(600s)`，是真实时间。
2. 到点后检查当前活跃会话仍是同一个 `session_id`；不是就退出该旧计时器。
3. 尝试立即占用生命周期事务；已有事务（手动保存/读档等正在进行）就跳过本轮，不排队。
4. 占用成功后暂停 tick 驱动；在 `host` 锁内 `capture_state()`，用 `kind=auto`、`label="自动存档"` 调用同一个 `SaveStore::append_snapshot`。快照在捕获瞬间与内存一致；写盘持 `SaveStore` 写锁，期间到达的列表/详情读取等待写完成后继续。
5. 成功后广播 `SessionSignal::AutoSaved { save_id, snapshot_id, tick }`，让前端刷新存档列表与日志提示；随后释放事务并继续下一次 600 秒计时。失败只 `tracing::warn!`，不影响会话继续。
6. 手动保存、退出前保存和切档前保存不重置这个计时器；切换/重新加载会话会启动新计时器，旧计时器按 `session_id` 自行退出。暂停时仍计时；加速、减速不影响计时。
7. 自动存档同样最多保留 10 份，超出后删除最旧自动快照，不删手动快照和当前最新那一份。

---

## 六、历史采样与运行统计

- 每个地区 `RegionRuntime.history: HistoryTracker` 在每拍 `step_all_regions_once` 后调用 `history.on_tick(&world, unified_tick)`；它按 `ItemId::ALL` 对世界统计从上次基线到当前的 `produced`/`consumed` 增量累加到当前 1 分钟桶的日内累计器。
- 满 120 拍（1 分钟）时生成一个 `HistoryBucket { end_tick, produced, consumed }`，进入三档环形队列并向上归并；具体规律见 [07-saves.md](./07-saves.md) 的历史部分。
- 内存中的历史随 `capture_state` 进入快照；不写入前端帧的每拍数据。

---

## 七、授权与并发

- HTTP `POST /api/session/save` 只提交 `label`，会话身份由服务器当前活跃会话决定；前端回写时核对响应 `session_id` 是否仍为当前会话，避免迟到响应污染切档后的页面。
- 同一时刻只有一个存档生命周期事务；并发的手动请求在异步互斥锁上排队等待，而不是被拒绝。`GameSessionManager.host` 的短锁只保护内存状态与其上的 tick/手动 step/仓库调节，不跨磁盘 IO。
- 生命周期事务期间 tick 驱动暂停推进；快照捕获后释放 `host` 锁再写盘，写盘由 `SaveStore` 写锁独占。列表与详情是纯读取，只取 `SaveStore` 读锁，可彼此并行，并在写盘时等待写锁释放。
- 自动存档遇到生命周期事务忙碌时跳过本轮；没有版本比较或“写完才发现会话变了”的回写路径。
