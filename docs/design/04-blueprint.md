# 蓝图文档、落位与静态校验

`aic-blueprint` 负责蓝图文件本身；`aic-sim::factory_validate` 负责把蓝图/基地实景按地区与基地规格检查。蓝图不包含运行态，不写存档，也不执行任何启动要求。

---

## 一、蓝图文档结构（`Blueprint`）

蓝图是一份不绑定目录或基地 JSON：

| 段 | 字段 | 是否参与落位/工厂静态校验 |
| :--- | :--- | :--- |
| `placement: Placement` | `buildings: Vec<BlueprintBuilding>`、`belts: Vec<PathSegment>`、`pipes: Vec<PathSegment>`、`conduits: Vec<[String;2]>` | 是 |
| `info: BlueprintInfo` | `name`、`icon`、`description`、`author`、`tags` | 否；用于展示与检索，其中 `icon` 引用参与蓝图结构校验 |
| `requirements: BlueprintRequirements` | `intended`、`core`、`summary`、`initial_stock`、`stash`、`boundary`、`notes` | 否；只有显式选择应用时才写入种子/测试工厂，其中核心配置与建筑引用参与蓝图结构校验 |

### `placement` 里的实体

- `BlueprintBuilding { id, #[serde(flatten)] placement: BuildingPlacement }`：`id` 是蓝图内稳定引用名；`placement` 是建筑的 `kind`、`pos`、`rot`、`mode`、`item`、`rate`、`limit`、`disabled`、`storage_mode`、`initial_items`、`projections`、`auto_clear`、`outputs`、`source`、`sink`。
- `PathSegment { dir_in, dir_out, pts: Vec<[u16;2]> }`：地面传送带或高架管道的正交折线；`dir_in`/`dir_out` 是首尾格方向，`pts` 是单格或拐点序列。
- 暗管配对 `[入口ID, 出口ID]` 只引用 `placement.buildings` 里的 ID。

### `requirements` 的含义

- `intended: Option<BlueprintScope { region, zone }>`：建议适用的地区与基地。蓝图库只用来分组/展示/提供参考校验；**从目录装配种子存档时，`intended` 是唯一归属依据**。
- `core: Option<CoreRequirement { kind, pos, rot, outputs }>`：建议的协议核心位置与出货口；协议核心不可由蓝图放置，因此只出现在 requirements 中。`kind` 只能是 `protocol_core` 或 `protocol_core_sub`，旋转只允许 `0/90/180/270`。
- `stash: Vec<StashRequirement { building, items }>`：某建筑的启动预装物料。
- `boundary: Vec<BoundaryRequirement { building, flow, item, per_min }>`：对外接口，`flow = input` 写入建筑 `source`（可选物品）；`flow = output` 将建筑 `sink = true`。
- `initial_stock`：建议的共享总仓启动物料；不自动改变磁盘库存。
- `summary` / `notes`：说明文字。

---

## 二、结构校验（`Blueprint::validate_structure`）

每次 `from_json_str` / `from_file` 都会执行，不依赖地区或基地：

1. `info.icon` 必须是目录中存在的建筑或物品图标引用。
2. `requirements.core` 若存在：`kind` 必须是 `protocol_core`/`protocol_core_sub`，`rot` 必须为 `0/90/180/270`。
3. `placement.buildings` 中每条建筑 `id` 非空且不重复；协议核心不得出现在可建摆放中（应在 `requirements.core`）。
4. 暗管两端、`requirements.stash[].building`、`requirements.boundary[].building` 都必须引用本蓝图存在的建筑 `id`。
5. 通过后，`bounds()` 以全部建筑占地、路径段格与暗管端点计算最小包围盒；空蓝图为 0 尺寸。

结构校验失败返回 `BlueprintError` 中的图标、核心配置、非法旋转、重复/悬空建筑 ID 等错误；JSON 解析失败、目录装载时缺少 `intended`、未知地区/基地与重复蓝图分别由解析或目录加载返回 `BlueprintError`，CLI/HTTP 统一映射为中文错误。

---

## 三、几何操作与落位

### 1. 归一化与旋转

