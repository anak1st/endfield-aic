# 离散仿真内核

`aic-sim` 将一个地区内全部基地编译成一张扁平拓扑，并在 2Hz 固定步长下推进物理状态。它是单地区、确定性的批处理/会话共用内核：CLI `aic sim`、蓝图测试、实时会话的每个地区 `SimWorld` 都使用同一套代码。

---

## 一、数据入口：`RegionSave`

`crates/aic-sim/src/save/schema.rs`。一份 `RegionSave` 对应**一个地区**，包含：

| 字段 | 含义 |
| :--- | :--- |
| `version` | 地区存档格式版本，当前 `SAVE_FORMAT_VERSION = 4`；读取时严格匹配该版本 |
| `region` | 地区标识 |
| `warehouse` | 该地区共享总仓当前库存（`BTreeMap<ItemId,u64>`，只存非零项） |
| `bases` | `BTreeMap<zone, BaseFactory>`：各工业基地的实体布局与冷启动预装库存 |
| `runtime` | `Option<WorldSnapshot>`；`None` 表示尚未推进（冷启动态），`Some` 表示带运行态 |

`BaseFactory` 内容：`buildings: Vec<BuildingPlacement>`、`belts`/`pipes: Vec<PathSegment>`、`conduits: Vec<[[u16;2];2]>`、`initial_warehouse: BTreeMap<ItemId,u64>`。

### `WorldSnapshot` 保存的运行态

| 字段 | 内容 |
| :--- | :--- |
| `tick` | 世界累计拍号（2Hz；每拍 0.5 秒） |
| `power_outage`、`consecutive_blackout_ticks` | 是否断电与连续断电拍数 |
| `rng_state: u64` | 随机产出生成器状态；每次随机判定都会推进，随快照保存 |
| `quotas: BTreeMap<ItemId, QuotaSnapshot>` | 有限自然资源配额池：`sixth_remainder`（1/6 单位余数）与 `available`（当前可用存量） |
| `rebuilding_supply: BTreeMap<ItemId, u64>` | 全区重建供应端口共享的任务物品缓存（与地区共享总仓独立） |
| `devices: Vec<DeviceSnapshot>` | 有状态设备：缓存槽（`inputs`/`outputs`/`activation`）、激活剩余拍/通道、当前发射环境、配方通道（配方、剩余拍、已抽中的产出结果下标）、近期配方记录（`recent_recipes`）、输出游标、端口冷却 |
| `nodes: Vec<NodeSnapshot>` | 物流节点：通道、类型、起止坐标、`cell_len`、分流/汇流游标、准入口窗口配额/余数/累计通行、稀疏在途格（offset、item、cooldown） |

拍摄采用稀疏记录：全空的设备/节点/格槽不写入；`save.json` 风格的 `skip_serializing_if` 省略零值。`RegionSave` 的 JSON 写入由 `atomic_write_string` 完成（同目录临时文件 + `sync_all` + 重命名）。

`WorldSnapshot` 仅由 `capture_world_snapshot` 从 `SimWorld` 生成，包含重新推演所需的全部运行态；统计窗口数据不在 `WorldSnapshot` 中。

---

## 二、统一流水线

`RegionSave` 提供以下常用入口：

1. `validate() -> Vec<ValidationReport>`：按地区内置基地顺序对每座基地运行 `factory_validate`。
2. `inspect() -> Vec<(BaseGrid, ValidationReport)>`：二维占用网格与报告。
3. `compile() -> CompiledRegion`：把全部基地编译为扁平拓扑。
4. `into_world(SimOptions) -> SimWorld`：编译 + 注入库存 + 恢复运行态。
5. `simulate(options)` / `simulate_with_progress`：从当前存档推进指定时长，返回 `SimReport` 与推演后的新 `RegionSave`。

`factory_validate` 还会执行 `PlacementScope` 校验（拒绝将 `Field` 建筑摆入基地），并对阵列区做几何校验：任意两个阵列区必须完全重合或完全分离；阵列区内不得有传送带以外的地面占用（高架管道允许穿过）；单侧与分影明晦炉可自由混用。

### 载入顺序（`into_world`）

