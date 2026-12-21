# 静态产线规划器

`aic-planner` 只做**稳态数学配平与依赖展示**，不推进物理过程、不写存档、不模拟物流时序。求解目标是：在指定地区的资源与建筑限制下，按显式优先级把目标产速展开到源头自然资源，处理副产、自返料、激活消耗与环境维持消耗，并输出设备用量、阵列用量、资源占比和告警。

入口是 `plan(&PlanRequest) -> Result<PlanResult, PlanError>`；CLI `aic plan` 与 HTTP `POST /api/plan` 都调用它。

---

## 一、请求模型（`PlanRequest`）

| 字段 | 含义 |
| :--- | :--- |
| `region` | 目标地区，决定管道能力、默认资源配额与建筑上限 |
| `targets` | `Vec<PlanTarget { item, rate_per_min }>`，最终净产出目标；同一物品多个目标先求和 |
| `production_targets` | 中间或共享物品的稳态总产速锁定值 |
| `custom_composites` | 用户自定义组合配方，每个成员为 `(RecipeId, 每组合单位理论台数比例)` |
| `recipe_overrides` | 按物品覆盖候选工艺顺序（`Vec<ProcessId>`，可引用原子配方或组合工艺） |
| `disabled_recipes` | 显式禁用的原子或组合工艺 |
| `external_inputs` | 当作外部直供的物品；不向上游展开 |
| `building_limit_overrides` | 覆盖或取消（`None`）某建筑的地区上限 |
| `resource_limit_overrides` | 覆盖或取消（`None`）某资源的地区上限 |
| `enforce_building_limits` | 是否执行建筑上限截断（默认 `true`） |

`ProcessId` 统一表示可调度工艺：`Atomic(RecipeId)` 为真实原子配方，`Composite(String)` 为内置或自定义组合配方。组合工艺把多条原子配方按固定台数比例合成为一个净输入/净输出单元；`ProcessDef` 记录成员、净输入输出与建筑权重，之后求解与原子工艺走同一套分配逻辑。

---

## 二、规则合并与候选工艺

`EffectiveRules::build(request)` 完成确定性的预处理：

1. 校验目标速率为有限正数（低于 `1e-4 /min` 拒绝）、覆写项合法、组合配方成员存在。
2. 注册全部原子配方与内置/自定义组合工艺。
3. 合并建筑上限：默认取地区 `building_limits`；请求覆写某项为 `None` 时取消该上限；`enforce_building_limits = false` 时全部不设限。地区默认上限当前只有武陵天有洪炉 `16`；矿机、反应池、明晦炉等没有通用台数上限。
4. 合并资源上限：地区 `resource_limits` + 请求覆写。未列入地区配额的物品没有自然资源限额。
5. 剪枝可用原子配方：建筑必须在当前地区可用（四号谷地不允许管道类/管道物流建筑，建筑数上限为 0 则不可用）；建筑模式必须为地区/建筑允许的默认或兼容模式；所有输入都能由外部或可用配方获得；激活消耗与环境需求也有可用来源。
6. 分别解析气体环境发射设备与阵列来源设备：按各自能力表的 `preferred` 优先，取当前规则下可用的第一台设备；同一气体环境类别 / 阵列相位在整次规划中固定使用它。若首选设备被显式上限压为 0，会回退到表中下一个可用候选（例如明 / 晦阵列从分影炉退回单侧炉）。
7. 过滤组合/原子工艺并建立每个物品的有序候选列表：默认来自手工维护的 `priorities`（36 个有路线的物品），`recipe_overrides` 替换该物品候选链，`disabled_recipes` 排除，组合工艺按请求加入。若一个被需要的物品既无候选工艺、也非外部直供或副产专属，返回 `NoAvailableRecipe`。

规划器对“默认无环”的约束只负责验证与报错：如果请求覆写或自定义组合导致闭环不收敛，`PlanError::CycleNotConverged` 会带上有向环路径；`cycle.rs` 负责沿当前活跃工艺查找环并格式化中文说明。

---

## 三、求解器（`resolver`）

### 1. 两层不动点

外层循环最多 `32` 轮（`MAX_OUTER_ITERS`）：

```text
分配主流量（内层收敛）
→ 把全部活跃工艺展开为底层原子配方台数
→ 核算固定激活消耗与环境发射设备维持消耗 → 得到额外原料需求
→ 若额外需求与上一轮一致（容差 1e-8）则完成，否则带回内层再解
```

