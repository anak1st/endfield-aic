# endfield-aic 项目规划、工程规范与实施进度

> **定位**：面向《明日方舟：终末地》工业区（AIC）的**产线规划器 + 真实 2D 摆放离散仿真器**。  
> **开发策略**：命令行（CLI）优先落地核心能力 → 复用同一套 Rust 内核暴露 API → 阶段 3 接入 Web 可视化与 2D 俯视沙盒。  
> **工程原则**：主流、积极维护、无明显天花板、具备长期学习价值的技术选型；**核心与 CLI 100% 纯 Rust，服务端内置 SQLite 零外部系统库依赖，三端（macOS / Windows / Linux）开箱即编译**；游戏数据直接以强类型 Rust 代码内置于内核；**文档与代码注释双重保障，所有代码注释、终端输出与错误信息统一使用中文**。

---

## 一、核心目标与两层引擎架构

项目围绕两个互补的目标展开，底层共用同一套**强类型内置数据底座（`aic-data`）**：

1. **目标 1：静态产线规划与依赖树（`aic-planner`，对标 `factoriolab`）**
   - 采用**纯 Rust 确定性优先级规划引擎**：在 `crates/aic-data/src/recipes/priorities.rs` 中显式声明多配方物品的默认优先级链，结合地区设备/资源上限实现可预测的优先分配与上限截断回退（如 `息壤` 优先拉满 `16` 台 `天有洪炉`，缺口再由 `固气转化机` 补足；`壤晶废液` 优先通过 `提纯机` 回收 `惰性壤晶废液` 副产物），同时**支持运行时自由覆盖、重排或禁用任意配方**。
   - 完整处理：上限截断落位、局部副产物回流闭环（纯代码迭代/消元收敛）、独立通道的**激活消耗**（如 `6/min` 息壤气），以及区域覆盖类环境发射设备（如 `气体散布机`、`分影明晦炉`）的台数与维持消耗核算。
   - 输出：**无框线多列对齐依赖树**（支持共享/环路 `(*)` 折叠与 `--ascii` 降级）、设备清单（BOM）、源头原料与上限占比、告警汇总，以及 JSON / Mermaid / DOT 导出。
2. **目标 2：真实摆放设备离散仿真（`aic-sim`，对标实机多基地验厂）**
   - 在 2D 网格上按真实建筑尺寸（`W×H`）、基地边界、仓库存取线约束与物理端口摆放设备、铺设传送带/管道/分合流/管道准入口。
   - 以固定节拍 `dt = 0.5s (2Hz)` 离散推演：物流槽位移动、背压溢出、限流窗口、`10s` 环境投影扫描、原地转化阵列与多基地共享仓库爆仓检测。
   - 与目标 1 打通：将仿真稳态结果与规划器理论解对比，自动暴露堵料、爆仓、缺电与压缩率瓶颈。

```text
                ┌──────────────────────────┐
                │   aic-data (代码内置数据)  │  ← 单一事实来源 (按领域内聚: enum + const + 默认优先级)
                └───────┬──────────┬───────┘
                        │          │
             ┌──────────▼──┐    ┌──▼──────────┐
             │ aic-planner │    │   aic-sim   │
             │ 优先级展开+图 │    │ 2D网格+2Hz  │
             └──────┬──────┘    └──────┬──────┘
                    └────────┬─────────┘
                 ┌───────────┴───────────┐
                 ▼                       ▼
        ┌────────────────┐      ┌────────────────┐
        │    aic-cli     │      │   aic-server   │  (阶段 3: REST + WS + SQLite)
        │  CLI + TUI     │      └───────┬────────┘
        └────────────────┘              ▼
                                ┌────────────────┐
                                │   web (React)  │  (阶段 3: React Flow + PixiJS)
                                └────────────────┘
```

---

## 二、已锁定的工程规范与数据口径（新会话务必遵守）

1. **语言与可读性**：
   - 全仓库**所有代码注释（`//!`、`///`、`//`）、CLI 输出、`thiserror`/`anyhow` 错误文案、测试断言信息**统一使用**中文**，写出优雅且具备文档学习价值的代码。
   - 架构文档与引擎逻辑保持**数据驱动（通用机制分类）**，绝不针对某条具体配方或某个设备写死特判公式。
