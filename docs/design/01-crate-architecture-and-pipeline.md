# 子包结构设计与核心业务流水线

> **设计原则**：文档与内核架构只定义**职责边界与通用机制类别**，不在架构或引擎逻辑中硬编码某一条具体配方公式、固定数值或特例设备。所有具体数值、比例、上限与规则参数均收口在 `aic-data` 数据层，随时可修正与扩展。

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
│   └── by_building/              # 按具体设备本身拆分的配方静态表（一设备一文件）
└── regions/                      # 【地区与基地领域】内聚 ID、Schema 与各地区独立预设
    ├── mod.rs                    # 汇总 `REGIONS`（先四号谷地，后武陵）
    ├── id.rs                     # `RegionId` 强类型枚举
    ├── schema.rs                 # `RegionDef`、`BaseAreaDef`、`BaseKind`、`WarehouseBusSpec`
    ├── valley_iv.rs              # 四号谷地预设（资源上限 + 1+3 工业基地与界外全覆盖存取线）
    └── wuling.rs                 # 武陵预设（资源上限 + 5 座工业基地、自建源桩/基段上限与管道上限）
```

---

### 2. `crates/aic-planner`（⏳ Phase 1b 下一步 · 静态产线规划器，依赖 `aic-data` / `serde` / `thiserror`）
职责：**确定性、白盒、可自定义配方的产线配平与依赖图生成**。

```text
crates/aic-planner/src/
├── lib.rs              # 规划入口：PlanRequest → PlanResult
├── error.rs            # 规划错误类型（未知目标、无可用配方、配置冲突、闭环不收敛等）
├── request.rs          # 规划请求模型（地区预设、目标产物与速率、用户自定义配方选择/排序/禁用、上限覆写）
├── resolver.rs         # 优先级需求展开器：按配方优先级链分配需求，处理单类设备/配额上限截断并向下一顺位回退
├── cycle.rs            # 副产物与闭环处理器：处理多产物副产抵扣、循环依赖检测（DFS）与回流闭环收敛
├── environment.rs      # 附加消耗核算器：统一处理“固定激活消耗类”、“区域覆盖环境设备类”的台数与附加原料核算
├── graph.rs            # 轻量依赖图：汇总节点与流量边、拓扑分层、面向树形展示的共享/环路折叠标记
└── report.rs           # 规划结果模型（依赖树、设备清单 BOM、源头原料与上限占比、告警汇总）
```

---

### 3. `crates/aic-sim`（⏳ Phase 2 · 2D 网格摆放与离散仿真内核，依赖 `aic-data` / `serde` / `thiserror` / `tracing`）
职责：**真实空间校验 + 固定步长离散仿真**。与 CLI/TUI/Web 展示完全解耦。

```text
crates/aic-sim/src/
├── lib.rs              # 仿真入口：布局校验 → 拓扑编译 → 推进运行 → 产出诊断报告
├── error.rs            # 布局与仿真错误类型（越界、碰撞、端口不匹配、非法参数等）
├── layout/             # 声明式布局模型（与 TOML/JSON 布局文件一一对应）
│   ├── mod.rs          # 多基地布局顶层描述（基地列表、共享仓库初值、地区规则引用）
│   ├── placement.rs    # 建筑摆放实例（坐标、朝向、绑定配方、限流器等设备参数）
│   ├── routing.rs      # 物流线路径描述（传送带/管道/分合流/跨线桥，支持折线展开为逐格槽位）
│   └── validate.rs     # 静态校验器（碰撞越界、外圈端口/数量限制、物流端口对接、供电覆盖、空间利用率）
├── compiler.rs         # 拓扑编译器：将 2D 网格拍平为紧凑整数索引表，预计算端口连线与环境覆盖目标清单
├── world.rs            # 运行态世界（扁平数组存储：机器状态机、槽位内容、轮询游标、共享总仓、精确余数资源池）
├── tick/               # 固定步长离散步进引擎
│   ├── mod.rs          # Tick 调度器与可配置满仓边界策略开关
│   ├── begin.rs        # Phase A：周期性有限资源注入、准入口限流窗口刷新、配方进度推进与激活消耗扣除
│   ├── transfer.rs     # 物流搬运引擎：处理优先级分组仲裁、同组轮询均分与背压溢出
│   ├── finish.rs       # Phase B：空转设备锁料开机、输出阻塞与溢流销毁类机制、周期性环境扫描与原地转化类机制
│   └── power.rs        # 电网供需核算、发电消耗与欠压/跳闸判定
└── metrics.rs          # 滑动窗口稳态速率统计、仓库水位追踪、堵料/死锁诊断及与规划理论值的对比 diff
```

---

### 4. `crates/aic-cli`（🚧 Phase 1a 已完成 `data` 与 `columns.rs` · 命令行 + `ratatui` TUI 交互层）
职责：**参数解析、文件读写、无框线多列排版与交互终端界面**，不包含核心计算逻辑。

```text
crates/aic-cli/src/
├── main.rs             # 程序入口：初始化日志、解析 CLI 参数并分发命令
├── cli.rs              # clap 子命令与选项定义（data / plan / layout / sim / tui）
├── config.rs           # TOML/JSON 场景与布局文件读写（统一跨平台路径与 UTF-8）
├── commands/           # 各子命令调度器
│   ├── mod.rs
│   ├── data.rs         # aic data：查询内置物品、配方、建筑端口与地区配置
│   ├── plan.rs         # aic plan：调用规划器、支持自定义配方覆盖、展示或导出规划结果
│   ├── layout.rs       # aic layout：静态校验布局并输出 2D 终端字符画预览
│   └── sim.rs          # aic sim：运行离散仿真压测，支持与规划结果做理论对照
├── render/             # 无边框多列清爽输出层
│   ├── mod.rs
│   ├── columns.rs      # 基于 unicode-width 的无框线多列对齐排版器（兼容中英文宽字符）
│   ├── tree.rs         # 自研多列对齐依赖树渲染器（左树结构 + 右侧数据列 + 循环/共享折叠 + ASCII 降级）
│   ├── ascii_map.rs    # 2D 网格布局与异常状态终端字符画预览
│   └── export.rs       # JSON / Mermaid / DOT 结构化导出
└── tui/                # ratatui 交互式终端界面
    ├── mod.rs          # 终端会话生命周期保护与跨平台键盘事件循环
    ├── app.rs          # TUI 状态管理（视图切换、选中节点、仿真倍速与暂停控制）
    ├── plan_view.rs    # 交互式多列依赖树浏览器（展开/折叠、实时切换配方重算）
    └── sim_view.rs     # 交互式仿真面板（2D 网格视图、实时速率、仓库水位与阻塞告警）