1. `Arc::new(self.compile()?)`。
2. `SimWorld::new(compiled, options)`：按地区配额初始化有限资源池；加载基地 `initial_warehouse` 与 `options.initial_warehouse_override`（取上限）；分配全部设备、节点、格槽、阵列余数与统计数组；把各设备 `initial_items` 装进对应缓存。
3. `apply_save_warehouse`：
   - 若存档带 `runtime`，先把世界库存清空，再以 `save.warehouse` 为权威；若没有 `runtime`，将 `save.warehouse` 与冷启动库存取较大值（支持种子存档的初始底料）。
   - 超过地区单种物品上限的值被裁剪并写入 `restore_warnings`。
   - `options.initial_warehouse_override` 最后覆盖同样值。
   - 记录统计窗口起点库存 `warehouse_at_measure_start`。
4. 若 `runtime.is_some()`，调用 `restore_world_snapshot`。

### 仿真与预热

`simulate_with_progress` 的 `duration_secs` 换算为 `duration_secs × 2` 拍；`warmup_secs` 只决定统计窗口开启时刻：

- `warmup_ticks == 0` 时立即 `measuring = true`，否则一开始不计量；
- 推进到 `warmup_ticks` 时调用 `begin_measure_window()` 清空并开启窗口；
- 每拍 `tick_step` 返回 `false`（严格电网不可恢复断电）时提前结束。
- 结束后 `SimReport::from_world(&world, executed_ticks, warmup_secs)`；新存档由 `world.capture_save(self.bases.clone())` 生成，携带完整 `runtime`。预热不影响被推进的世界，也不影响导出的新存档。

---

## 三、拓扑编译（`compiler`）

编译只在载入或热编辑后执行一次。输出 `CompiledRegion` 全部使用连续索引与预计算端点。

1. **基地与设备**：按基地内置顺序排列各基地。每个 `BuildingPlacement` 解析有效模式，按 `BuildingDef.role` 生成 `DeviceBehavior`：
   - `Machine`：候选配方白名单（按模式、环境、原料数排序）、可接受输入、激活规格、覆盖该设备的环境发射器、输出槽约束等；
   - `Reactor`：共享槽位缓存、可接受流体输入与多配方候选、可选自动清槽阈值；
   - `ThermalGenerator`：可燃烧配方与燃料集合；
   - `EnvironmentEmitter`：气体散布机，可执行气体环境维持配方与可接受气体；
   - `FormationEmitter`：明晦炉 / 分影明晦炉，可执行阵列维持配方与可接受气体；
   - `ProtocolCore`、`WarehouseUnloader { item }`、`WarehouseLoader`、`ProtocolStash { accepted_matter, can_upload, slots, ... }`、`RebuildingSupplyPort { item_capacity, cycle_ticks, quotas }`、`ConduitInlet { sink, capacity }`、`ConduitOutlet { source, capacity }`、`Passive`。重建供应端口只接受 `quotas` 列出的任务物品；入料写入 `SimWorld.rebuilding_supply` 这一全区共享仓库，各物品独立按 `item_capacity` 封顶，不读写地区共享总仓，其行为不归入 `WarehouseRole`。
2. **端口展开**：每个物理端口按旋转后的世界半格坐标建立端点方向；建筑间的传送带/管道接口贴合即连线，分流 / 汇流 / 桥接 / 准入口各自占用所在格替换一段普通路径，并按类型生成输入/输出端点（分流器 1 进 3 出、汇流器 3 进 1 出、桥接器 NS/EW 两独立通道、准入口 1 进 1 出）。暗管配对按坐标建立 `CompiledConduitLink { inlet_device, outlet_device, max_per_tick }`。准入口未选过滤物品时等同普通路径；选物品只过滤，不降速；未配置限速时管道通道保持 120/min 的一拍一件通行，配置 `rate` 后进入 10 秒限流窗，限速范围/步进与是否支持 `limit` 均由 `aic-data` 的 `AdmissionSpec` 声明（传送带 6~30 步进 6 且支持 `limit`，管道 6~60 步进 6 且不支持 `limit`）；`rate`、`limit` 与 `source` 都必须以已选择过滤物品为前提。
3. **物流节点化**：
   - 传送带/管道折线按连续路径段建模为一个 `CompiledNode`（`cell_len` 为展开格数，内部仍逐格保存物品与冷却）；1×1 功能件各占一个节点。编译前先规范化路径：尾格沿出向贴合下一段起点且对端入向相反的相邻 `PathSegment` 合并为一条连续折线只生成一个节点（纯闭环同理），避免同一物理传送带因静态分段方式不同而改变阻尼跳数或动态存档锚点。
   - 相邻路径段与功能件按端点方向连接；桥接器拆成 `ConnectorNs`/`ConnectorEw` 两个节点。
   - 传送带单格冷却 4 拍（30/min），管道 1 拍（120/min），由 `ChannelKind::period_ticks` 从数据速率计算。