2. **官方游戏术语与分类口径**：
   - **强类型 ID**：使用清晰语义的官方英文 `snake_case`（如 `sandleaf`、`xiragen`、`inergen`、`forge_of_the_sky`、`pipe_admission`）。
   - **建筑分类（`BuildingCategory`，统一 4 字官方分类）**：`物流设备`、`资源开采`、`仓库存取`、`基础生产`、`合成制造`、`电力供应`、`功能设备`、`战斗辅助`。
   - **物品分类（`ItemCategory`，官方 4 类）**：`自然资源`、`工业产物`、`可用道具`、`功能道具`（如调度券）。
   - **设备模式（`BuildingMode`，官方 4 模式）**：`基础`（`Normal`）、`固体`（`Solid`）、`液体`（`Liquid`）、`气体`（`Gas`）。
   - **激活机制术语**：统一称为**“激活”**与**“激活消耗”**（`PortFlow::ActivationInput` / `RecipeDef::activation_inputs`）。
   - **配方分类方式**：按**具体执行设备本身**拆文件与分节（`recipes/machines/*.rs`），不按大类混放。
3. **版本与排序规则**：
   - 使用游戏引入版本号 `GameVersion`（`V1_0` → `V1_7`），不使用 `T1/T2/T3` 阶位标签；多模式设备按首次引入版本记录。
   - `introduced_in` **仅用于版本记录与追溯，绝不作为默认配方优先级的隐式排序依据**；默认优先级必须显式写死在 `recipes/priorities.rs`。
   - 地区、建筑、配方、基地列表统一遵循**先四号谷地、后武陵**，且按版本/解锁先后 `v1.0 → v1.7` 排列（由单元测试强制校验）；资源配额按当前最新版本最高上限录入。
4. **地区与基地真实约束模型**：
   - `BaseKind`（主基地 / 副基地）仅为层级标记，基础建造能力基本一致；真实约束由显式字段表达：**网格尺寸与外圈**、**仓库存取线形态与数量上限**（四号谷地为 `FixedPerimeter` 界外指定边全覆盖；武陵为 `BuildableComponents` 自建源桩+基段上限）、**地区管道支持（`supports_pipes`）**、**单基地管道上限**（武陵主基地 `128` / 常规副基地 `64` / 旧水坝 `96`）以及**全区/单基地设备数量上限**。
   - v1.6 解锁的「武陵农用地」与「缘缘庄」仅支持农田建造，不纳入工业基地列表。
5. **数据维护与参考资料纪律**：
   - `crates/aic-data/`（代码）与 `docs/game/`（配套参考表）均由**人工仔细核对维护**，不依赖 CLI 自动生成脚本；增改数据时保持代码与文档手工同步。
   - `temp/` 目录下的参考仓库（`factoriolab`、`IndustrialPlanner`）**仅供离线核对，绝不盲信且永不入库**；遇到不确定的实机规则直接向用户确认。
6. **工具链与 Cargo 纪律**：
   - 优先使用官方 Cargo 命令（`cargo new`、`cargo add`、`cargo remove`）维护工作区与依赖；Windows 侧 `justfile` 固定使用 PowerShell 7（`pwsh.exe`）。

---

## 三、主流库选型与避坑清单

所有依赖均优先选择**行业事实标准、社区持续活跃、无明显功能天花板且值得深入学习**的库（Star 数与维护日期核验自 `2026-12-03`）。

### 1. Rust 后端与命令行（核心 & CLI 100% 纯 Rust，服务端内置 SQLite）

