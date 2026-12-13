# endfield-aic 项目路线图、技术选型与实施进度

> **协作方式与当前约定**：见仓库根目录 [AGENTS.md](../AGENTS.md)。  
> **各子包详细文件树与流水线**：见 [design/01-architecture.md](./design/01-architecture.md)。

---

## 一、核心目标与分层架构

项目围绕“静态规划”和“实景离散仿真”两个互补引擎展开，底层共用同一套强类型内置数据底座（`aic-data`），上层同时通过命令行（`aic-cli`）与统一 HTTP 接口（`aic-server` → `web/` / `desktop/`）交付：

1. **目标 1：静态产线规划与统一多树分析（`aic-planner`）**
   - 采用纯 Rust 确定性优先级规划引擎：在 `crates/aic-data/src/recipes/priorities.rs` 中声明严格有向无环的默认优先级链，结合地区建筑/资源上限实现可预测分配与上限截断回退，同时支持通过 TOML 场景配置自由覆写配方优先级、禁用配方、外部直供与控制中间产物稳态总产速。
   - 完整处理：建筑上限截断回退、副产物抵扣与回收、单配方自返料、正增益种植闭环收敛、固定激活消耗与区域覆盖环境发射设备维持消耗。
   - 输出：统一多列对齐依赖树（共享中间产物自动独立成树）、全量物品稳态速率、设备清单（BOM）、明晦阵列过带与投影理论下限、源头资源占比、净副产盈余、电网功耗与诊断告警。
2. **目标 2：真实摆放设备离散仿真（`aic-sim` + `aic-blueprint`）**
   - 在 2D 网格上按真实建筑尺寸、基地边界、仓库存取线约束与物理端口摆放设备并铺设传送带/管道/分合流/管道准入口。
   - 以「存档 → 存档」模式按固定节拍 `dt = 0.5s (2Hz)` 离散推演：物流槽位移动、背压溢出、限流窗口、`10s` 环境投影扫描、原地转化阵列与多基地共享仓库爆仓检测。
   - 与规划器打通：将仿真稳态结果与规划器理论解对比，自动暴露堵料、爆仓、缺电与压缩率瓶颈。
3. **目标 3：2D/3D 可视化沙盒与独立桌面交付（`aic-server` + `web/` + `desktop/`）**
   - `aic-server` 保持极薄领域接口层，围绕单一可读写数据根目录 `data_dir` 工作，直接暴露原生领域对象而不耦合前端视觉资源；
   - `web/` 抽象可替换视口契约（`BaseViewportProps`）与非响应式高频仿真帧缓冲（`simFrameBuffer`），当前提供 PixiJS 8 2D 俯视蓝图检视器，后续平滑接入实时 2Hz 推演动画、蓝图编辑与 3D 视口；
   - `desktop/` 作为隔离于主 Rust 工作区的 Tauri 2 独立交付壳，进程内运行 `aic-server` 并随包交付 `web/dist` 与 `aic-cli` / `aic-server` 可执行文件，与浏览器版共用 100% 同一套前后端链路。

```text
                ┌──────────────────────────┐
                │   aic-data (代码内置数据)  │  ← 单一事实来源 (enum + const + 默认优先级)
                └───────┬──────────┬───────┘
                        │          │
             ┌──────────▼──┐    ┌──▼───────────────┐
             │ aic-planner │    │     aic-sim      │  ← 地区存档 RegionSave +
             │ 优先级展开+树 │    │ 实景校验 + 2Hz仿真 │     BaseFactory + BaseGrid
             └──────┬──────┘    └────────┬─────────┘     （核心本体不依赖蓝图）
                    │                    ▲
                    │                    │ stamp / capture
                    │           ┌────────┴─────────┐
                    │           │  aic-blueprint   │  ← 独立蓝图插件（模板/旋转/提取/编解码）
                    │           └────────┬─────────┘
                 ┌──┴────────────────────┴──┐
                 ▼                          ▼
        ┌────────────────┐         ┌────────────────┐
        │    aic-cli     │         │   aic-server   │  ← 极薄 HTTP 接口 + 可选静态托管
        │ CLI + 终端预览  │         └───────┬────────┘     （单一可读写 data_dir）
        └────────────────┘                 │
                                           ▼
                                   ┌────────────────┐
                                   │   web (React)  │  ← PixiJS 8 2D 俯视检视器（可扩展 3D）
                                   └───────┬────────┘
                                           ▼
                                   ┌────────────────┐
                                   │ desktop(Tauri2)│  ← 独立安装包（内嵌 server + web + aic-cli/server）
                                   └────────────────┘
```

---

## 二、当前技术选型

核心库与 CLI 保持纯 Rust 轻量依赖；前端与独立桌面壳按需演进并与主工作区解耦。

