# 子包结构设计与核心业务流水线

> **设计思路**：文档与内核架构聚焦**职责边界与通用机制类别**，具体数值、比例、上限与规则参数统一收口在 `aic-data` 数据层，方便随时修正与扩展。

---

## 一、各子包文件结构与职责边界

### 1. `crates/aic-data`（✅ 已完成 · 内置静态数据底座，仅依赖 `serde`）
职责：**单一事实来源**。以强类型 Rust 代码定义数据模型与静态表，不含调度或仿真算法。

```text
crates/aic-data/src/
├── lib.rs                        # Crate 入口与顶层统一重导出（外部统一通过 `aic_data::*` 访问）
├── common.rs                     # 跨领域基础值类型与 ID 宏（`GameVersion`、`Direction`、`ItemAmount`、`RateAmount`）
├── catalog.rs                    # 只读查询目录 `Catalog` 与全局单例 `CATALOG`
├── tests.rs                      # 编译测试期全量完整性、端口合法性与版本排序自检
├── items/                        # 【物品领域】内聚 ID、Schema 与官方 4 大分类表
│   ├── mod.rs                    # 汇总 `ITEM_GROUPS` 与内部构造辅助
│   ├── id.rs                     # `ItemId` 强类型枚举
│   ├── schema.rs                 # `ItemDef`、`ItemMatter`、`ItemCategory`
│   ├── natural_resource.rs       # 自然资源
│   ├── industrial_product.rs     # 工业产物
│   ├── usable_item.rs            # 可用道具
│   └── functional_item.rs        # 功能道具（调度券等）
├── buildings/                    # 【建筑领域】内聚 ID、Schema 与官方 8 大分类表
│   ├── mod.rs                    # 汇总 `BUILDING_GROUPS` 与端口/模式构造辅助
│   ├── id.rs                     # `BuildingId` 强类型枚举
│   ├── schema.rs                 # `BuildingDef`、`BuildingCategory`、`BuildingMode`、`PortDef`、`OverflowPolicy`、`EnvironmentCoverage`
│   ├── logistics.rs              # 物流设备
│   ├── resource_extraction.rs    # 资源开采
│   ├── warehouse.rs              # 仓库存取
│   ├── basic_production.rs       # 基础生产
│   ├── advanced_manufacturing.rs # 合成制造
│   ├── power.rs                  # 电力供应
│   └── functional.rs             # 功能设备（战斗辅助保留枚举扩展位）
├── recipes/                      # 【配方与优先级领域】内聚 ID、Schema、默认优先级与按设备拆分表
│   ├── mod.rs                    # 汇总 `RECIPE_GROUPS` 与公开重导出
│   ├── id.rs                     # `RecipeId` 强类型枚举
│   ├── schema.rs                 # `RecipeDef`、`RecipeKind`、`EnvironmentKind`、`EnvironmentRequirement`、`PriorityRule`
│   ├── priorities.rs             # 显式默认配方优先级链（运行时可被用户配置覆盖）
│   └── machines/                 # 按具体设备本身拆分的配方静态表（一设备一文件）
└── regions/                      # 【地区与基地领域】内聚 ID、Schema 与各地区独立预设
    ├── mod.rs                    # 汇总 `REGIONS`（先四号谷地，后武陵）
    ├── id.rs                     # `RegionId` 强类型枚举
    ├── schema.rs                 # `RegionDef`、`BaseAreaDef`、`BaseKind`、`WarehouseBusSpec`
    ├── valley_iv.rs              # 四号谷地预设（资源上限 + 1+3 工业基地与界外全覆盖存取线）
    └── wuling.rs                 # 武陵预设（资源上限 + 5 座工业基地、自建源桩/基段上限与管道上限）
```

---

### 2. `crates/aic-planner`（✅ 已完成 · 静态产线规划器，依赖 `aic-data` / `serde` / `thiserror`）
职责：**确定性、白盒、可自定义配方与中间产物控产的产线配平与统一多树生成**。

```text
crates/aic-planner/src/
├── lib.rs              # 规划入口：PlanRequest → PlanResult
├── error.rs            # 规划错误类型（空目标、非法速率、无可用配方、闭环不收敛等）
├── request.rs          # 规划请求模型（地区、净目标、中间产物总产速控制、配方覆写/禁用、外部直供、上限覆写）
├── resolver.rs         # 两层不动点收敛求解器：优先级展开、建筑上限截断回退、副产抵扣回收与控产余缺核算
├── cycle.rs            # 循环依赖检测（DFS）与闭环路径诊断描述
├── environment.rs      # 附加消耗核算器：固定激活消耗与区域覆盖环境发射设备的台数及维持原料核算
├── graph.rs            # 轻量依赖图（Kahn 拓扑分层）与统一多树构建器（共享中间产物独立成树、`(*)`/`(↻)` 折叠）
└── report.rs           # 规划结果模型（统一多树、物品稳态速率、活跃配方、设备 BOM、源头资源占比、净副产、电网功耗与告警）
```