- `normalize()`：将包围盒左上角平移到 `(0,0)`，同步平移建筑、路径与暗管。
- `rotate_cw(rot)`：只支持 `0/90/180/270`（`InvalidRotation`）；先把几何归一化，再按顺时针旋转建筑坐标、路径端点和方向，交换旋转后的宽高，旋转建筑 `rot` 并保留合法 `projections` 顺序。`info`/`requirements` 原样保留。
- 旋转只改蓝图副本，不修改磁盘文件。

### 2. 两种落位模式（`StampMode`）

| 模式 | 调用 | 行为 |
| :--- | :--- | :--- |
| `LayoutOnly`（默认） | `stamp(target, offset, rot)` / `to_factory()` | 只把 `placement` 展开、旋转并平移追加到目标 `BaseFactory` |
| `WithRequirements` | `stamp_with_mode(..., WithRequirements)` / `to_test_factory()` | 在摆放基础上应用 `requirements.stash`、`boundary`、`core`、`initial_stock` |

- 落位先按 `(offset, rot)` 变换整份蓝图（`rot==0 && offset==(0,0)` 直接复用），然后在临时集合中完成坐标变换、引用检查、预装/接口应用，全部成功后才一次性追加到 `target`，失败不留下半份摆放。
- `WithRequirements` 会在目标末尾新增协议核心（若声明了建议核心）；用于仿真测试/种子工厂。
- `to_complete_save`（`LoadedRegionBlueprints`）额外先移除空白基地里默认的核心，再应用建议核心，保证每座基地最终恰好一台协议核心。**游戏内普通粘贴只使用LayoutOnly，不自动落实启动要求。**

### 3. 从基地提取

- `Blueprint::capture(factory, [x, y, w, h])`：框选完全落入矩形内的建筑与路径段；把协议核心、箱内预装、外部 source/sink 剥离到 `requirements`，其余可建建筑生成稳定 `b0…` ID；多台协议核心返回 `MultipleProtocolCores`。
- `Blueprint::from_factory(factory)`：整座基地提取为蓝图，`requirements.initial_stock` 取基地 `initial_warehouse`。
- 提取只产生文档模型，不写磁盘；前端/HTTP 用户保存接口负责校验并原子写入。

### 4. 布局变换的职责边界（后续实现游戏内编辑时采用）

当前 `normalize` / `rotate_cw` / `stamp_with_mode` 把平移、旋转和 `requirements` 装配放在蓝图对象上，供蓝图种子、静态校验和测试使用。接入真正的游戏内框选、移动、旋转和复制粘贴前，按下面的边界重新组织，避免继续把这套接口扩展成游戏编辑 API：

- **蓝图文档只保存自身局部坐标。** 局部坐标系是文档自己的坐标原点与朝向。捕获或保存新蓝图时，可以把新文档的坐标规范到选区原点；需要用户主动旋转设计后另存时，也可以在生成新文档前执行一次刚性变换。保存后的文档不携带“放在哪个基地、放在哪里、转了多少度”，也不提供对已有文档做通用旋转、平移的方法。
- **摆放是使用方持有的参数。** 预览和提交一张蓝图时，使用“蓝图 + 原点 + 旋转”的摆放描述；展开坐标时才从原蓝图计算每栋建筑的目标位置与朝向、路径方向和暗管端点。普通摆放不读取 `requirements`，不生成“旋转后的蓝图副本”，也不改写推荐核心；提交时把结果写入目标 `BaseFactory`。
- **单设备编辑修改实体布局。** 移动修改建筑的 `pos`；旋转修改 `rot`，并在占地宽高交换时调整左上角锚点，保持占地和旋转中心正确。它属于编辑操作，不属于蓝图文档。
- **多选编辑对整个选区做刚体变换。** 选区内的建筑、路径段与方向、暗管端点使用同一个枢轴与平移量，建筑 `id` 和引用关系保持不变。它和“摆放一张蓝图”可以复用同一套纯几何计算，但输入输出都是编辑层的布局集合，不是蓝图文档。
- **启动装配独立。** 把 `requirements` 的预装、外部接口、总仓库存和建议核心应用到测试工厂或种子存档，是另一项明确操作。旋转与偏移只在写入目标工厂时应用，不回写 `requirements`，也不应复合成摆放模式的枚举值。

