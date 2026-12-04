# endfield-aic 项目规划（CLI-First · 内核代码定义数据）

> **定位**：面向《明日方舟：终末地》工业区（AIC）的**产线规划器 + 真实 2D 摆放离散仿真器**。  
> **开发策略**：命令行（CLI）优先落地核心能力 → 复用同一套 Rust 内核暴露 API → 接入 Web 可视化与 2D 俯视沙盒。  
> **工程原则**：主流、积极维护、无明显天花板、具备长期学习价值的技术选型；**核心与 CLI 100% 纯 Rust，服务端内置 SQLite 零外部环境依赖，三端（macOS / Windows / Linux）开箱即编译**；游戏数据直接以强类型 Rust 代码内置于内核，不依赖外部上游 JSON；**文档与代码注释双重保障，所有代码注释、终端输出与错误信息统一使用中文**。

---

## 一、核心目标与两层引擎架构

项目围绕两个互补的目标展开，底层共用同一套**强类型内置数据底座（`aic-data`）**：

1. **目标 1：静态产线规划与依赖树（`aic-planner`，对标 `factoriolab`）**
   - 采用**纯 Rust 确定性优先级规划引擎**：在代码中为物品定义符合实战直觉的默认配方优先级链与设备上限（如 `息壤` 优先拉满 `16` 台 `天有洪炉`，缺口再用 `固气转化机` 补足；优先稳定惰气路线；优先回收副产 `浊型辉铜气`），同时**支持运行时自由切换/自定义任意物品的配方与优先级**。
   - 完整处理：上限截断落位、局部副产物回流闭环（如 `2阶阵列·衡` 20% 返料与 `浊型辉铜气` 回收，纯代码迭代/消元收敛）、`6/min` 启动底耗、以及 `气体散布机` / `分影明晦炉` 台数核算。
   - 输出：**依赖树 / 有向流图（DAG/环路标注）**、设备清单（BOM）、原料净耗、超限告警与电力汇总。
2. **目标 2：真实摆放设备离散仿真（`aic-sim`，对标实机多基地验厂）**
   - 在 2D 网格上按真实建筑尺寸（`W×H`）与物理端口摆放设备、铺设传送带/管道/分合流/限制器。
   - 以固定节拍 `dt = 0.5s (2Hz)` 离散推演：物流槽位移动、背压溢出、限制器窗口、`10s` 环境投影扫描、`2阶阵列·衡` 80%/20% 转化与多基地共享仓库爆仓检测。
   - 与目标 1 打通：将仿真稳态结果与规划器理论解对比，自动暴露堵料、爆仓、缺电与压缩率瓶颈。

```text
                ┌──────────────────────────┐
                │   aic-data (代码内置数据)  │  ← 单一事实来源 (enum + const + 默认优先级)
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
        │    aic-cli     │      │   aic-server   │  (REST + WebSocket)
        │  命令行工具     │      └───────┬────────┘
        └────────────────┘              ▼
                                ┌────────────────┐
                                │   web (React)  │  (React Flow + PixiJS)
                                └────────────────┘
```

---

## 二、主流库选型与学习价值评估

所有依赖均优先选择**行业事实标准、社区持续活跃、无明显功能天花板且值得深入学习**的库（Star 数与最近维护日期采集自 GitHub API：`2026-12-03`）。

### 1. Rust 后端与命令行（核心 & CLI 100% 纯 Rust，服务端内置 SQLite 零外部系统库依赖）

