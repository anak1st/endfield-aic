# 静态数据与目录导出

静态定义全部来自 `crates/aic-data`。它不访问磁盘、不依赖其他本地 crate，运行期由 `CATALOG` 提供只读视图；网页端需要的静态数据由 `aic-cli data export` 导出到 `web/src/generated/`。

---

## 一、强类型 ID 与紧凑索引

`ItemId`、`BuildingId`、`RecipeId`、`RegionId` 都由 `define_id_enum!` 生成，同时具备：

- `as_str()`：游戏官方英文 `snake_case`，也是 JSON 与接口里使用的标识；
- `from_slug(&str)`：按精确字符串反查；
- `ALL` / `COUNT`：按声明顺序枚举全部值；
- `index()`：返回连续的 `usize`，可直接作为定长数组下标。

`index()` 是仿真与规划热路径不做哈希查找的基础：`SimWorld` 的仓库、缓存、设备、节点都按 ID 下标寻址。因此**枚举变体的顺序属于数据的一部分，调整顺序会改变所有以 `index()` 存取的数组含义**；新增条目按历史版本顺序追加。

物品、建筑、配方与基地的声明顺序按“四号谷地 → 武陵；低版本 → 高版本；任务解锁顺序”整理。`GameVersion`（`v1.0` / `v1.1` / `v1.2` / `v1.4` / `v1.5` / `v1.6` / `v1.7`）只作引入版本记录，不决定规划优先级。

---

## 二、物品模型（`ItemDef`）

文件：`crates/aic-data/src/items/`。

| 字段 | 含义 |
| :--- | :--- |
| `id` | `ItemId` |
| `name` | 官方中文名 |
| `matter` | 物态 `ItemMatter::{Solid, Liquid, Gas}` |
| `category` | `NaturalResource` / `IndustrialProduct` / `UsableItem` / `FunctionalItem` 四类官方分类 |
| `fuel` | 可选 `FuelSpec { power_w, burn_secs }`，物品在热能池中燃烧时生效 |

派生口径：

- 物态决定可走的运输通道：传送带只走固态，管道只走液/气态。
- 固定传送带满载 `BELT_CAPACITY_PER_MIN = 30.0`，管道 `PIPE_CAPACITY_PER_MIN = 120.0`（`web/src/generated/transport.json` 同源导出）。
- **物品本身没有堆叠上限字段**。一个普通槽位能放多少件由设备/槽位决定：普通生产设备的槽位默认每格 `50` 件，固态、液态、气态同样适用；暗管端点、储液罐、储气罐则为 `500`。例如气体在暗管里可以到 500，不能把 50 当成气体或物品的固有属性。
- **激活槽位是特殊槽位类型**：它没有堆叠、普通槽位容量或可见的库存件数，界面只显示消耗速度 `6~30/min`，实际速度由上游供气量决定。`ACTIVATION_RATE_MIN_PER_MIN = 6`、`ACTIVATION_RATE_MAX_PER_MIN = 30`；仿真内部的“5 个待结算通道”只是按 `30 / 6` 推导出的离散实现，不是新的玩法常量。
- 地区共享总仓不是“堆叠”：它按物品记录总量，单种固态物品上限四号谷地 `80000`、武陵 `90000`；气体不能进入总仓（总仓的存取口都是传送带，实际只承接固态物品）。

物品定义只携带 `matter`、分类与燃料参数。

全量 128 项物品参考表见 [../game/01-items.md](../game/01-items.md)。

---

## 三、建筑模型（`BuildingDef`）

文件：`crates/aic-data/src/buildings/`（按官方建造分类拆分）。

