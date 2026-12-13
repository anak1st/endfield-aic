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
│   ├── presets.rs                # 通用物品构造预设与燃料常量
│   ├── natural_resource.rs       # 自然资源
│   ├── industrial_product.rs     # 工业产物
│   ├── usable_item.rs            # 可用道具
│   └── functional_item.rs        # 功能道具（调度券等）
├── buildings/                    # 【建筑领域】内聚 ID、Schema 与官方 8 大分类表
│   ├── mod.rs                    # 汇总 `BUILDING_GROUPS` 与端口/模式构造辅助
│   ├── id.rs                     # `BuildingId` 强类型枚举
│   ├── schema.rs                 # `BuildingDef`、`BuildingCategory`、`BuildingMode`、`PortDef`、`OverflowPolicy`、`EnvironmentCoverage`
│   ├── presets.rs                # 通用建筑端口/覆盖/运行模式预设构造辅助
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
│   ├── composites.rs             # 内置标准组合配方表（如旱地/水培作物自循环、明晦衡阵列组合）
│   ├── formations.rs             # 5×5 明/晦/衡阵列原地转化静态映射表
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

### 3. `crates/aic-sim`（✅ 核心已打通 · 地区存档、基地实体校验与离散仿真内核，不依赖蓝图插件）
职责：**地区存档（`RegionSave`）管理、基地实景（`BaseFactory`）空间展开与校验 + 固定步长「存档 → 存档」离散仿真**。与蓝图插件及 CLI/TUI/Web 展示完全解耦。

```text
crates/aic-sim/src/
├── lib.rs              # 仿真入口：地区存档流水线、实景校验、空间快照、拓扑编译与推演运行
├── error.rs            # 工厂与仿真错误类型（越界、碰撞、端口不匹配、非法参数等）
├── save/               # 地区工业存档与鲁棒恢复引擎（存档 -> 存档核心闭环）
│   ├── mod.rs          # RegionSave 统一方法（validate / inspect / compile / simulate*）
│   ├── schema.rs       # RegionSave、WorldSnapshot、SaveSummary 与 JSON 读写
│   └── restore.rs      # 物理运行态拍摄与面向编辑后存档的按锚点鲁棒恢复清洗
├── factory/            # 基地实体工厂领域模块（手摆或蓝图落位后的真实建设状态）
│   ├── mod.rs          # 模块路由与公开导出
│   ├── schema.rs       # BaseFactory、BuildingPlacement、PathSegment 与 ValidationReport
│   ├── geometry.rs     # 2D 网格旋转变换、正交路径展开、共享供电/端口判定与覆盖范围匹配
│   ├── grid.rs         # 2D 双层空间展开快照（BaseGrid）与联合检查入口（factory_inspect）
│   └── validate.rs     # 双层空间碰撞、供电覆盖、开关合法性、端口对接与地区规格静态校验
├── compiler/           # 多基地网格拓扑编译器（冷路径一次性拍平为紧凑整数索引表）
│   ├── mod.rs          # 模块路由与公开导出
│   ├── schema.rs       # 编译后扁平拓扑数据结构（节点坐标锚点、设备、暗管、投影区、调度动作）
│   ├── devices.rs      # 常规建筑与状态设备的端口展开、行为原型编译及配方白名单构建
│   ├── wiring.rs       # 地区/基地编译编排、路径段与桥接解析、端口面贴合连线与空间绑定
│   └── schedule.rs     # 逆拓扑推拉分层调度表（Kahn 下游优先分层与闭环回边补偿）
├── world.rs            # 纯物理运行态世界（与观测统计窗口解耦）及 1/6 余数资源配额池
├── tick/               # 2Hz 固定步长三阶段离散步进引擎（不感知预热）
│   ├── mod.rs          # Tick 三阶段调度器与满仓边界策略编排
│   ├── begin.rs        # Phase A：资源配额、实时电网校验、暗管传输、冷却与配方结算、反应池阻塞清槽
│   ├── transfer.rs     # Phase B：逆拓扑推拉分层物流调度、路径段内移、汇流 Pull 与设备 Push
│   └── finish.rs       # Phase C：激活续期、空转锁料开机、10s 储存箱积压上传与 5×5 阵列转化
└── metrics.rs          # 稳态观测窗口速率统计、设备利用率与断电/爆仓/恢复诊断报告
```

---

### 4. `crates/aic-blueprint`（✅ 已完成 · 独立蓝图插件层，依赖 `aic-data` / `aic-sim`）
职责：**游戏蓝图插件能力**（可框选、可旋转、可粘贴落位成基地或初始存档、可保存分享，与基地实景与仿真本体单向解耦）。

```text
crates/aic-blueprint/src/
├── lib.rs              # 插件顶层重导出
├── error.rs            # 蓝图读写、解析与几何变换强类型中文错误
├── schema.rs           # 相对坐标 Blueprint、包围盒、归一化、0/90/180/270° 旋转与 BOM 汇总
├── ops.rs              # 与 BaseFactory 的桥接：stamp（旋转平移落位）与 capture（框选矩形提取）
└── io.rs               # 单文件与地区蓝图目录自动加载、排序与落位装配为 RegionSave
```