| 库 | 领域 | GitHub 仓库 | Stars | 用途与选型理由 |
| :--- | :--- | :--- | ---: | :--- |
| **`clap`** | CLI 参数解析 | https://github.com/clap-rs/clap | 16,982 | `derive` 子命令、参数校验与中文帮助文档。 |
| **`unicode-width`** | 终端宽字符对齐 | https://github.com/unicode-rs/unicode-width | 400+ | 准确计算中英文混排宽度，支撑自研无框线多列排版器与多列依赖树。 |
| **`ratatui`** | 交互式终端 TUI | https://github.com/ratatui/ratatui | 23,502 | `0.30` 内置跨平台 `crossterm`，用于交互式依赖树浏览、实时仿真监控与 2D 网格视图。 |
| **`thiserror`** | 库级强类型错误 | https://github.com/dtolnay/thiserror | 5,696 | `aic-planner` / `aic-sim` 定义精准中文错误枚举。 |
| **`anyhow`** | 应用级错误链 | https://github.com/dtolnay/anyhow | 6,794 | `aic-cli` / `aic-server` 串联中文上下文错误。 |
| **`tracing`** | 日志与性能追踪 | https://github.com/tokio-rs/tracing | 7,093 | 剖析规划与仿真各阶段耗时，配合 `tracing-subscriber`。 |
| **`serde` / `serde_json` / `toml`** | 序列化与配置 | https://github.com/serde-rs/serde | 11,094 | JSON 机器交互与 TOML 场景/布局配置文件。 |
| **`axum` / `tokio` / `tower-http`** | 阶段 3 Web/WS 服务 | https://github.com/tokio-rs/axum | 28,119 | 阶段 3 在 `aic-server` 中暴露 REST API 与实时仿真 WebSocket。 |
| **`sqlx`** | 阶段 3 内置 SQLite | https://github.com/transact-rs/sqlx | 17,830 | **仅用于阶段 3 `aic-server`**，使用 `query()` / `query_as()` 避免编译期连库依赖。 |

### 2. 已明确否决的库（后续开发勿重新引入）

- **不引入 `good_lp` / `highs` / MILP 求解器**：确定性显式优先级 + 用户覆写比黑盒规划更贴合终末地实战直觉，且免去 C++ 求解器编译负担。
- **不引入 `petgraph`**：自研轻量数组索引依赖图（DFS 判环、Kahn 拓扑分层、迭代收敛）直接贴合 `ItemId`/`RecipeId` 枚举，更清晰可控。
- **不引入 `tabled` / `termtree`**：项目采用无框线清爽多列排版与自研多列对齐依赖树（基于 `unicode-width`）。
- **不引入 `ts-rs` / `utoipa`**：无需额外类型生成或 OpenAPI 样板代码。

### 3. Web 前端（阶段 3 启用，当前不引入 Node.js 依赖）

- 规划采用 `React` + `TypeScript` + `Vite` + `Tailwind CSS` + `Zustand` + `@xyflow/react` + `elkjs`（替代已停更的 `dagre`）+ `ECharts`（Sankey 桑基图与吞吐曲线）+ `PixiJS 8`（2D 俯视网格沙盒）+ `Oxlint`。

---

## 四、命令行（CLI）与 API 规划

### 1. CLI 子命令形态（`aic-cli`）

```bash
# 1. 内置数据终端检索（✅ 已实现）
aic data items [关键词]
aic data buildings [关键词]
aic data recipes [关键词]
aic data regions

# 2. 产线规划与多列依赖树（⏳ Phase 1b 下一步实现）
aic plan \
  --region wuling \
  --target "高容武陵电池:6,铜封明壤元件:30" \
  --recipe "xiranite=xiranite_from_carbon,xiranite_from_xiragen" \
  --disable-recipe "某些不想用的配方" \
  --format tree                                    # tree | table | json | mermaid | dot
aic plan --config scenarios/wuling_max.toml --out plan.json

# 3. 交互式终端界面（⏳ Phase 1c）
aic tui

# 4. 设备摆放校验与 2D 字符画预览（⏳ Phase 2）
aic layout validate layouts/demo.toml
aic layout render layouts/demo.toml

# 5. 真实离散仿真与验厂压测（⏳ Phase 2）
aic sim run layouts/demo.toml --duration 60m --tick-policy strict --compare plan.json

# 6. 启动 API 与前端服务（⏳ Phase 3）
aic serve --port 3001
```

### 2. 阶段 3 REST & WebSocket API 规划（`aic-server`）

复用核心 crate 的 `Request / Response` 结构体：
- `GET /api/health`、`GET /api/catalog`
- `POST /api/plan`、`POST /api/layout/validate`、`POST /api/sim/run`
- `WS /ws/sim`（建筑摆放/拆除/旋转、物流铺设、准入口速率调整与增量快照推送）

---

## 五、项目总体文件布局