### 1. Rust 核心工作区（`crates/*`）

| 库 | 用途 |
| :--- | :--- |
| **`clap`** | `aic-cli` 与 `aic-server` 命令行子命令、参数校验与中文帮助文案 |
| **`unicode-width`** | 中英文宽字符宽度计算，支撑无框线多列排版器与多列依赖树 |
| **`thiserror` / `anyhow`** | 库级强类型中文错误与应用级上下文错误链 |
| **`tracing` / `tracing-subscriber`** | 规划、仿真与 HTTP 服务日志及耗时追踪 |
| **`serde` / `serde_json` / `toml`** | TOML 规划配置、JSON 蓝图/地区存档与 API 领域对象序列化 |
| **`axum` / `tokio` / `tower-http`** | `aic-server` HTTP 接口、CORS、请求追踪与前端静态资源托管 |

### 2. Web 前端与桌面交付壳（`web/`、`desktop/`）

| 层 | 当前技术栈 |
| :--- | :--- |
| **`web/`（已落地）** | `React 19` + `TypeScript` + `Vite 6` + `Tailwind CSS 4` + `Zustand 5` + `Radix UI` + `Lucide` + `PixiJS 8` |
| **`desktop/`（已落地）** | `Tauri 2`（独立 `Cargo.toml`，通过根 `exclude = ["desktop"]` 与主工作区隔离，进程内嵌入 `aic-server`） |
| **后续按需扩展** | 规划依赖图可视化、实时仿真 WebSocket 帧流、3D 视口渲染器、本地蓝图/存档持久化 |

---

## 三、命令行（CLI）与 HTTP 接口

### 1. CLI 子命令形态（`aic-cli`）

```bash
# 1. 内置静态数据检索（✅ 已实现）
aic-cli data items [关键词]
aic-cli data buildings [关键词]
aic-cli data recipes [关键词]
aic-cli data regions

# 2. 静态产线规划与统一多树报表（✅ 已实现，统一读取 TOML 规划配置）
aic-cli plan plans/valley_iv_graduation.toml
aic-cli plan plans/wuling_graduation.toml [--ascii] [-o report.txt]

# 3. 蓝图静态校验、逐张终端预览、建档与一键验厂（✅ 已实现，支持短别名 bp）
aic-cli blueprint check blueprints/wuling
aic-cli bp preview blueprints/wuling [--layer auto|ground|pipe|power] [--crop x,y,w,h] [--ascii]
aic-cli bp to-save blueprints/wuling -o wuling_init.save.json
aic-cli bp sim blueprints/wuling --duration 24h --warmup 1h --policy out-before-in --save-out wuling_24h.save.json

# 4. 地区存档与离散仿真引擎（✅ 已实现，不依赖蓝图，支持存档 -> 存档断点续跑）
aic-cli sim info wuling_24h.save.json
aic-cli sim check wuling_24h.save.json
aic-cli sim preview wuling_24h.save.json
aic-cli sim run wuling_24h.save.json --duration 12h --save-out wuling_36h.save.json
```

### 2. HTTP & WebSocket API（`aic-server`）

直接复用核心 crate 的原生领域结构体，启动方式为 `aic-server [--host 127.0.0.1] [--port 3001] [--data-dir .] [--web-dir web/dist]`：

- **已实现只读接口**：
  - `GET /api/health`：存活检查
   - `GET /api/catalog`：全量物品、建筑（含尺寸/模式/物理端口/覆盖范围）、配方与地区基地预设
  - `GET /api/blueprints`：扫描 `<data-dir>/blueprints` 返回可用地区与基地摘要
  - `GET /api/blueprints/{region}`：加载指定地区蓝图并装配为原生 `RegionSave` 与 `ValidationReport`
- **后续增量扩展**：
   - 会话与编辑接口（`/api/session/*`）、蓝图/存档保存、`POST /api/plan`
   - `WS /ws/session`：推送紧凑的 2Hz 离散运行态帧至前端 `simFrameBuffer`，驱动 60fps 帧间插值动画
   - 边界划分、帧与命令的初始契约见 [design/04-runtime-boundary.md](./design/04-runtime-boundary.md)

---

## 四、分阶段实施路线与当前进度

### Phase 1a：内置静态数据底座与 CLI 查询（✅ 已完成）
- [x] 建立 Rust 多 crate 工作区与跨平台 `justfile`。
- [x] 完成 `crates/aic-data` 按领域内聚架构，补全四号谷地与武陵全链条 **128 项物品、60 项建筑、184 条配方、8 项标准组合配方、28 条显式默认优先级**（附默认配方图无环单测守卫）及地区/基地完整约束。
- [x] 实现无框线中文对齐排版器（`render/columns.rs`）与 `aic data` 终端查询，并手工同步 `docs/game/` 参考表。