```

---

### 5. `crates/aic-server`（阶段 3 启用，当前空占位）
- 后期按 `routes/`（Axum REST）、`ws/`（实时仿真推送）、`db/`（SQLx 内置 SQLite 存档）组织，薄封装上述 3 个核心 crate，不重复实现业务逻辑。

---

## 二、核心业务流水线

### 流水线 A：静态产线规划与依赖树

```text
1. 输入装配 (aic-cli)
   收集目标产物速率、地区预设、以及用户自定义的配方选择/排序/禁用覆写
       │
       ▼
2. 规则合并 (aic-planner::request)
   加载 aic-data 中的默认配方优先级链与地区限制，合并用户覆写规则
       │
       ▼
3. 优先级展开与上限截断 (aic-planner::resolver)
   按需求队列逐层展开：优先使用高顺位配方；触碰单类设备或配额上限时截断，将剩余缺口回退至下一顺位；触达源头采集项则停止
       │
       ▼
4. 副产物与闭环收敛 (aic-planner::cycle)
   统一处理多产物配方的副产抵扣与材料回流闭环：通过环检测与迭代收敛求出稳态流量（若环路不可收敛则返回明确诊断）
       │
       ▼
5. 附加机制核算 (aic-planner::environment)
   统一处理带有“固定激活消耗（activation_inputs）”属性的激活设备，以及“区域覆盖类环境设备”的台数换算与附加原料回灌
       │
       ▼
6. 依赖图整理与报告生成 (aic-planner::graph + report)
   拓扑分层 → 生成树形展开视图并标记共享/环路节点 → 汇总设备清单、能源消耗、源头原料占比与超限告警
       │
       ▼
7. 多形态输出 (aic-cli::render / tui)
   无框线多列依赖树 │ 对齐汇总清单 │ JSON（供仿真对比） │ Mermaid / DOT │ ratatui 交互浏览
```

---

### 流水线 B：真实摆放与离散仿真验厂

```text
1. 布局加载与静态校验 (aic-sim::layout)
   解析声明式布局 → 展开物流路径 → 校验空间碰撞、边界与外圈约束、港口/端口对接及供电覆盖，并统计空间利用率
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
规划 (aic plan)          → 产出依赖树、机器 BOM 与理论基准 (plan.json)
        ↓
摆放 (layout.toml)       → 按 BOM 将建筑与物流线实际落位到基地网格
        ↓
校验 (aic layout)        → 静态检查空间冲突、端口错接、供电覆盖与空间压缩率
        ↓
验厂 (aic sim --compare) → 快进压测背压/限流/爆仓，并与理论基准 diff 定位瓶颈
```