4. **环境与阵列**：
   - 气体环境与阵列分开编译：气体散布机按 `13×13` 范围把气体环境绑定到完整包含的设备，记录 `covering_emitters`；明晦炉 / 分影明晦炉的 `5×5` 阵列区记录为 `CompiledFormationZone { base_idx, rect, contributors, belt_cells }`。
   - 阵列区位于明晦炉的东侧或分影明晦炉的东 / 南侧，与炉体间隔 4 格；相位明 / 晦二选一，缺省为明。阵列区随设备放置始终存在，不因炉子手动关闭或未激活而消失。
   - 理论相位 / 理论层数统计全部已配置的来源；实际相位 / 实际层数只统计 `device_can_operate && is_activated()` 的来源，驱动 `settle_formation` 的转化概率。理论状态不进入转化计算。
5. **满仓/边界**：收集 `initial_warehouse`、`unloader_devices`、`thermal_generators`、`has_connected_thermal_generator`，供 Tick 快速访问。
6. **调度表**：`compiler::schedule::build_transfer_schedule` 生成 `(transfer_schedule, cycle_followup_actions)`，见下节。

### 逆拓扑推拉分层（`schedule.rs`）

- 只有“物流节点 → 物流节点”的边参与层号计算。末端节点（直接接设备或悬空）深度 1，上游 `depth = 1 + max(下游 depth)`。纯物流环没有末端时，选带已分层外部出口的汇流器破环并传播。
- 每个汇流器（`Converger`）是**主动拉取**，它的 `ConvergerPull` 动作放在自身 `depth` 层。
- 每台有非汇流输出口的设备只有一次统一的 `DevicePush`，层号为所有非汇流下游的最大 `depth`（直连汇流器的出口不计入）；同一层内与 `ConvergerPull` 按 `(是否路径段, placement_order)` 混排。
- 分流器也按同一套 Push 规则分层：推送层号是所有非汇流下游的最大深度（直连设备按第 0 层计），直接接汇流器的出口不参与；它在这一层与 `DevicePush`、`ConvergerPull` 混排。分流器自身用于上游总阻尼的 `depth` 仍按包含汇流分支的最大下游深度计算，这两个层号分别服务于“分流器怎么发料”和“上游什么时候看到它”。
- 各层先执行 `NodeStep`（路径段推尾格并整体内移，腾出本层空位），再执行该层的混排动作。
- 主表结束后执行 `cycle_followup_actions` 补偿纯物流环回边（下游深度 ≥ 当前深度的节点）。

这个结构直接决定了 [../game/08-tick.md](../game/08-tick.md) 的阻尼/优先输出规律。

---

## 四、运行态（`SimWorld`）

字段（`world.rs`）：

- 只读编译拓扑 `compiled: Arc<CompiledRegion>`、运行参数 `options: SimOptions`。
- `tick`、`measuring`、`power_outage`、`consecutive_blackout_ticks`、`terminated_by_blackout`。
- `rng_state: u64`（初始化自 `stochastic_seed`；默认 `42`，之后每次掷骰推进）。
- `warehouse_cap`、`base_power_supply_w`、`total_power_demand_w`、`warehouse: Vec<u64>`、`quotas: Vec<ResourceQuota>`。
- `cells: Vec<CellSlot>`（全局展开格槽：`item: Option<ItemId>`、`cooldown: u8`）、`nodes: Vec<NodeState>`、`devices: Vec<DeviceState>`。
- `metrics: WindowMetrics`、`warehouse_at_measure_start`、`restore_warnings`。

### `SimOptions`

