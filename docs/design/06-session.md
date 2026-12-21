# 实时会话与 WebSocket 同步

实时游戏模式在同一进程内同时维护四号谷地与武陵的完整物理解算，每个地区拥有独立的 `SimWorld`。`GameRuntime` 只暴露一个命令句柄；名为 `GameActor` 的后台任务独占活跃会话、存档、当前视角、当前连接与计时截止时间。

代码：`crates/aic-game/src/runtime.rs`、`session/{projection,protocol}.rs`；HTTP/WS 暴露在 `crates/aic-server/src/routes/session.rs`。

---

## 一、状态所有权

### `GameRuntime` 与 `GameActor`

`GameRuntime` 只有两项：发往所有者的 `mpsc` 命令发送端，以及独立的蓝图目录缓存。它没有 `save_store()` 或 `session()` 访问器。

`GameActor` 独占：

- `store: SaveStore`：存档读写，内部不再加锁；
- `active: Option<ActiveSession>`：当前会话；
- `view: Option<ViewSubscription>`：当前唯一连接的订阅视角；
- `connection: Option<WsConnection>`：当前连接标识、下行队列与接管信号；
- `tick_deadline`、`auto_save_deadline`：普通推进与自动存档的下一次到期时刻；
- `next_conn_id`：连接递增标识。

`GameRuntime::new` 启动一个状态所有者任务；句柄只通过命令访问它。没有生命周期互斥锁、`tick_paused`、`Notify`、事件广播、读写锁或外部计时任务，也没有“调用方必须持锁”的约定。

### `ActiveSession`

- 身份：`session_id`（`sess-<unix_ms>-<seq>`）、`save_id`、`save_name`。
- 版本与播放：`layout_rev`（当前恒为 1）、`paused`、`speed`（`1/2/4`）、`unified_tick`、`last_region`。
- 地区：`regions: BTreeMap<RegionId, RegionRuntime>`。每个 `RegionRuntime` 保存 `last_zone`、`ordered_zones`、`bases`、`validations`、`world: SimWorld`、`history: HistoryTracker`、`recent_channels: RecentChannels`、`recent_activations: RecentActivations`。

`CapturedSessionState` 是 `capture_state()` 在同一任务内同步复制的不可变副本：`session_id`、`save_id`、`save_name`、`tick`、`active_region`、`active_zones`、各地区 `RegionSave`（`world.capture_save(bases)`）与 `RegionHistory`。它只在所有者内部转成 `SnapshotDraft` 并写盘；不存在另一个任务在写盘时先恢复 tick 的机会。

### 一个命令队列

所有会改变状态的操作都经同一个 `mpsc` 队列进入 `GameActor`：

- 存档：`ListSaves`、`GetSaveDetail`、`CreateSave`、`LoadSave`、`SaveActive`、`RenameSave`、`DeleteSave`、`DeleteSnapshot`、`CloseSession`；
- 会话：`Snapshot`、`StepTicks`、`SetPlayback`、`AdjustWarehouse`、`RegionHistory`、`CaptureState`；
- 传输：`ConnectWs`、`DisconnectWs`、`WsText`。

处理磁盘读写时，所有者 `await` 阻塞线程池并等待结果；在完成之前不处理其他命令，也不推进 tick。因此“捕获状态 → 写盘 → 返回结果”是一次没有插入点的完整操作。无需另设事务锁来阻止其他改动。

---

## 二、从存档启动与切档

`load_save(save_id, snapshot_id?, paused)`：

1. 若 `snapshot_id` 为空且目标就是当前活跃存档，直接返回当前 `SessionSnapshot`。这是幂等操作，不保存、不重载、也不改当前暂停状态。
2. 否则，如果当前有活跃会话，先同步捕获其状态并追加一份 `label = "切换前保存"` 的快照；保存失败则留在原会话，不读档。
3. `SaveStore::load` 读取目标完整快照，在阻塞线程池中编译恢复：
   - 要求当前 `CATALOG.regions()` 中的全部地区都存在，否则整个加载失败；不再补空白地区；
   - 对每个地区 `validate()`；有校验错误时整个加载失败；
   - `RegionSave::into_world` 使用 `stop_on_blackout: false`、默认随机种子 42；
   - 恢复每个地区的历史采样器；
   - `active_zones` 中每个地区的基地必须真实存在，否则整个加载失败；
   - 新生成 `session_id`，`unified_tick = snapshot.tick`、`layout_rev = 1`、`speed = 1`、`paused = paused`。