内层每次单扫描后以 `α = 0.5` 做阻尼混合（`RELAX_ALPHA`），最多 `600` 轮（`MAX_INNER_ITERS`），差值阈值 `1e-9`；数值发散（`>1e12` 或非有限）或未收敛返回 `CycleNotConverged`。

### 2. 单次扫描

- 计算顺序 `build_item_order`：先按物品在目标/控产中的出现顺序，再按 `ItemId::ALL` 的声明顺序；副产抵扣使用上一轮供给池，闭环顺序由多轮迭代收敛，不依赖扫描先后。
- 对每个物品的净需求（下游消耗 + 净目标，或被 `production_targets` 锁定的总产速）：
  1. 外部直供物品直接记为 `external_supply`，不展开。
  2. 优先使用上一轮同物品副产供给池抵扣；不足部分继续。
  3. 仅作为副产出现、没有主生产工艺的物品，不足部分记 `unmet_demands`。
  4. 按候选工艺顺序分配：单工艺按剩余需求 / 单位净产出算理论倍率；若某输入是副产专属且后续候选可不依赖该副产，则受可用副产池限制；再受各建筑剩余台数上限限制。触及上限的部分截断并溢出到下一候选，记录 `CapTruncation`；全部候选用完仍不足的部分记缺口。
  5. 用户控产物料低于下游需求时记 `ControlledShortfall`；高于内部消耗的部分记 `controlled_surplus`。
- 工艺的所有消耗（包括激活、燃烧、阵列原料）与产出都按净工艺倍率累计；产物若是同配方自返料，净额抵消，并在图中保留自返料说明。

### 3. 附加机制（`environment.rs` / `formation.rs`）

外层每次贯穿后对 `recipe_machines` 核算：

- **固定激活消耗**：对每条带 `activation_inputs` 的配方，按 `safe_ceil(理论台数)` 的实体台数 × 每项 `per_min` 累加需求，作为独立通道不与原料白名单混用。2Hz 仿真实际可消耗到 30/min；规划统一按最低维持 6/min 计。
- **气体环境维持**：气体环境配方的 `environment` 按 `safe_ceil(台数) × units` 得到环境单位需求，再按已解析的气体发射设备聚合：
  - 气体散布机不同气种不能由同一台同时提供，按气种分别 `ceil(units / capacity)`；气体环境维持配方为 `RecipeKind::EnvironmentMaintenance { gas }`。
  - 同一发射设备的总台数受地区上限约束，超出时产生 `EnvironmentShortfall`（不阻断其余产线）；维持配方台数进入 `recipe_machines` 与 BOM。
- **阵列来源维持**：阵列配方使用独立的 `formation` 需求，默认优先各相位最高阶（明/晦 4 阶 100%、衡 2 阶 80%），按 `build_formation_lanes`（按阵列规格，即相位×阶数）汇总阵列区与阵列单位，再按已解析的阵列来源设备（`FormationEmitterDef`，单侧与分影炉均兼容、默认优先分影炉）聚合：
  - 明、晦、衡分开核算。明/晦每区每层为 1 单位，衡每区每层为明、晦各 1 单位（共 2 单位）。受基地尺寸限制，规划器按 `aic-data` 中的 `FORMATION_PLAN_MAX_CHAIN_ZONES`（3）与 `FORMATION_PLAN_MAX_BIPOLAR_PER_PAIR`（2）估算分影炉复用：更长的区段拆成多条 1～3 区链并取台数最小的拆法（例如 3 个 4 层明/晦区需 8 台，1 个 2 层衡区需 4 台）；单侧明晦炉只有 1 片阵列区，不跨区复用。该斜链上限仅作规划估算模型，不构成静态校验对基地内实际摆位的额外限制。台数再受地区建筑上限截断；
  - 阵列维持配方为 `RecipeKind::FormationMaintenance`（`run_forge_of_luminance` 6/min），维持配方台数进入 `recipe_machines` 与 BOM；阵列来源缺口记录为 `FormationShortfall`。
- **阵列用量**：`RecipeWorkload` 是单一用量的统一表示：
  - `Equipment { exact_machines, actual_machines }`：实体设备理论台数与向上取整后的实际台数；
  - `Array { exact_cells, full_belts }`：阵列理论直穿格数、按推荐摆法每条完整带穿过 5 格折算的整带数。
  - `build_formation_lanes` 按阵列建筑汇总：每个配方先按自身净产出/含返料的过带总流量合计 `exact_cells`；连续带数 = 含返料的带流量 / 30；按物品分别向上取整得到 `discrete_belts`；每片 `5×5` 阵列区可五条满带，`min_zones = ceil(discrete_belts / 5)`；阵列单位数 = `min_zones × formation.units`（规划推荐最优摆法，不代表底层仿真限制布局）。
  - `safe_ceil(x)` 使用 `1e-9` 容差，防止浮点误差把接近整数向上多取一整台/一整带。