---

### 5. `crates/aic-cli`（✅ 已实现 `data` / `plan` / `blueprint(bp)` / `sim` · 命令行与后续 TUI 交互层）
职责：**参数解析、配置加载、纯渲染输出与统一落盘**，不包含核心计算逻辑。

```text
crates/aic-cli/src/
├── main.rs             # 程序入口：初始化日志、解析 CLI 参数并分发命令
├── cli.rs              # clap 子命令、ValueEnum 与 duration/crop 解析器（data / plan / blueprint(bp) / sim）
├── config.rs           # TOML 规划配置解析（支持中英文名称混写，统一转为强类型 PlanRequest）
├── output.rs           # 统一 stdout / -o 文件文本输出收口
├── commands/           # 薄调度层
│   ├── mod.rs
│   ├── data.rs         # ✅ aic data：查询内置物品、建筑、配方与地区预设
│   ├── plan.rs         # ✅ aic plan <CONFIG>：读取场景文件，渲染统一多树与稳态报表
│   ├── blueprint/      # ✅ aic blueprint（短别名 bp）：加载蓝图装配为 RegionSave 后复用 sim 流水线
│   │   └── mod.rs      # 路由 check / preview / to-save / sim
│   └── sim/            # ✅ aic sim：直接面向 RegionSave 的纯存档驱动流水线
│       ├── mod.rs      # 路由 run / check / preview / info
│       ├── check.rs    # 静态校验流水线
│       ├── preview.rs  # 逐张纵向终端预览流水线
│       ├── run.rs      # 存档 -> 存档 2Hz 离散仿真推演流水线
│       └── info.rs     # 地区存档状态概览查看
├── render/             # 无框线多列输出与终端可视化纯渲染层
│   ├── mod.rs
│   ├── fmt.rs          # 公共枚举中文化与状态/时长格式化
│   ├── columns.rs      # ✅ 基于 unicode-width 的无框线多列对齐排版器
│   ├── progress.rs     # ✅ 交互式 stderr 仿真进度条
│   ├── data_tables.rs  # ✅ 内置游戏数据四张表渲染
│   ├── tree.rs         # ✅ 统一多列对齐依赖树与底部稳态/BOM/资源/功耗/告警报表渲染
│   ├── check_report.rs # ✅ 静态校验汇总表与诊断报告渲染
│   ├── sim_report.rs   # ✅ 离散仿真验厂报告与存档概览渲染
│   └── factory_map/    # ✅ 基地 2D 双层网格终端预览（mod / palette / full / crop）
```

---

### 6. `crates/aic-server`（✅ 只读领域接口已落地 · 极薄 HTTP 服务层，依赖 `aic-data` / `aic-blueprint` / `aic-sim` / `axum`）
职责：**将核心 crate 的原生领域结构直接序列化并暴露为 HTTP 接口**，围绕单一可读写根目录 `data_dir` 工作，并可选通过 `--web-dir` 托管前端静态产物；不持有前端贴图资源，也不构造与视图强耦合的渲染快照。