```text
endfield-aic/
├── Cargo.toml                      # Rust Workspace（Edition 2024, resolver = "3"）
├── justfile                        # 跨平台快捷构建/测试命令（Windows 使用 pwsh.exe）
├── README.md                       # 项目简介与常用命令
├── docs/
│   ├── README.md                   # 文档规范与新会话阅读索引
│   ├── 01-project-plan.md          # 本文档：规划、规范、选型与进度
│   ├── 02-endfield-mechanics.md    # 终末地已验证机制与武陵验厂基准
│   ├── 03-simulation-deepdive.md   # 底层 Tick、爆仓与性能深度分析
│   ├── 04-community-resources.md   # 社区参考资料索引
│   ├── design/                     # 详细模块结构与核心业务流水线
│   └── game/                       # 人工维护核对的游戏静态数据参考表
├── crates/
│   ├── aic-data/                   # 按领域内聚的内置静态游戏数据底座
│   ├── aic-planner/                # 纯 Rust 确定性优先级规划引擎
│   ├── aic-sim/                    # 2D 网格摆放与 2Hz 离散仿真内核
│   ├── aic-cli/                    # clap 命令行与 ratatui TUI
│   └── aic-server/                 # 阶段 3 Web/WS + SQLite 服务占位
└── temp/                           # 本地离线参考仓库（.gitignore 忽略，永不入库）
```

*(各子包内部详细模块树见 [design/01-crate-architecture-and-pipeline.md](./design/01-crate-architecture-and-pipeline.md)。)*

---

## 六、分阶段实施路线与当前进度

### Phase 1a：内置静态数据底座与 CLI 查询（✅ 已完成）
- [x] 初始化 5 个 Rust crate 工作区（`aic-data` / `aic-planner` / `aic-sim` / `aic-cli` / `aic-server`）与跨平台 `justfile`。
- [x] 完成 `crates/aic-data` 按领域内聚架构（`common`、`items/`、`buildings/`、`recipes/`、`regions/`、`catalog`、`tests`），补全四号谷地与武陵全链条 **128 项物品、39 项建筑、184 条配方、28 条显式默认优先级**（跳过不常用杂项瓶子×液体灌装）及地区/基地完整约束。
- [x] 实现无框线中文对齐排版器（`render/columns.rs`）与 `aic data` 全套终端查询，并配套同步 `docs/game/` 四份参考表；全量单测与 `clippy` 零警告通过。

### Phase 1b：确定性规划引擎与 `aic plan` 多列依赖树（✅ 已完成）
- [x] 实现 `crates/aic-planner` 核心模块：`error.rs`、`request.rs`、`resolver.rs`、`cycle.rs`、`environment.rs`、`graph.rs`、`report.rs`、`lib.rs`。
- [x] 实现自研无框线多列对齐依赖树渲染器（`crates/aic-cli/src/render/tree.rs`，支持左树右列、`(*)`/`(↻)` 共享与闭环折叠、`--ascii` 降级）、TOML 场景配置加载（`config.rs`）以及 `aic plan` 子命令（`tree` / `table` / `json` / `mermaid` / `dot`）。
- [x] 用四号谷地与武陵核心产线（息壤 16 炉截断转固气转化机、惰性壤晶废液/浊型辉铜气提纯回收、`2阶阵列·衡` 20% 返料、农作正增益循环、激活消耗与环境发射设备核算）建立自动化集成测试基准，并沉淀 `scenarios/valley_iv_graduation.toml` 与 `scenarios/wuling_graduation.toml` 毕业产线配置。

### Phase 1c：交互式 `ratatui` TUI（⏳ 当前下一步）
- [ ] 实现 `aic tui`（`plan_view.rs` 交互式展开/折叠依赖树、实时切换配方与参数重算）。

### Phase 2：真实 2D 摆放布局与离散仿真验厂（⏳ 计划中）
- [ ] 结合实机逐台校准 `aic-data` 建筑端口精确坐标与仓库存取线组件，设计 TOML 声明式布局格式。
- [ ] 实现 `aic-sim`（布局校验、网格拓扑编译、2Hz 两阶段离散 Tick、多基地共享仓库与爆仓边界策略开关）。
- [ ] 实现 `aic layout validate/render`、`aic sim run --compare plan.json` 与 `tui/sim_view.rs`。

### Phase 3：API 联调与 Web 可视化沙盒（⏳ 计划中）
- [ ] 在 `aic-server` 中接入 `axum` + `sqlx`（内置 SQLite）暴露 REST / WebSocket 接口。
- [ ] 初始化 `web/`（React + `@xyflow/react` + `elkjs` + `ECharts` + `PixiJS 8`）实现交互式依赖图与 2D 俯视沙盒。