| 字段 | 默认 | 说明 |
| :--- | :--- | :--- |
| `duration_secs` | `86400` | 总推进时长 |
| `warmup_secs` | `3600` | 统计窗口开启前的时长（不影响物理） |
| `power_mode` | `Strict` | `Strict` 真实电网；`Infinite` 忽略欠电 |
| `warehouse_policy` | `OutBeforeIn` | 满仓边界策略：先出仓再入仓 / 多轮收敛 / 严格单轮 |
| `warehouse_cap_override` | `None` | 覆盖地区单物品总仓上限 |
| `initial_warehouse_override` | 空 | 额外冷启动库存，最后覆盖 |
| `stochastic_seed` | `42` | 随机产出种子；始终按权重掷骰 |
| `stop_on_blackout` | `true` | 严格模式下是否因不可恢复断电提前终止（实时会话设为 `false`） |

### 统计与报告（`metrics.rs` / `ledger.rs`）

`Meter` 只在 `measuring` 时把 `LedgerEvent` 累加到 `WindowMetrics`：按物品累计产出与总消耗，以及入仓/出仓/开采/外部注入/外排/重建交付/满仓拒收这些细分项，按设备累计工作拍/阻塞拍/自动清槽件数，以及发电与断电拍。`consumed` 是实际离开可用流的总量，已包含配方输入、激活、燃烧、废料处理、反应池自动清槽（清掉的全部物品，包括此前已计产出的配方产物）、重建交付与外排；`rebuilding_delivered`、`external_sunk` 同时是总消耗的子项，不额外叠加。`produced` 的矿井注入与外部供源同理。`SimReport` 包含基地摘要、总耗电、平均发电、断电时长、是否因断电终止、`item_flows`、`machine_stats` 与 `warnings`。

---

## 五、三阶段 Tick（`tick/`）

入口 `tick_step(&mut SimWorld) -> bool`，执行顺序固定在 `tick/mod.rs`：

1. **Phase A · `tick_begin`**
   - `refresh_power_grid`：严格模式比较 `current_power_generation` 与 `total_power_demand`；发电 < 耗电置 `power_outage = true` 并累计连续断电；严格模式在“无连通热能发电站”或连续断电 ≥ `MAX_COLD_START_BLACKOUT_TICKS`（10 分钟）且 `stop_on_blackout` 为真时 `terminated_by_blackout = true`；`Infinite` 强制无断电。
   - `supply_regional_resources`：在 `world.tick % 20 == 0` 的 10 秒边界按 `1/6` 整数余数发放资源配额；固态直接尝试入总仓（满则按件数记拒收），液/气进入配额可用池。
   - `refresh_logistics_nodes`：格槽冷却递减、准入口 10 秒窗口配额刷新。
   - `supply_external_sources`：统一处理未配对暗管出口与贴边由外向内准入口的外部供料；无限资源直取，有限液/气资源在供不应求的竞争拍使用可复现 RNG 洗牌公平分配，避免靠后入口饿死。
   - `transfer_conduits`：已配对暗管入口→出口直传，单拍上限取两端物理端口数较小值，每端单槽容量取 `aic-data` 声明值（500）。
   - `advance_and_settle_devices`：设备加工倒计时递减、到期配方尝试写入输出（放不下则保持阻塞）、激活剩余拍更新等。
   - `apply_reactor_blockage_auto_clear`：扩容反应池（开启 `auto_clear`）在 Phase A 末尾、物流搬运之前，当完成但输出阻塞的通道数达到阈值（2）时清空共享缓存槽。
2. **Phase B · `tick_transfer`**
   - 若 `OutBeforeIn`，先对所有仓库取货口执行一轮 `DevicePush`；
   - 按 `transfer_schedule` 顺序执行 `NodeStep` / `ConvergerPull` / `DevicePush`；
   - 执行 `cycle_followup_actions` 补偿回边；
   - 若 `MultiPassConverge`，再重扫一轮主调度表。
   - 节点与设备只在目标缓存可接收时搬运；满仓入仓被拒收并计量。