| 库 | 领域 | GitHub 仓库 | Stars | 最近推送 | 为何选择 & 避坑说明 | 值得学习的工程概念 |
| :--- | :--- | :--- | ---: | :--- | :--- | :--- |
| **`clap`** | CLI 参数解析 | https://github.com/clap-rs/clap | 16,982 | 2026-12-01 | Rust 命令行唯一事实标准，`derive` 模式声明子命令、自动补全、参数校验与帮助文档最完善。 | 派生宏（Derive Macro）、CLI 交互规范 |
| **`unicode-width`** | 无框线多列/树对齐 | https://github.com/unicode-rs/unicode-width | 400+ | 2026 | Rust `unicode-rs` 官方组织维护（零依赖），准确计算中英文混排显示宽度，配合自研轻量树/列排版器输出无边框多列对齐依赖树（无需 `tabled`/`termtree`）。 | Unicode 东亚宽字符宽度计算、树形多列对齐算法 |
| **`ratatui`** | 交互式终端 TUI | https://github.com/ratatui/ratatui | 23,502 | 2026-11-30 | Rust 交互式终端界面绝对主流（0.30 默认内置 `crossterm` 跨平台后端），用于 CLI 交互式依赖树浏览、实时仿真监控面板与 2D 网格视图。 | 即时模式 UI（IMGUI）、终端帧渲染 |
| **`thiserror`** | 库级强类型错误 | https://github.com/dtolnay/thiserror | 5,696 | 2026-11-23 | Rust 库层错误处理标准，用于 `aic-data` / `aic-planner` / `aic-sim` 定义精准可匹配的错误枚举。 | 结构化错误设计与 `std::error::Error` |
| **`anyhow`** | 应用级错误链 | https://github.com/dtolnay/anyhow | 6,794 | 2026-11-23 | Rust 应用层错误处理标准，用于 `aic-cli` / `aic-server` 快速串联错误上下文。 | 错误上下文传播（`.context()`） |
| **`tracing`** | 日志与性能追踪 | https://github.com/tokio-rs/tracing | 7,093 | 2026-11-12 | Tokio 生态结构化日志与分布式追踪标准，可直接剖析求解与仿真各阶段耗时。 | Span / Event 结构化可观测性 |
| **`serde`** | 序列化框架 | https://github.com/serde-rs/serde | 11,094 | 2026-11-24 | Rust 生态基石，数据模型与具体格式（JSON/TOML/二进制）彻底解耦。 | 零开销序列化抽象与数据模型设计 |
| **`serde_json`** | JSON 支持 | https://github.com/serde-rs/json | 5,734 | 2026-11-16 | 官方 JSON 实现，用于 API 通信、蓝图交换与 CLI 机器可读输出。 | JSON 流式解析与强类型反序列化 |
| **`toml`** | TOML 配置文件 | https://github.com/toml-rs/toml | 1,094 | 2026-12-01 | Rust 生态（Cargo 同源）标准配置格式，人工手写规划目标与 2D 布局文件最清晰。 | 人类可读的声明式配置设计 |
| **`axum`** | Web / WS 框架 | https://github.com/tokio-rs/axum | 28,119 | 2026-11-30 | Tokio 官方维护，当前 Rust Web 服务第一主流，原生支持 WebSocket 与类型安全路由。 | Extractor 提取器模式、异步路由 |
| **`tokio`** | 异步运行时 | https://github.com/tokio-rs/tokio | 33,893 | 2026-12-02 | Rust 异步生态事实标准，为 Axum、WebSocket 与并发任务调度提供底座。 | 异步 Future、任务调度与 Channel 通信 |
| **`tower-http`** | HTTP 中间件 | https://github.com/tower-rs/tower-http | 1,015 | 2026-11-28 | Tower 官方 HTTP 中间件集合，提供 CORS、静态文件托管、压缩与请求追踪。 | Tower `Service` / `Layer` 中间件抽象 |
| **`sqlx`** | 异步 SQLite（阶段 3） | https://github.com/transact-rs/sqlx | 17,830 | 2026-12-03 | 仅放在 `aic-server` 中使用内置 SQLite 保存方案、蓝图与历史仿真记录；使用 `query()` / `query_as()` 避免编译期强连库，保证三端直接 `cargo build`。 | 异步连接池、SQL Migration、Axum State 集成 |

### 2. Web 前端（阶段 3 启用）