| 字段 | 含义 |
| :--- | :--- |
| `id`、`name`、`category` | 强类型标识、中文名与 8 类官方建造分类 |
| `introduced_in` | 引入版本（记录用） |
| `modes` | 支持的 `BuildingMode` 列表（至少一项，首项为默认：`Normal` / `Solid` / `Liquid` / `Gas`） |
| `width` × `height` | 物理底座占地；视觉外延不计入占用 |
| `power: PowerProfile` | `Passive` / `SwitchablePassive` / `Consumer { demand_w }` / `Generator` / `BaseSupply { output_w }` |
| `height_range: HeightRange` | 设备竖直方向的碰撞高度范围（闭区间）：只占高度 1、占据 1~3 或只占高度 3；同格高度范围有交集即碰撞。`is_pipe_layer` 由 `role` 的管道物流通道推导 |
| `placement: PlacementScope` | `Base` / `Field` / `Both`；蓝图与基地静态校验会拒绝将 `Field` 建筑摆入基地布局 |
| `role: BuildingRole` | 决定仿真行为原型 |
| `ports` | 物理端口列表：本地坐标 `(x,y)`、外侧方向、传送带/管道、输入/激活输入/输出、可用模式、可选输出选品槽名 |
| `ranges` | 声明式空间范围：本地矩形、命中方式（`Intersects`/`Contains`/`BeltCells`）、效果（供电/气体/阵列区） |

### `BuildingRole` 与行为

| 角色 | 主要参数 | 含义 |
| :--- | :--- | :--- |
| `Infrastructure` | — | 纯结构或无物品逻辑设施 |
| `Logistics { channel, kind, admission }` | `Path` / `Splitter` / `Converger` / `Connector` / `Admission`；准入口携带 `AdmissionSpec`（限速范围/步进与是否支持定量） | 1×1 物流功能件；路径连续段由折线路径编译 |
| `Machine { slot_cap, slot_layouts }` | 每模式输入/输出 `SlotCounts`（固态与流态分开） | 常规单通道加工设备，拥有独立输入与输出缓存 |
| `Reactor { slot_cap, shared_slots, auto_clear_blocked_channels }` | 基础反应池 5 槽；扩容 8 槽；共享固液缓存 | 可并行多条配方、可选阻塞清槽的反应设备 |
| `ThermalGenerator { slot_cap }` | — | 单燃料槽热能池 |
| `EnvironmentEmitter` | 能力由气体环境能力表给出 | 气体散布机，提供气体环境作用 |
| `FormationEmitter` | 能力由阵列来源能力表给出 | 明晦炉 / 分影明晦炉，产生 5×5 阵列区 |
| `Warehouse(WarehouseRole)` | Core / Unloader / Loader / Stash / Tank / BusSource / BusSegment | 总仓、存取口、缓冲箱罐、存取线组件 |
| `RebuildingSupply` | 每种任务物品独立计数上限 `8000`；10s 周期配额 `5 / 5 / 10` | 重建供应终端，全区端口共享一套仓库与周期，只接收三种重建任务物品，不读写共享总仓 |
| `Conduit { flow, capacity }` | `Inlet` / `Outlet`；单端独立单槽容量 `500` | 管道的特殊形式，归物流设备而非仓库存取；不接入共享总仓，未配对时可有外部供料或排放语义 |
| `Extractor` | — | 矿产/流体/气体开采设备 |
| `VirtualFormation` | — | 明/晦/衡阵列的虚拟设备占位，不是可放置的实体机器；实际占地由 5×5 阵列区决定 |

`PowerProfile::can_disable()` 决定能否置 `disabled`；`requires_grid()` 决定是否必须处于供电覆盖。`WarehouseRole::Stash` 带槽数、单槽上限与无线上传周期；`Tank` 带单槽容量。

全量 70 项建筑与每个建筑的精确端口见 [../game/02-buildings.md](../game/02-buildings.md)。

暗管端点属于 `BuildingCategory::Logistics`，与高架管道共用画布管道图层，但保留独立 `Conduit` 角色处理配对与外部供排。

---

## 四、配方模型（`RecipeDef`）

文件：`crates/aic-data/src/recipes/`。