---

## 四、输出结构（`PlanResult`）

| 字段 | 内容 |
| :--- | :--- |
| `region` / `region_name` | 规划地区 |
| `targets` / `production_targets` | 合并后的目标与控产项 |
| `tree_roots: Vec<TreeNode>` | 面向无框线多列依赖树渲染的统一多树根节点 |
| `graph: DependencyGraph` | 扁平依赖图：节点、流量边、Kahn 拓扑分层 |
| `recipes: Vec<RecipeSummary>` | 每条活跃配方的净输入/净产出、用量、默认建筑、激活消耗 |
| `items: Vec<ItemFlowSummary>` | 目标/中间产物/资源/副产的稳态总产出、内部消耗、净产出、自返料、所需物流条数 |
| `bom: Vec<BuildingBomEntry>` | 按建筑类型汇总的理论台数合计、实际台数合计、额定功耗、地区上限与触顶标记 |
| `formation_lanes: Vec<FormationLaneSummary>` | 明/晦/衡阵列的按物品过带明细、整带、最少阵列区与阵列单位数（`formation_phase` 标明相位） |
| `resources: Vec<ResourceUsage>` | 自然资源总量、地区限额、占比与超限 |
| `byproducts: Vec<ByproductSurplus>` | 未被内部消纳的净副产物盈余 |
| `environment: Vec<EnvironmentAllocation>` | 每个气体环境类别的发射设备台数、维持配方与消耗明细 |
| `formation_allocations: Vec<FormationAllocation>` | 每个阵列相位的来源设备台数、维持配方与消耗明细 |
| `power: PowerSummary` | 规划设备总耗电、协议核心基础 200W、仍需外部补足的缺口 |
| `warnings: Vec<PlanWarning>` | `info`/`warn` 文本告警 |

### 依赖图

- `GraphNodeKind`: `Extraction`、`Crafting`、`EnvironmentMaintenance`、`ExternalSupply`、`ControlledShortfall`、`UnmetDemand`。
- `GraphEdgeKind`: `CraftInput`、`ByproductRecycle`、`ActivationInput`、`EnvironmentMaintenance`。
- `GraphNode` 携带来源配方/建筑与 `RecipeWorkload`，并用 Kahn 算法按“上游 → 下游”给节点分层。
- 节点键文本（`r_<recipe>` 等）只用于展示层稳定识别；业务判断使用强类型 ID。

### 统一多树（`TreeNode`）

`Graph` 展示流量拓扑，`Tree` 展示用户理解的成本结构：

- 以目标、控产物料、环境维持与共享中间产物为根；共享的非叶中间产物会被独立成树，避免整棵树重复展开。
- 节点带 `recipe`、`building`、`workload`、`rate_per_min`、`children` 与折叠标记 `TreeFoldTag::{None, SharedRef, CycleRef, Capped, Unmet}`。
- 组合配方节点在 `combined_recipes` 中列出各成员原子配方、建筑与分摊用量；单原子配方节点直接显示 `recipe`。
- 命中地区建筑上限时会截断并标记 `Capped`；不足、共享引用、遇环分别标记 `Unmet`、`SharedRef`、`CycleRef`。

---

## 五、边界与当前非目标

- 规划器不掷骰：随机配方按 `RecipeOutcome.weight` 计算单周期加权期望（如辉铜气 `50% 清型×2 / 50% 浊型×2` 期望清型 1、浊型 1），阵列同样按每格转化概率的期望核算。传送带长度、节点调度顺序、堵料、断电时序由 `aic-sim` 离散仿真验证。
- 规划器不强制“最优摆法”成为仿真布局；阵列只按五条满带 × 五格的最优摆法**估算**用量，仿真允许任意弯折与稀疏带。
- 规划器不自动选择地区限制之外的兼容设备；配方声明默认/兼容设备，地区上限由建筑上限表控制（当前仅天有洪炉 16 台）。
- 规划器不生成蓝图坐标布局，不自动摆放；蓝图与摆位由 `aic-blueprint`/前端手工完成。
- 所有输出由请求、静态目录和规则表确定，不含时间、随机数或文件系统状态。
