# endfield-aic 项目路线图、技术选型与实施进度

> **协作方式与当前约定**：见仓库根目录 [AGENTS.md](../AGENTS.md)。  
> **各子包详细文件树与流水线**：见 [design/01-crate-architecture-and-pipeline.md](./design/01-crate-architecture-and-pipeline.md)。

---

## 一、核心目标与两层引擎架构

项目围绕两个互补目标展开，底层共用同一套强类型内置数据底座（`aic-data`）：

1. **目标 1：静态产线规划与统一多树分析（`aic-planner`）**
   - 采用纯 Rust 确定性优先级规划引擎：在 `crates/aic-data/src/recipes/priorities.rs` 中声明严格有向无环的默认优先级链，结合地区建筑/资源上限实现可预测分配与上限截断回退，同时支持通过 TOML 场景配置自由覆写配方优先级、禁用配方、外部直供与控制中间产物稳态总产速。
   - 完整处理：建筑上限截断回退、副产物抵扣与回收、单配方自返料、正增益种植闭环收敛、固定激活消耗与区域覆盖环境发射设备维持消耗。
   - 输出：统一多列对齐依赖树（共享中间产物自动独立成树）、全量物品稳态速率、设备清单（BOM）、源头资源占比、净副产盈余、电网功耗与诊断告警。
2. **目标 2：真实摆放设备离散仿真（`aic-sim`）**
   - 在 2D 网格上按真实建筑尺寸、基地边界、仓库存取线约束与物理端口摆放设备并铺设传送带/管道/分合流/管道准入口。
   - 以固定节拍 `dt = 0.5s (2Hz)` 离散推演：物流槽位移动、背压溢出、限流窗口、`10s` 环境投影扫描、原地转化阵列与多基地共享仓库爆仓检测。
   - 与规划器打通：将仿真稳态结果与规划器理论解对比，自动暴露堵料、爆仓、缺电与压缩率瓶颈。

```text
                ┌──────────────────────────┐
                │   aic-data (代码内置数据)  │  ← 单一事实来源 (enum + const + 默认优先级)
                └───────┬──────────┬───────┘
                        │          │
             ┌──────────▼──┐    ┌──▼──────────┐
             │ aic-planner │    │   aic-sim   │
             │ 优先级展开+树 │    │ 2D网格+2Hz  │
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

## 二、当前技术选型

核心库与 CLI 保持纯 Rust 轻量依赖；各阶段随需求演进按需调整。

| 库 | 用途 |
| :--- | :--- |
| **`clap`** | CLI 子命令、参数校验与中文帮助文案 |
| **`unicode-width`** | 中英文宽字符宽度计算，支撑无框线多列排版器与多列依赖树 |
| **`ratatui`** | 阶段 1c / 阶段 2 交互式终端界面（依赖树浏览与仿真监控） |
| **`thiserror` / `anyhow`** | 库级强类型中文错误与应用级上下文错误链 |
| **`tracing` / `tracing-subscriber`** | 规划与仿真各阶段日志与耗时追踪 |
| **`serde` / `serde_json` / `toml`** | TOML 场景/布局配置解析与内核结构序列化 |
| **`axum` / `tokio` / `tower-http` / `sqlx`** | 阶段 3 `aic-server` REST/WebSocket 与内置 SQLite |

阶段 3 Web 前端规划采用 `React` + `TypeScript` + `Vite` + `Tailwind CSS` + `Zustand` + `@xyflow/react` + `elkjs` + `ECharts` + `PixiJS 8` + `Oxlint`（当前不引入 Node.js 依赖）。

---

## 三、命令行（CLI）与 API 规划

### 1. CLI 子命令形态（`aic-cli`）

```bash
# 1. 内置静态数据检索（✅ 已实现）
aic data items [关键词]
aic data buildings [关键词]
aic data recipes [关键词]
aic data regions

# 2. 静态产线规划与统一多树报表（✅ 已实现，统一读取 TOML 规划配置，仅 tree 模式）
aic plan crates/aic-planner/plans/valley_iv_graduation.toml
aic plan crates/aic-planner/plans/wuling_graduation.toml [--ascii] [-o report.txt]