| 字段 | 含义 |
| :--- | :--- |
| `id`、`name`、`introduced_in` | 标识、名称、版本记录 |
| `kind: RecipeKind` | `Extraction` / `Crafting` / `Formation { phase }` / `PowerGeneration { power_w }` / `EnvironmentMaintenance { gas }` / `FormationMaintenance` / `Delivery` / `Disposal` |
| `building_mode` | 运行模式；默认执行建筑从 `buildings.default` 读取（`RecipeDef::default_building()`） |
| `buildings` | `RecipeBuildings { default, compatible }`；显式声明默认与兼容执行建筑 |
| `duration_secs` | 单个加工周期（秒） |
| `inputs` | 周期输入数量（`ItemAmount`） |
| `outputs` | 产出结果列表 `RecipeOutcome { weight, outputs: &[RecipeOutput { item, amount, primary }] }`；固定配方只有一个权重为 1 的结果，随机配方有多个按权重互斥的结果 |
| `activation_inputs` | 每台设备激活槽位的最低维持消耗，单位为每分钟；实际消耗在 6~30/min 之间由上游供气决定 |
| `environment: Option<EnvironmentRequirement>` | 所需**气体环境**类别 `EnvironmentKind` 与每台占用单位数 `units` |
| `formation: Option<FormationRequirement>` | 阵列配方的相位 `FormationPhase` 与每台虚拟阵列设备占用单位数 `units` |

- 有产出的配方**整条只允许一个主要产物**：所有结果合计，`primary: true` 只能指向同一个物品；每个结果内部最多一条主产物。没有产出的发电、重建交付与处理配方可以没有主产物。
- 每个产出结果 `weight` 为正整数，结果内 `outputs` 至少一项；随机配置按权重归一抽取。同一条结果可以含多种物品，但只能有一个主产物。
- 规划按 `Σ weight × amount / Σ weight` 取单周期期望，仿真按权重掷骰。
- 阵列配方按每格独立概率记录：转化的那个结果是目标物品 ×1（权重=层数转化百分比），未转化的结果是原物 ×1（权重=余下百分比）。例：明阵列 1 层为 `20% 明状息壤 / 80% 息壤`。仿真每 10 秒对每个可转化传送带格独立掷骰，不按固定配额选格。
- 气体环境只引用 `EnvironmentKind`；具体由哪台气体散布设备提供统一查气体环境能力表，不在配方里硬编码。阵列使用独立的 `FormationRequirement` / `FormationPhase`，不进入 `environment` 字段。

重建交付配方（`RecipeKind::Delivery`）只用于展示和重建供应端口的周期消耗，不参与规划器的原子工艺与原料求解。全量 210 条配方见 [../game/03-recipes.md](../game/03-recipes.md)。

---

## 五、跨表规则与地区

### 1. 气体环境能力表（`ENVIRONMENT_DOMAINS`）与阵列来源能力表（`FORMATION_DOMAINS`）

`crates/aic-data/src/environment.rs` 分开维护两套能力表，不共用通用“发射类型”：

- **气体环境**：`EnvironmentKind` 只含四类气体环境；`ENVIRONMENT_DOMAINS` 为每类环境登记 `EnvironmentEmitterDef`（`building` / `capacity` / `maintenance_recipes` / `preferred`）。当前四类气体环境各由 `gas_dispersing_unit` 提供，`capacity = 4`。气体环境维持配方是 `RecipeKind::EnvironmentMaintenance { gas }`。
- **阵列来源**：`FORMATION_DOMAINS` 按 `FormationPhase` 登记 `FormationEmitterDef`，只描述明晦炉 / 分影明晦炉产生 5×5 阵列区的覆盖能力与维持配方。明 / 晦相位可由 `forge_of_luminance_bipolar`（`capacity = 2`，默认优先）或 `forge_of_luminance`（`capacity = 1`）提供；衡相位只由 `forge_of_luminance_bipolar` 提供。阵列维持配方是 `RecipeKind::FormationMaintenance`。

不存在同时包含气体环境与阵列的通用枚举或能力表；环境是状态，阵列是虚拟设备。

### 2. 阵列相位规则（`FORMATION_RULES`）

`crates/aic-data/src/recipes/formations.rs` 保存三种 `FormationPhase` 的规则：周期 10 秒、每层阵列单位数（明/晦为 1，衡为 2）、层数对应的转化百分比与返料百分比，以及可转化物品映射（息壤/赤铜块 → 对应相位产物）。公开常量：