| 库 | 领域 | GitHub 仓库 | Stars | 最近推送 | 为何选择 & 避坑说明 | 值得学习的工程概念 |
| :--- | :--- | :--- | ---: | :--- | :--- | :--- |
| **`react`** | UI 框架 | https://github.com/react/react | 252,695 | 2026-12-03 | Web 前端生态绝对主流（当前工程已初始化 React 19），社区组件最丰富。 | 声明式组件、Hooks 与并发渲染 |
| **`typescript`** | 静态类型系统 | https://github.com/microsoft/TypeScript | 111,980 | 2026-12-03 | 现代前端标配，保证复杂画布状态、节点图与 API 响应的类型安全。 | 结构化类型系统、泛型与类型体操 |
| **`vite`** | 构建与开发服务器 | https://github.com/vitejs/vite | 84,326 | 2026-12-03 | 现代前端构建事实标准（已初始化 Vite 8），热更新极快且原生代理 `/api` 与 `/ws`。 | ESM 按需编译、前后端开发代理 |
| **`tailwindcss`** | 原子化 CSS | https://github.com/tailwindlabs/tailwindcss | 99,107 | 2026-11-27 | 主流现代样式方案（已初始化 v4），快速搭建复杂工具栏与工业风格数据面板。 | Design Token 与原子化样式体系 |
| **`zustand`** | 客户端状态管理 | https://github.com/pmndrs/zustand | 59,146 | 2026-12-02 | React 轻量状态管理第一梯队，无样板代码，非常适合同步画布选中态、工具与倍速控制。 | 细粒度订阅（Selector）、Store 切片 |
| **`@xyflow/react`** | 交互式依赖图 | https://github.com/xyflow/xyflow | 39,252 | 2026-12-03 | React 节点流程图领域绝对王者，用于渲染可拖拽、可缩放、可展开的产线依赖树。 | 受控图画布、自定义节点/边交互 |
| **`elkjs`** | 有向图自动布局 | https://github.com/kieler/elkjs | 2,934 | 2026-11-25 | Eclipse Layout Kernel 的 JS 版，原生支持变宽节点、嵌套子图与有环正交布线。⚠️ *避坑*：经典 `dagre` 原版已停更，不再推荐。 | 分层有向图（Sugiyama）自动布局算法 |
| **`echarts`** | 桑基图与统计图表 | https://github.com/apache/echarts | 67,864 | 2026-11-25 | Apache 维护的工业级 Canvas 图表库，原生内置 **Sankey 桑基图**（对标 FactorioLab 流量图）与实时吞吐曲线。 | Canvas 大数据图表与流向可视化 |
| **`pixi.js`** | 2D 俯视沙盒渲染 | https://github.com/pixijs/pixijs | 48,999 | 2026-12-01 | WebGL2 / WebGPU 2D 渲染霸主（v8），合批渲染上千格传送带、设备贴图与移动物品。 | GPU 2D 渲染管线、相机缩放与网格拾取 |
| **`oxlint`** | 代码检查（Oxc） | https://github.com/oxc-project/oxc | 23,728 | 2026-12-03 | Rust 编写的新一代超高速 JS/TS Linter（已配置在 `web/`），毫秒级静态检查。 | 现代 Rust 驱动前端工具链 |

### 3. 方便编译与跨平台保障原则

- **零外部系统库与构建器**：不引入需要 `cmake`、`C++` 求解器、`pkg-config` 或系统 `OpenSSL` / `libsqlite3` 的依赖；核心库与 CLI（`aic-data` / `aic-planner` / `aic-sim` / `aic-cli`）保持 **100% 纯 Rust**，`aic-server` 使用 `sqlx` 内置打包的 SQLite（三端自带 C 编译器直接原生编过），在 macOS / Windows / Linux 上装好 `rustup` 后一条 `cargo build --release` 即可编译。
- **Phase 1–2 不依赖 Node.js**：只用 Rust 工具链即可完整构建、测试和运行 `aic` 命令行，前端工具链仅在阶段 3 按需启用。
- **无外部数据文件路径依赖**：游戏数据编译期内置于二进制；所有用户路径统一使用 `std::path::PathBuf` 与 UTF-8 编码，CLI 树形/表格输出兼容 Windows / macOS / Linux 终端（并提供 `--ascii` 降级选项）。
- **多平台分发（后期）**：配合 GitHub Actions 三平台原生构建，Phase 3 可将 `web/dist` 内嵌进服务端二进制，实现单文件跨平台即开即用。