真正需要对蓝图做平移或旋转的时机是文档制作阶段：框选后确定局部原点、用户主动旋转设计后另存，或把一组已摆实体复制成新蓝图。在游戏中使用一张蓝图是摆放参数，不是修改蓝图文档。

---

## 四、按地区场景装配（`scenario`）

- `load_region_from_dir(dir, region)`：扫描目录下所有 `.json`，仅取 `requirements.intended.region == region` 的蓝图；按基地内置顺序排序；同一 `(region, zone)` 出现多张即 `DuplicateZoneBlueprint`；没有任何匹配时返回 `EmptyDirectory(dir)`（不回退为空白布局）。
- `load_blueprints_by_region(specs)`：支持单文件、目录、通配符 `*`/`?` 展开与去重；每个被选中的文件必须显式声明 `requirements.intended`，否则 `MissingIntendedScope`；跨地区按 `RegionId` 分组并按目录顺序返回。
- `LoadedRegionBlueprints::to_save()`：对每个基地蓝图使用 `to_test_factory`，返回 `RegionSave::from_bases`，`runtime = None`（冷启动态）。
- `to_complete_save()`：先创建包含全部工业基地的空白 `RegionSave`（每座基地预置居中的协议核心/次级核心）；对有蓝图的基地移除默认核心再应用 `WithRequirements`；没有蓝图的基地保留默认核心。此流程用于“蓝图开局”。

CLI 的多文件/通配符蓝图工具、`GameRuntime::create_save` 的蓝图种子都走这里的装配；不会按文件名或所在目录猜测地区。

---

## 五、静态工厂校验（`aic-sim::factory_validate`）

`factory_validate(base: &BaseAreaDef, factory: &BaseFactory) -> ValidationReport`。`ValidationReport` 含基地规格、占用与传送带/管道格数、按 `BuildingId` 汇总的实建 BOM、额定总耗电、结构化 `issues`（`IssueSeverity::{Error, Warning}`、`IssueCode::{Boundary, Overlap, Power, Port, Path, Limit, Config}`、`cells` 坐标与中文消息）。

### 1. 基础与配置

- 每台建筑旋转必须为 `0/90/180/270`。
- `belt` / `pipe` 是连续路径原型，不属于可摆放建筑：出现在蓝图 `placement.buildings` 时结构校验报 `PathPrototypeInPlacement`，出现在 `BaseFactory.buildings` 时静态校验报 `Config`，必须写入 `belts` / `pipes` 的 `PathSegment`。`VirtualFormation` 的 1×1 阵列占位原型同样不可摆放，阵列区由明晦炉 / 分影明晦炉的配置生成。
- 每个建筑由 `resolve_building_mode` 选出合法模式：默认模式或兼容模式；非法模式为错误。
- 建筑占地按旋转后的 `fw × fh` 检查是否超出基地 `width × height`（`Boundary`）。
- 设备按碰撞高度范围判断同格冲突：同格两个设备的高度范围有交集即报 `Overlap`。管道与管道准入口只占高度 3，可跨越只占高度 1 的传送带、仓储存取线等；占据 1~3 的设备（含带支架的管道功能件）会与它们冲突。
- 自建存取线基地始终校验存取线依赖：基段外沿须经四邻接的基段递归连回至少一个源桩；存货口/取货口须用传输端口对侧的背部贴合已连通的源桩或基段；缺失组件、断链、仅斜角或非背部接触均报 `Path` 错误。
- 地区 `supports_pipes == false`（四号谷地）时，所有管道层建筑与暗管角色直接报 `Config` 错误。
- `disabled` / `storage_mode` / `item` / `rate` / `limit` / `outputs` / `projections` / `auto_clear` / `initial_items` / `source` / `sink` 等字段是否允许、取值是否合法由建筑角色与 `BuildingDef` 校验；例如只有 `ProtocolStash` 可用 `storage_mode`，只有可配置输出口可出现在 `outputs`，相位配置只能给明晦/分影炉，外部 `source`/`sink` 只能给支持边界接口的设备。
- 地区与基地的 `building_limits` 与建筑兼容性等超限情况报 `Limit`/`Config`。
- 仅作属性记录的 `BuildingDef.placement`（基地/野外）当前不参与上述边界校验；校验只按基地矩阵范围。