- `FORMATION_ZONE_SIDE = 5`、`FORMATION_BELTS_PER_ZONE = 5`、`FORMATION_CELLS_PER_BELT = 5`、`FORMATION_CELLS_PER_ZONE = 25`；
- `formation_rule(phase)` 返回对应常量规则；
- 规划器与数据测试都从同一规则表派生，不在两处复制数值。

### 3. 地区与基地（`RegionDef` / `BaseAreaDef`）

`crates/aic-data/src/regions/` 维护：

- `RegionDef`：`id`、`name`、`warehouse_cap_per_item`、`supports_pipes`、`supports_gas_environment`、`supports_luminance_projection`、`resource_limits`、`building_limits`、按任务顺序排列的 `bases`。
- `BaseAreaDef`：地区、`zone`、`zone_name`、建设点 `name`、`BaseKind`（主基地/副基地仅作层级标记）、`introduced_in`、`width`、`height`、`outer_ring`、`warehouse_bus: WarehouseBusSpec`、`building_limits`。

四号谷地 `supports_pipes = false`、`supports_gas_environment = false`、`supports_luminance_projection = false`、单种物品总仓上限 `80000`；武陵三者均为 `true`、上限 `90000`、全区 `forge_of_the_sky ≤ 16`。基地尺寸、资源产速与基地清单见 [../game/04-regions.md](../game/04-regions.md)。

### 4. 默认配方优先级（`priorities`）

`crates/aic-data/src/recipes/priorities.rs` 为有生产路线的物品显式列出候选 `RecipeId`（从高到低）。当前有 36 个物品带默认优先级。约束由数据测试验证：

- 每条优先级里的配方确实生产该物品；
- 默认图无环，不把逆向气/液/固转化、粉料回炼、拆解回流纳入默认前向主干；
- 规划器允许请求通过 `recipe_overrides` 覆盖、`disabled_recipes` 禁用或 `external_inputs` 截断。

规划如何消费这些规则见 [03-planner.md](./03-planner.md)。

---

## 六、快照与热路径的静态数据使用

- `SimWorld` 在初始化时按 `ItemId::index()` 分配仓库、限额、燃料/发电读写；设备、节点、格槽按编译后的连续数组索引。
- 单台设备 / 气体环境发射器 / 阵列来源设备的相关参数（端口、槽位数、功率、覆盖、维持配方）都在编译期从目录读取，Tick 热路径不查字符串键。
- `Dump` 输出/规划报表都以强类型 ID 序列化为 `snake_case` 字符串；前端通过 `web/src/generated/` 建立 ID → 名称/图标/端口/配方的映射。

---

## 七、前端静态目录导出

`aic-cli data export --out web/src/generated` 写出六个稳定 JSON 文件（检查模式加 `--check` 只比对不写入）：

| 文件 | 内容 |
| :--- | :--- |
| `items.json` | `ItemDef` 数组 |
| `buildings.json` | `BuildingDef` 数组（含模式、功率、角色、端口、范围） |
| `recipes.json` | `RecipeDef` 数组（含建筑兼容、周期、输入、加权产出结果、激活消耗、环境） |
| `priorities.json` | 默认配方优先级数组（每项为物品与其候选配方顺序） |
| `regions.json` | 地区定义数组（含基地与配额） |
| `transport.json` | `{ belt_capacity_per_min, pipe_capacity_per_min }` |

导出的顺序、缩进与末尾换行固定，重复导出字节相同；`just catalog` 重新生成，`just catalog-check` 校验生成物是否落后于数据源码。前端开发构建与生产构建都先跑 `catalog`，因此修改 `aic-data` 后页面使用的静态数据会同步更新。

---

## 八、数据维护约束

- 新增物品/建筑/配方时在对应的数据文件追加条目，并在 `aic-data` 测试中通过全量引用检查（每个输入输出、兼容建筑、环境类别、发射设备、优先级都必须存在）。
- 数值与 `docs/game/` 参考表同步维护；文档中的表由人工核对，不从源码自动生成。
- 运行期不读取 `docs/`、`data/blueprints/` 或外部文件来决定静态规则；在数据目录里找不到蓝图的地区可新建空白存档，但不会回退为硬编码布局。