4. 所有者替换活跃会话、把视角重置为该存档的默认地区/基地、重设两个计时截止时间，并向当前连接发送 `snapshot + frame`（无连接时只更新状态）；返回 `SessionSnapshot`。

`create_save` 先生成全部地区的初始空白/蓝图草稿：若 `load=true` 且当前有活跃会话，先追加“切换前保存”；随后 `SaveStore::create_save`。初始快照为 `kind=manual`、`label="初始建档"`、`active_region` 取请求值、`active_zones` 取各地区默认基地、`tick=0`、历史为空。

退出与切档共用“保存优先”：`close_session` 先追加 `label="退出前保存"` 的快照，成功后才清空活跃会话、停止计时并发送 `idle`；保存失败就留在会话内。没有活跃会话时关闭是空操作。

---

## 三、时钟与推进

`GameActor::run` 在每一轮等待三个来源：下一条命令、`tick_deadline`、`auto_save_deadline`。没有单独的 tick 驱动任务。

- 加载/创建成功后重设计时：若未暂停，`tick_deadline = now + 500ms / speed`；同时 `auto_save_deadline = now + 600s`。暂停时 `tick_deadline = None`。
- 普通推进到点：对每个地区 `world.step()`；`unified_tick += 1`；每地区 `history.on_tick(&world, unified_tick)`；计算下一截止时间并按当前视角推一帧。
- `step_ticks(ticks)`：校验 `1..=1200`；无论暂停与否都同步推进指定拍数，不重置普通推进的下一次截止时间。
- `set_playback(paused?, speed?)`：倍速仅允许 `1/2/4`；暂停时清掉推进截止时间，继续或变倍速时从现在重新计算；随后按当前视角补发一帧。
- `adjust_warehouse`：`set` 与 `delta` 必须二选一；超过地区上限时夹取；随后补发一帧。
- 各地区 `SimWorld.tick` 保持自身恢复后的物理拍号，并随 `step()` 独立递增；`unified_tick` 由会话统一维护，用作历史桶 `end_tick`，和存档 Unix 时间戳无关。`world_secs` 随帧下发，当前没有 HUD 展示世界时钟。
- 没有 `CloseSession` 时所有者的会话取消后会回到空闲；状态所有者任务随命令发送端全部释放而退出。

---

## 四、实时帧与协议

### 下行消息 `ServerMessage`（JSON，`type` 标签）

| `type` | 字段与含义 |
| :--- | :--- |
| `idle` | 当前无活跃会话 |
| `snapshot` | 扁平展开的 `SessionSnapshot`：`session_id`、`save_id?`、`save_name`、`layout_rev`、`default_region`、`default_zone`、`paused`、`speed`、`tick`、`world_secs`、`regions: Map<RegionId, SessionRegionSnapshot>`、`favorite_items: [ItemId]` |
| `frame` | 扁平展开的 `SimFrame`（见下） |
| `ack` | `{ req_id?, ok, error?, layout_rev? }`，响应带 `req_id` 的上行命令 |
| `auto_saved` | `{ save_id, snapshot_id, tick }`，自动存档完成 |
| `favorite_items` | `{ items: [ItemId] }`，当前存档收藏列表已更新（按默认物品顺序） |
| `pong` | 心跳响应 |

`SessionSnapshot.regions[*]` 含：`region`、`region_name`、`default_zone`、`ordered_zones`、`bases: Map<zone, BaseFactory>`、`validations: Vec<ValidationReport>`。它只发送静态布局，不包含运行态。

### `SimFrame`

