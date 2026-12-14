# 项目路线与技术选型

> **当前执行计划与进度见根目录 [TODO.md](../TODO.md)**；本文只保留长期阶段目标、技术选型与接口形态，不再维护逐条任务勾选。
> 子包结构与代码分层见 [design/01-architecture.md](./design/01-architecture.md)。

---

## 一、核心目标

项目围绕“静态规划”和“实景离散仿真”两个互补引擎展开，底层共用同一套强类型内置数据底座（`aic-data`），上层同时通过命令行（`aic-cli`）与 HTTP 接口（`aic-server` → `web/` / `desktop/`）交付：

1. **静态产线规划（`aic-planner`）**：确定性优先级展开、建筑上限截断回退、副产物抵扣、自返料与种植闭环、环境维持消耗；输出统一多树、稳态速率、BOM、功耗与诊断。
2. **真实摆放离散仿真（`aic-sim` + `aic-blueprint`）**：按真实建筑尺寸、端口与双层空间摆放，2Hz 固定步长推演物流、背压、限流、环境扫描与共享总仓。
3. **可视化工作台与桌面交付（`aic-server` + `web/` + `desktop/`）**：2D 俯视蓝图、实体导航与合成链、计划工作台、后续实时推演与 3D 视口。

```text
                ┌──────────────────────────┐
                │   aic-data (代码内置数据)  │  ← 单一事实来源
                └───────┬──────────┬───────┘
                        │          │
             ┌──────────▼──┐    ┌──▼───────────────┐
             │ aic-planner │    │     aic-sim      │
             │ 优先级展开+树 │    │ 校验 + 2Hz 仿真   │
             └──────┬──────┘    └────────┬─────────┘
                    │                    ▲
                    │           ┌────────┴─────────┐
                    │           │  aic-blueprint   │
                    │           └────────┬─────────┘
                 ┌──┴────────────────────┴──┐
                 ▼                          ▼
         ┌────────────────┐         ┌────────────────┐
         │    aic-cli     │         │   aic-server   │
         └────────────────┘         └───────┬────────┘
                                            ▼
                                    ┌────────────────┐
                                    │   web (React)  │
                                    └───────┬────────┘
                                            ▼
                                    ┌────────────────┐
                                    │ desktop(Tauri2)│
                                    └────────────────┘
```

---

## 二、技术选型

### 1. Rust 核心工作区

| 库 | 用途 |
| :--- | :--- |
| `clap` | CLI / server 子命令与中文帮助 |
| `unicode-width` | 终端多列对齐 |
| `thiserror` / `anyhow` | 库级强类型错误与应用错误链 |
| `tracing` / `tracing-subscriber` | 日志与耗时追踪 |
| `serde` / `serde_json` / `toml` | 配置、蓝图、存档与 API 序列化 |
| `axum` / `tokio` / `tower-http` | HTTP、CORS、追踪与静态托管 |

### 2. Web 与桌面

| 层 | 技术栈 |
| :--- | :--- |
| `web/` | React 19 + TypeScript + Vite 6 + Tailwind CSS 4 + Zustand 5 + Radix UI + PixiJS 8 + React Router 8 |
| `desktop/` | Tauri 2（独立 `Cargo.toml`，进程内嵌 `aic-server`） |
| 字体 | 自托管 MiSans（正文）+ JetBrains Mono（数字/ID），不入库，由脚本下载 |
| 后续按需 | 实体弹窗与合成链、计划产线图、实时帧流、3D 视口 |

---

## 三、命令与接口形态

### 1. CLI

```bash
aic-cli data items|buildings|recipes|regions [关键词]
aic-cli data export --out <目录> [--check]
aic-cli plan plans/<场景>.toml [--ascii] [-o report.txt]
aic-cli blueprint check|preview|to-save|sim blueprints/<地区> ...
aic-cli sim info|check|preview|run <存档> ...
```

### 2. HTTP（`aic-server`）

已实现：

- `GET /api/health`
- `GET /api/blueprints`：蓝图地区/基地摘要
- `GET /api/blueprints/{region}`：原生 `RegionSave` + `ValidationReport`
- 静态游戏目录：`aic data export` 生成 `web/src/generated/` 下按类别拆分的 JSON，构建期导入（`GET /api/catalog` 已下线）

规划中：

- `POST /api/plan`：目标、产速、覆写、禁用、上限 → `PlanResult` 与路线决策
- `/api/session/*`、`WS /ws/session`：实时 2Hz 推演、编辑命令与帧流
- 蓝图/存档保存、导入导出

四类数据划分（定义 / 内容 / 计算 / 表现）与帧契约见 [design/04-runtime-boundary.md](./design/04-runtime-boundary.md)。

---

## 四、阶段状态

| 阶段 | 状态 | 关键能力 |
| :--- | :--- | :--- |
| **Phase 1** 数据底座与 CLI | ✅ | 全量物品、建筑、配方、组合配方与优先级；`aic data` |
| **Phase 2** 规划与离散仿真 | ✅ | 多树规划、资源/建筑限、环境维持；蓝图校验、存档流水线、2Hz 推演 |
| **Phase 3** 可视化与桌面 | 🚧 | 2D 蓝图检视、Tauri 壳、配方/物品联动、实体导航与合成链、计划工作台 |
| **Phase 4** 实时与编辑 | ⏳ | 会话/帧流、实时动画、蓝图编辑、存档与蓝图库 |
| **Phase 5** 产线图与 3D | ⏳ | 多路径/优先级产线图、3D 视口 |

> 阶段内的具体任务、验收与顺序见 [TODO.md](../TODO.md)。

---

## 五、工程约定

1. 核心与 CLI 保持纯 Rust，薄 CLI / 厚内核；
2. 数据驱动，规则与静态参数收口 `aic-data`；
3. 前端 `domain/` 放纯逻辑，`features/` 放跨页面业务视图，`pages/` 放一级视图；
4. 提交前运行 `cargo test --workspace`、严格 Clippy、前端 typecheck 与 build；
5. 文档与代码同步：结构或交互变动时更新 `docs/` 与 `TODO.md`。