### Phase 1b：确定性规划引擎与 `aic plan` 统一多树分析（✅ 已完成）
- [x] 实现 `crates/aic-planner` 全套核心模块：两层不动点收敛求解、建筑上限截断回退、副产物抵扣回收、单配方自返料、正增益种植闭环、固定激活消耗、环境发射设备维持与物品稳态速率汇总。
- [x] 支持中间或共享产物的稳态总产速控制（TOML `[productions]`）与标准/自定义组合配方，自动核算下游内部消耗、净余入仓与控产缺口。
- [x] 实现统一多树结构与无框线多列依赖树渲染（`render/tree.rs`），共享中间产物自动独立成树且全树台数与全局 BOM 严格守恒。
- [x] 沉淀 `plans/valley_iv_graduation.toml` 与 `plans/wuling_graduation.toml` 毕业产线配置并通过工作区测试。

### Phase 2：真实 2D 蓝图校验、地区存档与离散仿真验厂（✅ 已完成）
- [x] 补齐全量建筑与精确物理端口定义（采用倒置后缀命名规范），沉淀四号谷地 4 座基地与武陵 3 座基地的纯内部 ID 极简 JSON 蓝图（`blueprints/`）。
- [x] 实现 `aic-sim`：双层空间碰撞校验、多基地网格拓扑编译、逆拓扑推拉分层调度、桥接器双通道/分合流仲裁/10s 限流窗/多通道反应池/明晦衡阵列与 2Hz 三阶段离散 Tick。
- [x] 建立地区存档（`RegionSave`）流水线与按语义坐标锚点的鲁棒恢复引擎，将预热与物理推演解耦，实现 `aic sim run | check | preview | info`。
- [x] 独立 `aic-blueprint` 插件 crate（解耦基地实景 `BaseFactory` 与可复用相对坐标蓝图模板 `Blueprint`，提供 `stamp`/`capture`/`rotate_cw` 与目录加载器）及 `aic bp check | preview | to-save | sim`。

### Phase 3：可视化工作台、游戏视觉资源与桌面交付（🚧 进行中）
- [x] 实现极薄 HTTP 服务 `aic-server`（`axum` + `tokio` + `tower-http`），统一单一可读写 `data_dir` 与 `--web-dir` 静态托管，暴露 `/api/health`、`/api/catalog`、`/api/blueprints`、`/api/blueprints/{region}`。
- [x] 搭建 `web/` 终末地亮色 2D 俯视蓝图检视器（React 19 + PixiJS 8 + Tailwind CSS 4 + Zustand），支持地区/基地切换、双层显隐、管道专注、选中检视、静态链路追踪与可替换视口契约。
- [x] 搭建独立 Tauri 2 桌面交付壳 `desktop/`，进程内绑定随机端口启动 `aic-server`、安装态首次自动复制内置蓝图至 `data_dir` 并随包交付 `aic-cli` 与 `aic-server` 可执行文件。
- [ ] 梳理并接入游戏物品图标与自研 2D 纯矢量俯视图，区分不可建造物件（仅俯视图、无 Icon）与标准底座/显式管口表现（详见 [design/03-visual-and-map.md](./design/03-visual-and-map.md)）。
- [x] 打通设备—配方—物品三向静态联动：建筑候选配方、物品产出/消耗反查、可切换上下游的合成链，物品条全链路可点击跳转。
- [x] 侧栏信息密度重构：四档自适应宽度（280/300/340/380）、侧栏图片降为 128px 识别尺寸、端口/链路/BOM/图例折叠、配方限量展示。
- [x] 统一视觉字体与字号：自托管 MiSans（全字重变量）+ JetBrains Mono，建立 11 / 11.5 / 14 三档字号并禁止同行混用；所有限量列表在末尾提供一次性「展开全部」，折叠后状态清零。
- [ ] 接入 `WS /ws/session` 实时 2Hz 离散仿真推演、60fps 物流动画与在画布内联动展示稳态统计/告警。
- [ ] 按 `features/` 准入取向逐步抽取运行态控制、存档库、指标图表等共享切片，并保持 `domain/` 纯逻辑边界（详见 [design/04-runtime-boundary.md](./design/04-runtime-boundary.md)）。
- [ ] 落地独立工艺图工作区（合成链 / 全部配方 / 设备配方浏览），侧栏只保留一跳展示（详见 [design/04-runtime-boundary.md](./design/04-runtime-boundary.md)）。
- [ ] 扩展交互式蓝图编辑、产线规划工作台、本地持久化读写以及可选 3D 视口渲染器。
- [ ] 远期：核实各基地周边水源/酸液/气井分布，在基地可建造生产区外围可视化呈现周边资源带与就近外置的净水节点对接区（详见 [design/03-visual-and-map.md](./design/03-visual-and-map.md)）。