- 会话头：`session_id`、`tick`、`world_secs`、`layout_rev`、`paused`、`speed`。
- 订阅视角：`region`、`zone`；当前地区的 `power_generation_w`、`power_demand_w`、`power_outage`、`warehouse`（非零库存）、`warehouse_cap`。
- 当前基地的 `cell_items`：每个非空物流格 `{ channel, x, y, item_id, cooldown }`；`device_statuses`：`{ pos, kind, status }`，`status ∈ working/idle/blocked/unpowered/disabled/passive`。
- `formations`：当前基地的 `5×5` 阵列虚拟设备列表，每项 `{ rect: [x,y,w,h], theoretical: { kind, layers }, actual: { kind, layers } | null, belt_cell_count }`。`theoretical` 按全部已放置来源计算，不受炉子开关 / 激活影响；`actual` 只统计未关闭且已由息壤气激活的来源，未运行时为 `null`。`rect` 是阵列虚拟设备的 5×5 占地，阵列身份不依赖 1×1 的 `array_*` 占位建筑。
- 若视角带 `inspect = Some([x,y])` 且找到设备，附带 `inspected: DeviceRuntimeDetail`：公共字段为 `region/zone/pos/kind`，并按 `detail_kind` 区分内部运行态。8 类 1×1 物流功能件同样归入 `DeviceRuntimeDetail`：`detail_kind = "logistics"`，携带 `channel` 与单通道列表 `channels: [{ kind, item, total_passed? }]`；普通功能件一条通道，桥接器同时返回南北、东西两条独立通道。`item` 只表示当前单格内物品，空格为 `null`；`total_passed` 仅在配有定量上限的物品准入口上出现，来自动态存档保存的定量通行计数。通道不再下发冷却拍数、限流窗口配额或“本次累计放行”——当前数量只能是 0 或 1，累计语义只由定量通行的持久化计数表达。
- 有状态设备及静态设备的详情为 `detail_kind = "device"`：`status/activated/inputs/outputs/channels/environments/activation_speed_per_min`；通道为 `{ recipe, remaining_ticks, total_ticks, halt?, missing_inputs? }`，槽为 `{ item, count }`。连续传送带与管道路径不通过 `inspect` 获取整段详情，而由帧内 `cell_items` 与静态路径格数展示在途占用。
- `environments: [{ kind: EnvironmentKind, active: bool }]` 只表达设备可受环境影响的类别与当前是否处于该环境，按 `EnvironmentKind` 稳定排序。阵列不属于环境状态。
- `channels` 同时包含常规加工通道与气体散布机 / 明晦炉 / 分影明晦炉的激活维持通道（`recipe` 为对应维持配方，`blocked=false`、`stale=false`）；气体发射器的通道按气体环境展示，明晦炉的通道按阵列 / 阵列区展示。激活槽不直接下发可见库存或件数。
- `activation_speed_per_min` 是最近 `10s` 内实际激活消耗量换算的每分钟值（`6/min` 步进），不是 `60s` 平均；`None` 表示该设备没有激活槽。界面按 `6/min` 或 `30/min` 等当前值显示，不把 60s 平均的 21 作为显示值。
- 通道按 `RecipeId.index()` 稳定排序；`halt` 给出精确停滞原因。单通道设备（生产机、热能池、气体环境发射器、明晦炉）只有一个当前/最近配方槽位，切换新配方时立即覆盖；反应池按 `RecipeId` 去重，活跃通道不淘汰，空闲后按最久未活跃 LRU 淘汰，上限 6 条；阵列区按可转化输入物品去重，区内无带格、失去理论状态或相位不再支持该输入时清除。候选配方集变化后不再合法的旧缓存会清除；不按事件次数追加，连续 A/B 切换不会无限增长。缓存只作观测与理论折算的只读工作集，不进入独立存档，没有前端连接时也随每拍更新；反应池空闲最近记录与阵列最近通道在重载后从世界当前状态重建。完整口径见 [../game/07-production.md](../game/07-production.md#九生产消耗统计配方缓存与理论口径)。

`project_frame` 只读取当前订阅地区及当前基地；切区/切基地只改变 `ViewSubscription`，不改物理世界。

### 上行 `ClientMessage`

| `type` | 字段 | 行为 |
| :--- | :--- | :--- |
| `subscribe` | `req_id?`、`region`、`zone?`、`inspect?` | 校验地区/基地并保存为该连接视角；回 `ack`，随后发对应帧 |
| `playback` | `req_id?`、`paused?`、`speed?` | 设置全局暂停与倍率；回 `ack`（`layout_rev`），成功时补一帧 |
| `step` | `req_id?`、`ticks?`（默认 1，`1..=1200`） | 同步步进；回 `ack`，成功时补一帧 |
| `adjust_warehouse` | `req_id?`、`region?`、`item`、`set?`、`delta?` | `set` 与 `delta` 必须二选一；按地区上限夹取后修改共享总仓；回 `ack` 并补帧 |
| `set_favorite_item` | `req_id?`、`item`、`favorite` | 修改当前活跃存档的收藏集合；回 `ack`（带 `layout_rev`）并广播 `favorite_items`；没有活跃会话时拒绝 |
| `ping` | — | 回 `pong` |

### 单连接与所有权

- 连接任务调用 `connect_ws(outbound, kick)`，由所有者分配递增 `conn_id`；旧连接会收到接管信号并发送 WebSocket 关闭码 `4001`（reason=`superseded`）。前端的既有处理保持不变。
- 当前视角保存在 `GameActor.view`，连接任务不再持有自己的 `view`、检查点或帧生成逻辑。连接建立时，所有者发送 `idle` 或 `snapshot + frame`。连接任务只负责收发字节和转发客户端文本。
- 每条 `WsText` 命令都带 `conn_id`；所有者先核对它是否仍是当前连接，再解析、修改状态或发送回执。已被接管的旧连接即使还有迟到命令也无效。
- 没有事件广播、检查点补齐或 `broadcast` 滞后重同步：所有者直接向当前连接的下行队列发送有序消息，状态与消息在同一处产生。新连接接管是同一个原子步骤。
- 当前连接失效（下行发送失败）时所有者清掉该连接与视角；断开命令只在该连接仍是当前连接时生效。

---

## 五、自动存档

自动存档是所有者自己持有的一次截止时间，不是每个会话各 `spawn` 一个的睡眠任务：

1. 加载、创建或替换活跃会话时，把 `auto_save_deadline` 设为当前真实时间 + 600 秒；手动保存、退出前保存和切档前保存不重置它。
2. 每轮事件循环同时等待命令、普通推进截止时间与自动存档截止时间。到点后由当前命令循环直接执行；若此时正在处理一条命令，则等这条命令完成后再执行，不会出现后台任务抢锁、跳过或被新会话的旧计时器误触发。
3. 自动存档捕获当前状态，用 `kind=auto`、`label="自动存档"` 调用同一个 `SaveStore::append_snapshot`。成功向当前连接发 `auto_saved`，失败只 `tracing::warn!`，会话继续。
4. 一条自动存档处理完以后，从完成时刻重新设为 +600 秒。关闭会话清空截止时间；重新加载会换成新会话的计时。
5. 自动存档同样最多保留 10 份，超出后删除最旧自动快照，不删手动快照和当前最新那一份。暂停也照样计时。

---

## 六、历史采样与运行统计

- 每个地区 `RegionRuntime.history: HistoryTracker` 在每拍 `step_all_regions_once` 后调用 `history.on_tick(&world, unified_tick)`；它按 `ItemId::ALL` 把世界累计产/消与上次基线的差额累加到当前 1 分钟桶。
- 满 120 拍（1 分钟）时生成 `HistoryBucket { end_tick, produced, consumed }`，进入三档队列并向上归并；具体规则见 [07-saves.md](./07-saves.md#五历史桶的生成与归并)。
- 内存中的历史随 `capture_state` 写入快照；跟踪器的半桶相位跨存读档保持。
- 生产报表不另存一份运行态：`GameRuntime::production_report` 在同一命令所有者内读取该地区当前 `RegionHistory`、`SimWorld` 与观测层 `theoretical_recipe_cache()`，折算为三档历史曲线、现状与理论。现状取最近一个完整 1 分钟历史桶的账本产耗；理论对每台未关闭设备按近期配方缓存的每条配方满速折算：单通道取当前或最近一条，反应池取活跃与有界最近集合（上限 6），缓存移除后理论贡献同步消失；另计地区资源配额、外部供源与重建终端的区域共享固定配额。阵列区只对已记录转化输入的通道折算，相位/阶数取理论状态（全部已放置来源、不要求激活），容量按 `理论带格数 × 概率 × 60 / 周期` 计算，不读取带格当前物品；同一区多条通道各自显示整池单项上限、不可相加。理论产量与理论消耗独立，不按另一侧截断；理论消耗高于产量用于提示原料缺口。

---

## 七、授权与并发

- HTTP `POST /api/session/save` 只提交 `label`，会话身份由所有者中的当前活跃会话决定；前端回写时仍核对响应 `session_id` 是否仍为当前会话。
- 所有命令共用一条队列，按到达顺序完成。并发的手动保存、列表、详情或读档请求会等待前一条命令，不返回 `409`，也不会相互覆盖内存状态。
- `list`、`detail` 也排在命令队列中；它们不直接读磁盘，因此不会看到写了一半的状态。
- 所有为真的状态修改（捕获、载入、播放、步进、改仓、自动存档、连接注册与订阅）都只发生在同一任务内；没有“写完后才知道会话已换”的回写路径，也没有可被外部取得的 `SaveStore` 或会话引用。
- 连接身份只由所有者核对；旧连接的迟到命令在解析和执行之前就被丢弃。