---

## 三、数据建模策略：纯代码内置（Code-as-Data）

**不将任何上游外部 JSON（如 `data/aef/data.json`）纳入仓库或作为运行时依赖。** 所有游戏静态数据以强类型 Rust 代码编写在 `crates/aic-data` 中：

- **强类型枚举索引**：`ItemId`、`BuildingId`、`RecipeId`、`RegionId` 均为 `enum`（可转 `usize` 下标），编译期杜绝拼写错误，仿真热循环零哈希查找。
- **内置默认优先级 + 可自由覆盖**：在代码中为多配方物品声明默认推荐优先级链（如炉子优先于转化机、惰气优先、副产优先回收），同时允许用户在规划与仿真时对任意物品指定/禁用配方，兼顾开箱即用与自由实验。
- **一等公民表达终末地规则**：启动底耗（`6/min`）、`10s` 环境投影范围、传送带/管道物理端口相对坐标与朝向、`2阶阵列·衡` 概率转化均作为显式字段定义在结构体中，无需外挂补丁。
- **单一事实来源**：CLI、规划器、仿真器直接编译期引用 `aic-data`；Web 前端通过 `GET /api/catalog` 获取同一份序列化元数据。
- **参考资料隔离**：`temp/` 仅作本地离线核对参考（`.gitignore` 忽略，永不入库）。

---

## 四、命令行（CLI）形式设计

统一二进制入口 `aic`，面向脚本和人工阅读同时友好（支持 `--format json` 管道串联）：

```bash
# 1. 内置数据检索
aic data items [--search 息壤]
aic data recipes [--output 息壤]
aic data building <id>                       # 查看占地、耗电与传送带/管道端口分布

# 2. 产线规划与依赖树（对标 factoriolab，支持自定义配方选择）
aic plan \
  --region wuling \
  --target "高容武陵电池:6,铜封明壤元件:30" \
  --recipe "息壤=天有洪炉_惰气,固气转化机" \       # 可选：覆盖默认配方优先级链
  --disable-recipe "某些不想用的配方" \             # 可选：禁用特定配方
  --format tree                                    # tree | table | json | mermaid | dot

# 使用配置文件规划复杂产线
aic plan --config scenarios/wuling_max.toml --out plan.json

# 3. 设备摆放校验与 ASCII 预览
aic layout validate layouts/demo.toml        # 校验重叠、越界、端口连接、供电与占地率
aic layout render layouts/demo.toml          # 终端内字符画预览 2D 网格摆放

# 4. 真实离散仿真与验厂压测
aic sim run layouts/demo.toml \
  --duration 60m \
  --tick-policy strict                       # 可切换满仓边界策略压测爆仓风险
  --compare plan.json                        # 与理论规划值 diff，输出瓶颈与堵料诊断

# 5. 启动 API 与前端服务（阶段 3）
aic serve --port 3001
```

---

## 五、API 形式设计（前后端统一 DTO）

CLI 与服务端复用同一套 Rust `Request / Response` 结构体（JSON 通信，前端按需维护对应 TS 接口，不引入额外代码生成或 OpenAPI 样板）：

- **REST API（无状态查询、规划与离线快进）**
  - `GET  /api/health`：服务状态与核心版本/时钟基准
  - `GET  /api/catalog`：全量物品、配方、建筑占地/端口、地区约束（源自 `aic-data`）
  - `POST /api/plan`：提交目标产出、地区约束与自定义配方选择/覆盖 → 返回依赖图（nodes/edges/cycles）、机器 BOM、资源占比与电力
  - `POST /api/layout/validate`：静态校验 2D 布局合法性、连通性与空间利用率
  - `POST /api/sim/run`：提交布局与模拟时长 → 一次性快进并返回稳态吞吐、仓库曲线摘要与异常诊断