---

### 3. `crates/aic-sim`（✅ 核心已打通 · 基地实体工厂校验与离散仿真内核，不依赖蓝图插件）
职责：**基地实景（`BaseFactory`）空间展开与校验 + 固定步长离散仿真**。与蓝图插件及 CLI/TUI/Web 展示完全解耦。

```text
crates/aic-sim/src/
├── lib.rs              # 仿真入口：实景校验 → 空间快照 → 拓扑编译 → 推进运行 → 产出诊断报告
├── error.rs            # 工厂与仿真错误类型（越界、碰撞、端口不匹配、非法参数等）
├── factory/            # 基地实体工厂领域模块（手摆或蓝图落位后的真实建设状态）
│   ├── mod.rs          # 模块路由与公开导出
│   ├── schema.rs       # BaseFactory、BuildingPlacement、PathSegment 与 ValidationReport
│   ├── geometry.rs     # 2D 网格旋转变换、正交路径展开与声明式覆盖范围几何匹配
│   ├── grid.rs         # 2D 双层空间展开快照（BaseGrid：地面/管道/供电/异常格，供预览与可视化复用）
│   └── validate.rs     # 双层空间碰撞、供电覆盖、开关合法性、端口对接与地区规格静态校验
├── compiler/           # 多基地网格拓扑编译器（冷路径一次性拍平为紧凑整数索引表）
│   ├── mod.rs          # 模块路由与公开导出
│   ├── schema.rs       # 编译后扁平拓扑数据结构（节点、设备、暗管、投影区、调度动作）
│   ├── devices.rs      # 常规建筑与状态设备的端口展开、行为原型编译及配方白名单构建
│   ├── wiring.rs       # 地区/基地编译编排、路径段与桥接解析、端口面贴合连线与空间绑定
│   └── schedule.rs     # 逆拓扑推拉分层调度表（Kahn 下游优先分层与闭环回边补偿）
├── world.rs            # 运行态世界（扁平数组存储：机器状态机、槽位内容、轮询游标、共享总仓、1/6 余数配额池）
├── tick/               # 2Hz 固定步长三阶段离散步进引擎
│   ├── mod.rs          # Tick 三阶段调度器与满仓边界策略编排
│   ├── begin.rs        # Phase A：资源配额、实时电网校验、暗管传输、冷却与配方结算、反应池阻塞清槽
│   ├── transfer.rs     # Phase B：逆拓扑推拉分层物流调度、路径段内移、汇流 Pull 与设备 Push
│   └── finish.rs       # Phase C：激活续期、空转锁料开机、10s 储存箱积压上传与 5×5 阵列转化
└── metrics.rs          # 稳态窗口速率统计、设备利用率与断电/爆仓诊断报告
```

---

### 4. `crates/aic-blueprint`（✅ 已完成 · 独立蓝图插件层，依赖 `aic-data` / `aic-sim`）
职责：**游戏蓝图插件能力**（可框选、可旋转、可粘贴落位、可保存分享，与基地实景与仿真本体单向解耦）。

```text
crates/aic-blueprint/src/
├── lib.rs              # 插件顶层重导出
├── error.rs            # 蓝图读写、解析与几何变换强类型中文错误
├── schema.rs           # 相对坐标 Blueprint、包围盒、归一化、0/90/180/270° 旋转与 BOM 汇总
├── ops.rs              # 与 BaseFactory 的桥接：stamp（旋转平移落位）与 capture（框选矩形提取）
└── io.rs               # 单文件与地区蓝图目录自动加载、地区/基地推断与排序
```

---

### 5. `crates/aic-cli`（✅ 已实现 `data` / `plan` / `blueprint(bp)` · 命令行与后续 TUI 交互层）
职责：**参数解析、配置加载、无框线多列排版与终端逐张蓝图预览**，不包含核心计算逻辑。

```text
crates/aic-cli/src/
├── main.rs             # 程序入口：初始化日志、解析 CLI 参数并分发命令
├── cli.rs              # clap 子命令与参数定义（data / plan / blueprint(bp)）
├── config.rs           # TOML 规划配置解析（支持中英文名称混写，统一转为强类型 PlanRequest）
├── commands/           # 各子命令调度器
│   ├── mod.rs
│   ├── data.rs         # ✅ aic data：查询内置物品、建筑、配方与地区预设
│   ├── plan.rs         # ✅ aic plan <CONFIG>：读取场景文件，渲染统一多树与稳态报表
│   └── blueprint/      # ✅ aic blueprint（短别名 bp）蓝图子命令模块
│       ├── mod.rs      # 路由 check / preview / sim
│       ├── check.rs    # 蓝图落位静态校验与空间汇总
│       ├── preview.rs  # 逐张纵向终端预览（含管道默认分出地面与管道两张独立图）
│       └── sim.rs      # 蓝图落位后调用 aic-sim 纯内核执行 2Hz 离散仿真验厂
├── render/             # 无框线多列输出与终端可视化层
│   ├── mod.rs
│   ├── columns.rs      # ✅ 基于 unicode-width 的无框线多列对齐排版器
│   ├── tree.rs         # ✅ 统一多列对齐依赖树与底部稳态/BOM/资源/功耗/告警报表渲染
│   └── blueprint_map.rs# ✅ 基地 2D 双层网格终端预览（半块彩图、自动分图、局部裁切与 ASCII 降级）
└── tui/                # ⏳ Phase 1c / 2：ratatui 交互式终端界面（规划中）
```