3. **Phase C · `tick_finish`**
   - `settle_post_transfer_devices`：物流拉走输出槽货物后，补结算等待输出空间的到期配方通道。
   - `renew_activations`：气体环境发射器、明晦炉与带激活槽位的设备按激活供料续期。10s 周期及由此推导出的待结算通道数只是 2Hz 离散实现，用来表达 6~30/min 的消耗速度，不是另立的玩法常量或可见库存。
   - `start_idle_devices`：空闲设备按候选配方顺序（环境、激活、原料、设备模式）锁料并开始加工/发电；反应池空闲通道按原料激活；热能发电站消耗燃料。激活状态与气体环境均采用“开工门票”语义：仅在空闲设备启动新批次时校验，已开工的批次不会因中途激活能量耗尽或环境失效而暂停。
   - `settle_stash`：协议储存箱在 10s 边界把滞留积压件上传至地区共享总仓（需通电、未 `disabled`、未 `storage_mode`）。
   - `settle_rebuilding_supply`：10s 边界按全区共享周期原子结算一次重建仓库；三种任务物品必须同时满足 `5 / 5 / 10` 完整配额才一起扣除并计入重建交付，任意一项不足则本周期整套跳过、其余物品继续积压在缓存中。多个端口共用这一份库存，不按端口重复计时或消耗。
   - `settle_formation`：在 10s 边界按 5×5 阵列区逐格判定：每个带可转化物品的传送带格独立按**实际**叠层的转化百分比掷骰；空格、不可转化物品不参与，也不占“名额”。这是真随机，没有固定配额或余数累加器。
   - `refresh_recent_recipes`：刷新活跃通道与激活中发射器的近期配方时间戳，并自动淘汰空闲满 10 分钟（1200 ticks）的历史配方记录。
4. 计量本拍功率与断电，`world.tick += 1`。

Tick 的阶段顺序、数据驱动的间隔和计数余数设计见 [../game/08-tick.md](../game/08-tick.md) 与 [../game/09-overflow.md](../game/09-overflow.md)。

---

## 六、运行态恢复（`save/restore.rs`）

`restore_world_snapshot` 将外部 `RegionSave.runtime` 对齐到当前重新编译出的世界，目标是允许手工编辑/增删建筑后仍能恢复可解释的合理状态，而不是把运行态异常当成整个存档不可读（存档层文件完整性的 fail-closed 检查在 `SaveStore`，两者职责不同）：

1. 恢复/覆盖 `world.tick`、`rng_state`；`Infinite` 模式清断电标志；严格模式恢复断电状态与连续计数。
2. 配额池按 `ItemId` 对齐；当前地区不限额的资源忽略并告警；`sixth_remainder >= 6` 时把进位并回 `available`，余数取模。
3. 重建仓库直接恢复 `WorldSnapshot.rebuilding_supply` 快照。
4. 设备按 `(zone, kind, pos)` 语义锚点匹配（同锚点多实例用队列），逐项清洗：
   - 槽位容量裁剪；不接受的输入/输出物态或非法物品剔除；多槽顺序保留；
   - 配方通道只保留当前设备在该模式下允许的配方，剩余拍按新周期夹取；随机产出结果下标校验；
   - 激活缓存、冷却、输出游标按当前设备规格夹取；不匹配的旧设备忽略。
5. 节点按 `(zone, channel, kind, start_pos, end_pos, cell_len)` 匹配；先无条件清空全部节点控制态与格槽再回填。在途格清掉通道形态不符、偏移越界/重复的项并裁剪溢出冷却；游标按实际输入/输出数取模。只有准入口可使用窗口配额、余数与累计通行：按当前 `rate_limit_per_min` 将配额夹到每 10 秒窗口上限、把 `1/6` 余数规范到 `0..6`，按 `total_limit` 夹取累计值；无限流/无定量的准入口与分流、汇流、桥接等节点一律清零脏计数并告警。
6. 全部修复动作写入 `world.restore_warnings`，最终进入 `SimReport.warnings`；恢复失败不会在控制台乱抛异常导致整个会话崩溃。

---

## 七、性能与约束

- 热路径全部扁平数组 + 预编译调度表：无哈希表或字符串匹配；单拍复杂度线性于设备/节点/格槽数量。
- `CompiledRegion` 只在 `compile()` 时构建一次；`SimWorld::new` 之后只改运行态。
- 确定性：给定 `RegionSave`、`SimOptions`（包括种子）和 `Tick` 数，结果完全确定。随机产出使用内部 `next_weighted_roll`，同一种子可复现。
- 目标规模：武陵三座主力基地的满载毕业工厂通常是几百个节点和几百台设备；正式性能测试/基准见已有测试与 CLI 仿真时长，不在本文编造数字。
- 实时会话的严格电网模式使用 `stop_on_blackout: false`，因此欠电只停机不终止整个会话；批处理默认在不可恢复断电时提前返回报告。