- **WebSocket（交互式 2D 仿真会话）**
  - `WS /ws/sim`：
    - 客户端消息：放置/拆除/旋转建筑、铺设/拆除传送带与管道、修改限制器速率、暂停/倍速控制
    - 服务端推送：按节拍推送增量网格快照、移动物品位置、机器状态机与近 60s 实时速率

---

## 六、项目文件布局

```text
endfield-aic/
├── Cargo.toml                      # Rust Workspace 根配置
├── justfile                        # 统一构建/测试/运行入口
├── README.md                       # 项目简介与快速上手
├── docs/
│   ├── README.md                   # 文档排布规范与阅读索引
│   ├── 01-project-plan.md          # 本文档：主规划与技术选型
│   ├── 02-endfield-mechanics.md    # 终末地已验证机制与武陵验厂基准
│   ├── 03-simulation-deepdive.md   # 底层 Tick、爆仓与性能分析
│   └── 04-community-resources.md   # 社区参考资料索引
├── scenarios/                      # 规划目标 & 布局蓝图示例（TOML）
│   ├── plans/                      # 如 wuling_max.toml
│   └── layouts/                    # 如 belt_loop_test.toml
├── crates/
│   ├── aic-data/                   # 纯 Rust 代码定义的物品/建筑/端口/配方/地区
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── ids.rs
│   │       ├── items.rs
│   │       ├── buildings.rs
│   │       ├── recipes/
│   │       └── regions.rs
│   ├── aic-planner/                # 纯 Rust 确定性优先级规划器（自研依赖图/判环/收敛）
│   ├── aic-sim/                    # 2D 网格摆放、物流、环境与共享仓库 2Hz 离散仿真
│   ├── aic-cli/                    # clap 命令行工具（data / plan / layout / sim）
│   └── aic-server/                 # axum REST + WS 服务（薄包装层）
├── web/                            # React + React Flow + ECharts + PixiJS 前端（阶段 3）
└── temp/                           # 本地离线参考仓库（.gitignore 忽略，不入库）
```

---

## 七、分阶段实施路线

### Phase 1：内置数据底座 + CLI 产线规划与依赖树（先达成目标 1）
1. 清理旧骨架中的 `data/` 外部数据依赖，建立 `aic-data`、`aic-planner`、`aic-cli` 工作区结构。
2. 在 `aic-data` 中以强类型 Rust 代码录入首批核心数据（覆盖基础产线 + 武陵全链路 + 建筑尺寸与端口）。
3. 实现纯 Rust 优先级规划器（默认优先级链 + 上限截断 + 用户自定义配方覆盖 + 副产物闭环收敛 + 启动底耗与环境设备核算），并自研轻量依赖图（DFS 判环、Kahn 拓扑分层）。
4. 实现 `aic data` 与 `aic plan`（终端树、表格、JSON、Mermaid 导出），并用**武陵极限基准**验证数值与 `factoriolab` 完全对齐。

### Phase 2：真实摆放布局 + CLI 离散仿真验厂（达成目标 2）
1. 设计可读、可版本管理的声明式布局格式（TOML：基地边界、设备坐标/朝向/配方、传送带/管道路径与限制器参数）。
2. 在 `aic-sim` 中实现 `0.5s (2Hz)` 两阶段离散内核（传送带/管道槽位、分合流优先级与轮询、限制器、`10s` 环境投影、共享仓库与爆仓策略开关）。
3. 实现 `aic layout validate/render` 与 `aic sim run --compare plan.json`，用“武陵 `42/min → 28/min` 自回流环路”和“满仓返料死锁”作为首个自动化集成测试。

### Phase 3：API 联调与 Web 可视化沙盒
1. 在 `aic-server` 中暴露 `/api/catalog`、`/api/plan`、`/api/layout/validate`、`/api/sim/run` 与 `/ws/sim`。
2. `web/` 接入 React Flow + `elkjs`（依赖树交互图）与 ECharts（桑基图与吞吐曲线）。
3. `web/` 接入 PixiJS 8 实现 2D 俯视网格拖拽摆放、自动拉带预览与实时仿真回放。