```text
crates/aic-server/src/
├── main.rs             # 命令行启动入口（--host / --port / --data-dir / --web-dir 与优雅停机）
├── lib.rs              # AppState、纯 API 路由与带 SPA 回退的静态托管装配及接口单测
├── error.rs            # HTTP 语义错误类型（400 / 404 / 500 JSON 响应）
└── routes/
    ├── mod.rs          # `/api/*` 路由表与 `/api/health` 存活探针
    ├── catalog.rs      # `GET /api/catalog`：全量物品、建筑、配方与地区静态定义
    └── blueprints.rs   # `GET /api/blueprints` 与 `GET /api/blueprints/{region}`
```

---

### 7. `web/`（✅ 2D 俯视蓝图检视器与素材图鉴已落地 · React 19 + PixiJS 8 前端）
职责：**纯客户端领域几何推导、静态拓扑追踪与按功能模块分层的工作台前端**，通过统一的 `BaseViewportProps` 视口契约隔离底层渲染引擎。

```text
web/src/
├── Main.tsx                    # 挂载入口
├── App.tsx                     # 应用壳层（一级视图交叉淡入与全局快捷键）
├── engine/                     # PixiJS 视口渲染（camera / interaction / tween / layers / sprites / preview）
├── domain/                     # 与视口引擎无关的纯领域推导层（types / geometry / topology / recipes / palette / catalog / api / simBuffer）
├── features/                   # 跨页面复用的业务视图切片（当前 recipe/，准入规则见下）
├── shell/                      # 顶栏、底栏与全局工作台状态（workspaceStore）
├── pages/                      # 一级视图页面（blueprint/ 蓝图检视、gallery/ 素材图鉴）
└── ui/                         # 无业务基础 UI 原语（控件尺寸、间距与交互档位在此统一提供）
```

命名约定：组件文件当前采用 PascalCase 并与导出组件同名，纯逻辑模块采用 camelCase；如需调整，先对齐口径再统一替换。

目录归属取向：`domain/` 只放不依赖 React 的纯逻辑；`features/<name>/` 优先在「两个及以上页面消费者 + 内部多组件或自身状态」同时成立时建立，依赖方向建议保持 `features → domain + ui`、`pages → features`；单页面专用视图留在对应 `pages/` 子目录，不预建空目录。以上为当前阶段取向，随演进可调整；候选切片（运行态控制、存档库、指标图表）与归档位置见 [04-runtime-boundary.md](./04-runtime-boundary.md)。

---

### 8. `desktop/`（✅ 独立 Tauri 2 桌面交付壳，排除于主 Rust 工作区之外）
职责：**将进程内 `aic-server` + `web/dist` 前端 + 随附 `aic-cli` / `aic-server` 可执行文件打包为跨平台桌面安装包**，通过根 `Cargo.toml` 的 `exclude = ["desktop"]` 避免将平台系统库依赖带入主工作区。跨子包构建顺序统一由根目录 `justfile` 编排，子包仅编译自身，`stage-bin.mjs` 仅负责跨平台搬运二进制。

```text
desktop/
├── Cargo.toml / tauri.conf.json    # Tauri 2 独立工程与打包/资源/externalBin 配置
├── src/main.rs                     # 开发态直读仓库数据与前端；安装态初始化 app_data_dir 并内嵌启动 aic-server
├── icons/                          # 应用图标：Windows/Linux 由根 scripts/make_icons.py 生成，macOS 沿用 1024 母版
├── scripts/stage-bin.mjs           # 纯跨平台搬运脚本：按宿主 target triple 复制 aic-cli / aic-server 至 bin/
└── README.md                       # 各平台编译前置环境、just 编排命令、安装包路径与 data_dir 说明
```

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

### 流水线 B：蓝图落位、地区存档与「存档 → 存档」离散仿真

```text
1. 输入装配 (aic-blueprint::io 或 RegionSave::from_file)
   通过蓝图插件加载并落位装配为初始 RegionSave（tick = 0），或直接读取已有地区存档 JSON
       │
       ▼
2. 空间展开与校验 (RegionSave::validate / inspect → aic-sim::factory)
   复用同源供电与几何判定规则，一次性产出双层空间快照 BaseGrid 与 ValidationReport
       │
       ▼
3. 拓扑编译与鲁棒恢复 (RegionSave::compile + save::restore)
   将多基地 2D 网格拍平为带语义坐标锚点的紧凑整数索引表；
   若存档携带历史运行态快照，按锚点无损恢复（遇到手工编辑造成的溢出或非法物品时自动清洗并记录告警）
       │
       ▼
4. 固定步长三阶段推演循环 · 与预热完全解耦 (aic-sim::tick)
   每拍 0.5s 仅推进纯粹物理世界（Phase A 结算与配额 → Phase B 逆拓扑推拉物流 → Phase C 开机与区域规则）；
   预热仅控制外部观测窗口何时重置采样，不影响物理轨迹或导出存档
       │
       ▼
5. 导出新存档与稳态检测报告 (save::restore::capture + aic-sim::metrics)
   拍摄推进后的完整 WorldSnapshot 写出新 RegionSave（支持断点续跑）；
   按观测窗口产出稳态吞吐、设备利用率与诊断报告，经 aic-cli::render 与 output 统一呈现
```

---

### 流水线 C：Web 2D 蓝图检视与独立桌面零双轨交付

```text
1. 服务启动 (aic-server 独立进程 或 desktop 进程内 127.0.0.1:0)
   绑定统一可读写 data_dir（安装态首次自动从随包蓝图初始化），暴露 `/api/*` 并可选托管 `web/dist`
       │
       ▼
2. 领域拉取 (web/src/domain/api.ts → workspaceStore)
   拉取原生静态目录 `/api/catalog` 与地区装配存档 `/api/blueprints/{region}`（含 `ValidationReport`）
       │
       ▼
3. 前端领域解析 (web/src/domain/geometry.ts + topology.ts + recipes.ts)
   依据原生建筑尺寸、旋转、端口、覆盖范围与折线段构建 `ResolvedBaseLayout` 与 `StaticTopology`
       │
       ▼
4. 可替换视口渲染 (web/src/engine/types.ts → engine/TopDownViewport.tsx)
   PixiJS 8 分层绘制地面/管道/端口/电力/环境与链路高亮，并预留 `dynamicLayer` + `simFrameBuffer` 承接后续 2Hz 实时推演
```

---

### 三条流水线的闭环联动

```text
规划 (aic plan plans/<场景>.toml)         → 产出统一依赖多树、稳态速率与设备 BOM
        ↓
摆放 (blueprints/<地区>/<区域>.json)       → 按 BOM 将建筑与物流线落位为可复用蓝图
        ↓
检视/校验 (aic bp check/preview 或 Web/Desktop 2D 俯视检视器)
                                          → 静态检查冲突与供电；终端分图预览或浏览器/桌面端交互检视
        ↓
建档 (aic bp to-save <路径> -o init.json) → 将蓝图落位生成初始地区存档（tick = 0）
        ↓
推演 (aic sim run init.json --save-out next.json / aic bp sim <路径>)
                                          → 存档 → 存档确定性 2Hz 推演与稳态检测，支持随时断点续跑
```