### 2. 供电与端口

- 枚举供电设施的空间覆盖（供电桩 `12×12` 相交即计入；协议核心等 `BaseSupply` 的基础供电按区域口径处理）。
- 标记为耗电（`Consumer`）且启用（`!disabled`）的建筑如果不在任何供电覆盖内，报 `Power` 错误并计入供电需求；手动关闭耗电建筑不计入耗电。
- 对每个物理端口按通道类型、模式可用性、建筑角色验证配置，并在半格位置（含旋转）建立端点映射；同一对接口必须同时存在可连接的对面端口，否则报 `Port` 或 `Path` 错误。
- 物流路径 `PathSegment` 展开为逐格坐标：连续相邻、正交拐点、无交叉、不掉头、与建筑端口对齐；非法路径报 `Path`；同层路径之间、路径与设备端口的占用冲突报 `Overlap`。
- 暗管配对列表中的两端必须分别是有效的入口与出口建筑坐标；未列入配对的出口若配置了 `source` 则作为外部供料端，未配对的入口若配置了 `sink` 则作为外部排放端，不要求成对出现。
- 传送带通道只能配置固态物品，管道只接受液/气态；端口过滤、外部供料物态或机制不符会报 `Config`/`Port`。
- 固定约束：协议核心在所有基地常量中为常驻设施，不可由蓝图新增或删除；普通蓝图结构校验同样禁止核心出现在 `placement`。

### 3. 报告的使用位置

- CLI `bp check` 输出每个基地的检查结果，带坐标的问题直接可见。
- 蓝图详情的 `validation`：只有当蓝图声明了合法 `intended` 时，才在该基地规格上把 `to_test_factory` 的结果跑一次校验作为参考；未声明则不给报告。
- 实时会话加载时对每个地区执行 `RegionSave::validate`；有校验错误则加载失败（`load_from_snapshot` 返回字符串错误）。

---

## 六、蓝图缓存与 HTTP 接口

`aic-game::BlueprintCache` 维护两个来源的平铺列表缓存：

- `builtin`：`<data_dir>/blueprints/builtin/`
- `user`：`<data_dir>/blueprints/user/`

缓存键为 `(source, dir)`，版本指纹由目录内所有 `.json` 的名称、字节数与修改时间计算（FNV-1a 64 位）。目录变化自动重扫；单张 JSON 损坏只降级该条 `BlueprintSummary { valid: false, error }`，不影响其余。`clear()` 在数据恢复、用户蓝图保存/删除后调用。

HTTP（`aic-server/src/routes/blueprints.rs`）：

| 方法/路径 | 作用 |
| :--- | :--- |
| `GET /api/blueprints` | 合并 `user` + `builtin` 的平铺摘要列表 |
| `GET /api/blueprints/{source}/{id}` | 读完整 `Blueprint`、包围盒、`to_test_factory` 预览工厂、可选参考校验 |
| `POST /api/blueprints/user` | 请求 `{ id?: String, blueprint: Blueprint }`；结构校验通过后用 `atomic_write_string` 写入 `blueprints/user/<id>.json`；无 id 时用 `bp_<毫秒>`（同毫秒冲突时追加 `_<序号>`）；清空缓存并返回摘要 |
| `DELETE /api/blueprints/user/{id}` | 删除用户蓝图并清缓存；内置不可删 |

用户蓝图保存前不会按基地规格做完整校验（允许保存未适配某基地的通用模块）；完整校验在蓝图详情/校验入口按需要执行。

---

## 七、相关文件

- 实现：`crates/aic-blueprint/src/model/{document,geometry,validate}.rs`、`ops/{capture,mod}.rs`、`scenario.rs`。
- 静态校验：`crates/aic-sim/src/factory/{schema,grid,geometry,validate}.rs`。
- 蓝图目录缓存：`crates/aic-game/src/library.rs`。
- 玩法说明：建筑端口与范围见 [../game/02-buildings.md](../game/02-buildings.md)；蓝图在游戏流程中的位置见 [../game/00-overview.md](../game/00-overview.md)。