---

### 6. `crates/aic-server`（阶段 3 启用，当前空占位）
- 后期按 `routes/`（Axum REST）、`ws/`（实时仿真推送）、`db/`（SQLx 内置 SQLite 存档）组织，薄封装上述 3 个核心 crate，不重复实现业务逻辑。

---

## 二、核心业务流水线

### 流水线 A：静态产线规划与依赖树

```text
1. 场景加载 (aic-cli::config)
   从 TOML 场景文件解析地区预设、净目标、中间产物总产速控制以及配方/上限覆写
       │
       ▼
2. 规则合并 (aic-planner::request)
   加载 aic-data 中的无环默认配方优先级链与地区限制，合并用户覆写规则
       │
       ▼
3. 两层不动点收敛求解 (aic-planner::resolver + cycle + environment)
   内层同步收敛优先级分配、建筑上限截断回退、副产抵扣回收、控产余缺与正增益闭环；
   外层按实建台数回灌固定激活消耗与环境发射设备维持消耗直至稳态
       │
       ▼
4. 依赖图与统一多树构建 (aic-planner::graph + report)
   Kahn 拓扑分层 → 抽取共享中间产物独立成树并与目标树、环境维持合并为统一多树 →
   汇总物品稳态速率、设备 BOM、源头资源占比、净副产、电网功耗与告警
       │
       ▼
5. 终端渲染 (aic-cli::render::tree)
   无框线多列对齐统一依赖树 + 物品稳态速率 / BOM / 资源 / 副产 / 功耗 / 告警汇总
```

---

### 流水线 B：真实摆放与离散仿真验厂

```text
1. 蓝图加载与落位 / 基地实景校验 (aic-blueprint → aic-sim::factory)
   通过蓝图插件读取并 stamp 落位至 BaseFactory（或直接读取基地实景）→ 展开双层空间快照 BaseGrid → 校验碰撞、存取线、端口对接与供电覆盖
       │
       ▼
2. 网格拓扑编译 · 冷路径一次执行 (aic-sim::compiler)
   将 2D 网格坐标拍平为紧凑整数索引表（槽位表、连线与优先级表、环境设备预计算覆盖名单），消除仿真热路径上的坐标查找
       │
       ▼
3. 固定步长两阶段仿真循环 · 热路径零分配 (aic-sim::tick)
   ┌─ Phase A · beginTick（周期供给 + 状态推进 + 搬运）：
   │   • 到达周期边界时按整数余数机制注入有限源头资源
   │   • 刷新管道准入口限流窗口与电网状态；推进运行中配方的进度与独立激活消耗通道
   │   • 按优先级分组仲裁、同组轮询与背压溢出规则执行物流槽位搬运
   └─ Phase B · finishTick（新开机 + 周期区域规则 + 采样）：
       • 原料齐备的空转设备锁料开机；输出满则进入阻塞态（具溢流销毁属性的设备按规则触发泄洪）
       • 到达周期边界时执行区域覆盖类设备的状态刷新与原地转化类规则
       • 采样出入仓流量与共享总仓水位（支持切换不同满仓边界判定策略做压力测试）
       │
       ▼
4. 稳态诊断与理论对照 (aic-sim::metrics)
   计算滑动窗口稳态吞吐、阻塞排行与仓库趋势；若提供流水线 A 的规划结果，则逐项比对实测与理论差异，定位瓶颈与死锁点
       │
       ▼
5. 终端展示 (aic-cli::render / tui)
   无框线验厂报告 │ 2D 网格字符画预览 │ ratatui 交互式实时监控与单步排查
```

---

### 两条流水线的闭环联动

```text
规划 (aic plan plans/<场景>.toml)     → 产出统一依赖多树、稳态速率与设备 BOM
        ↓
摆放 (blueprints/<地区>/<区域>.json)   → 按 BOM 将建筑与物流线实际落位到基地网格
        ↓
校验 (aic bp check <路径>)            → 静态检查空间冲突、端口错接、供电覆盖与空间占用率
        ↓
预览 (aic bp preview <路径>)          → 终端逐张纵向预览（含管道自动分出地面层与高架管道层）
        ↓
验厂 (aic bp sim <路径>)              → 落位后调用 aic-sim 纯内核压测背压/限流/爆仓，核验稳态吞吐
```