# 3. 交互式终端界面（⏳ Phase 1c）
aic tui

# 4. 设备摆放校验（✅ 已实现）
aic layout validate crates/aic-sim/layouts/wuling

# 5. 真实离散仿真与验厂压测（✅ 已实现）
aic sim run crates/aic-sim/layouts/wuling --duration 60m --warmup 10m --policy out-before-in --compare crates/aic-planner/plans/wuling_graduation.toml

# 6. 启动 API 与前端服务（⏳ Phase 3）
aic serve --port 3001
```

### 2. 阶段 3 REST & WebSocket API 规划（`aic-server`）

直接复用核心 crate 的 `Request / Response` 结构体：
- `GET /api/health`、`GET /api/catalog`
- `POST /api/plan`、`POST /api/layout/validate`、`POST /api/sim/run`
- `WS /ws/sim`（建筑摆放/拆除/旋转、物流铺设、准入口速率调整与增量快照推送）

---

## 四、分阶段实施路线与当前进度

### Phase 1a：内置静态数据底座与 CLI 查询（✅ 已完成）
- [x] 初始化 5 个 Rust crate 工作区（`aic-data` / `aic-planner` / `aic-sim` / `aic-cli` / `aic-server`）与跨平台 `justfile`。
- [x] 完成 `crates/aic-data` 按领域内聚架构，补全四号谷地与武陵全链条 **128 项物品、39 项建筑、184 条配方、28 条显式默认优先级**（附默认配方图无环单测守卫）及地区/基地完整约束。
- [x] 实现无框线中文对齐排版器（`render/columns.rs`）与 `aic data` 终端查询，并手工同步 `docs/game/` 四份参考表。

### Phase 1b：确定性规划引擎与 `aic plan` 统一多树分析（✅ 已完成）
- [x] 实现 `crates/aic-planner` 全套核心模块：两层不动点收敛求解、建筑上限截断回退、副产物抵扣回收、单配方自返料、正增益种植闭环、固定激活消耗、环境发射设备维持与物品稳态速率汇总。
- [x] 支持中间或共享产物的稳态总产速控制（TOML `[productions]`），自动核算下游内部消耗、净余入仓与控产缺口。
- [x] 实现统一多树结构与无框线多列依赖树渲染（`render/tree.rs`），共享中间产物自动独立成树且全树台数与全局 BOM 严格守恒。
- [x] 精简 `aic plan` 为 TOML 规划配置单入口 + `tree` 模式，沉淀 `crates/aic-planner/plans/valley_iv_graduation.toml` 与 `crates/aic-planner/plans/wuling_graduation.toml` 毕业产线配置并通过工作区测试。

### Phase 1c：交互式 `ratatui` TUI（⏳ 规划中）
- [ ] 实现 `aic tui`（交互式展开/折叠依赖树与场景参数浏览）。

### Phase 2：真实 2D 摆放布局与离散仿真验厂（✅ 核心已打通）
- [x] 补齐 54 项建筑与精确物理端口定义（含倒置后缀命名规范），重构武陵城/应龙关/旧水坝为纯内部 ID 极简 JSON 布局。
- [x] 实现 `aic-sim`（双层空间碰撞校验、多基地网格拓扑编译、桥接器双通道/分合流仲裁/10s 限流窗/多通道反应池/明晦衡阵列与 2Hz 两阶段离散 Tick）。
- [x] 实现 `aic layout validate` 与 `aic sim run --compare`，完成武陵毕业基建 60 分钟三基地联合仿真验厂（全目标 100.0% 对齐 `wuling_graduation.toml`）。

### Phase 3：API 联调与 Web 可视化沙盒（⏳ 规划中）
- [ ] 在 `aic-server` 中接入 `axum` + `sqlx`（内置 SQLite）暴露 REST / WebSocket 接口。
- [ ] 初始化 `web/` 实现交互式依赖图与 2D 俯视沙盒。
