# 总体设计与文档导航

`endfield-aic` 是《明日方舟：终末地》集成工业（AIC）的本地工具集：把游戏静态数据、稳态产线规划、蓝图装配与校验、2Hz 离散仿真，以及一个单人本地实时游戏工作台放在同一个仓库里。所有用户数据都留在本机，没有账号、联机或云端服务。

本页只交代总体结构和阅读顺序。详细内容分两组：

- [docs/design/](./design/)：程序设计，说明代码怎么分层、数据怎么流、每个程序流程怎样执行、状态怎样保存。
- [docs/game/](./game/)：游戏玩法设计，说明规则、数值口径、物品、设备、配方、地区、物流、电力、生产、Tick 与存档内容。
- 进度与待办仍只在 [TODO.md](../TODO.md) 维护；外部资料来源在 [resources.md](./resources.md)。

---

## 一、系统组成

```text
                           ┌──────────────────────────────┐
                           │            用户入口           │
                           │  CLI │ 浏览器网页 │ Tauri 桌面 │
                           └──────┬───────┬───────────────┘
                                  │       │ HTTP / WebSocket（仅本机）
                                  │       ▼
                                  │   aic-server（请求校验、静态托管、通信）
                                  │       │
                                  ▼       ▼
   aic-cli ─── aic-planner ── 规划求解与报表
      │
      ├───────── aic-blueprint ── 蓝图文档、几何变换、场景装配
      │                │
      ├───────── aic-sim ──────── 工厂编译、2Hz 仿真、地区存档
      │                │
      └───────── aic-game ────── 多存档、历史桶、实时会话、单所有者运行时
                       │
                   aic-data ───── 物品 / 建筑 / 配方 / 地区静态目录
```

| 模块 | 职责 | 依赖 |
| :--- | :--- | :--- |
| `aic-data` | 静态目录与规则表：物品、建筑、配方、地区、默认优先级、环境域能力、阵列相位规则 | 仅 `serde` |
| `aic-sim` | 单地区存档数据结构、基地静态校验、拓扑编译、`SimWorld` 离散推演、运行态拍摄/恢复、稳态报告 | `aic-data` |
| `aic-blueprint` | 蓝图三段式文档模型、旋转/平移/结构化校验、落位与提取、按 `requirements.intended` 装配地区场景 | `aic-data`、`aic-sim` |
| `aic-planner` | 按目标与优先级求解稳态流量，输出依赖图、依赖树、设备/阵列用量、环境与资源核算 | `aic-data` |
| `aic-game` | 单文件多存档、三档历史桶、单人实时会话、单一所有者命令循环与 2Hz 截止时间、投影协议、蓝图目录缓存 | `aic-blueprint`、`aic-data`、`aic-sim` |
| `aic-server` | 薄 HTTP + WebSocket 服务壳、源站校验、压缩、静态前端托管与 SPA 回退 | `aic-game`、`aic-planner`、`aic-sim`、`aic-blueprint` |
| `aic-cli` | 薄 CLI：`data` / `plan` / `blueprint` / `sim` | `aic-data`、`aic-planner`、`aic-sim`、`aic-blueprint` |
| `web` | React + Zustand + PixiJS + React Flow 前端：实时主舞台、存档、蓝图、图鉴、配方分析、设置 | 只通过 HTTP / WS 调后端 |
| `desktop` | Tauri 2 独立交付壳：以子进程拉起随包 `aic-server`，绑定随机本机端口，随包带入内置蓝图与静态前端 | `aic-server` |

---

## 二、三个核心模型

1. **静态目录决定“能做什么”**：`ItemDef` 描述物品形态与燃料；`BuildingDef` 描述设备模式、占地、端口、供电与空间覆盖；`RecipeDef` 描述工艺周期、输入输出、兼容建筑、环境要求与激活消耗；`RegionDef` 描述地区能力、资源上限与基地规格。代码内核不硬编码单个配方或设备特例。
2. **基地实景是“摆了什么”**：`BaseFactory` 保存建筑摆放、传送带与管道折线、暗管配对和冷启动库存；多座基地组成一个地区的 `RegionSave`。蓝图是同一份摆放的归一化、可平移旋转的可复用文档。
3. **运行态是“推进到哪里”**：`SimWorld` 是按固定拍长推进的物理世界；`WorldSnapshot` 保存设备缓存、配方通道、物流格槽、资源配额余数与随机数状态。游戏模式再把多个地区的 `RegionSave`、统计与历史、当前查看状态打包成一份存档。

游戏状态固定保存为三份事实：

- **存档槽**只是归类与展示名的容器；真正的一份份**存档**按保存时间排在槽位下。
- **一份存档（快照）** 是一个单文件 JSON，包含当时全部地区的布局、仓库、当前运行态、统计与历史。
- **存档元信息**写明这是手动保存还是自动存档、当时游戏拍号（`tick`）与查看视角，供时间线展示与回档。

游戏没有“是否已保存”状态：会话存活期间按真实时间每 10 分钟自动保存一次，手动保存/切档前/退出前都会新增一份存档。`GameRuntime` 只有一个状态所有者任务，会话、存档、连接、视角、推进与自动存档共用一条命令队列，保存时不存在其他任务同时改动内存状态。

---

## 三、玩法主流程

```text
选择地区与开局（空白 / 内置蓝图）→ 每个地区各自建立共享总仓、基地布局与历史
→ 实时推进：采集 / 加工 / 物流 / 供电 / 环境与阵列
→ 手动保存或每 10 分钟自动存档（或退出时保存）
→ 读档 / 回档到某条时间线 → 继续运行
```

操作上，网页或桌面端在 `/` 主舞台进行游戏；无会话时看到开始界面，进入会话后看到 2Hz 基地画布与顶部/底部 HUD。局内可调节总仓库存、暂停/继续、切换倍率、单步推进与切基地；`/saves` 管理存档和快照，`/blueprints` 管理蓝图，`/gallery` 查图鉴，`/plan` 做静态规划，`/settings` 查看与恢复随包数据。

---

## 四、文档索引

### 程序设计（[docs/design/](./design/)）

| 文档 | 内容 |
| :--- | :--- |
| [01-architecture.md](./design/01-architecture.md) | 模块分工、依赖方向、运行拓扑、数据归属、并发与权威 |
| [02-data.md](./design/02-data.md) | 静态目录结构、强类型 ID 与紧凑索引、导出给前端的 JSON |
| [03-planner.md](./design/03-planner.md) | 规划请求、工艺展开、优先级/副产/闭环、环境与激活核算、输出结构 |
| [04-blueprint.md](./design/04-blueprint.md) | 蓝图文档、校验、旋转落位、提取、按地区装配种子 |
| [05-simulation.md](./design/05-simulation.md) | `RegionSave`、编译产物、`SimWorld`、三阶段 Tick、拍摄/恢复、报告 |
| [06-session.md](./design/06-session.md) | 单一所有者、统一命令队列与截止时间、投影帧、WebSocket 连接身份与命令 |
| [07-saves.md](./design/07-saves.md) | 单文件快照格式、原子提交、自动保存/读档/删档/删快照流程与历史桶 |
| [08-server.md](./design/08-server.md) | HTTP 接口、错误映射、源站限制、静态托管、随包数据恢复、桌面退出 |
| [09-frontend.md](./design/09-frontend.md) | 路由、状态仓库、传输客户端、数据展开、主要页面与本地交互流程 |
| [10-visual-and-canvas.md](./design/10-visual-and-canvas.md) | 画布渲染、图层与视觉语言、覆盖层层级、`Esc` 规则与实体导航 |
| [11-desktop-build.md](./design/11-desktop-build.md) | 桌面壳启动、数据目录、打包、`just` 任务与提交前检查 |
| [12-cli.md](./design/12-cli.md) | 命令行参数、数据/规划/蓝图/仿真子命令的完整执行流程 |

### 游戏玩法设计（[docs/game/](./game/)）

| 文档 | 内容 |
| :--- | :--- |
| [00-overview.md](./game/00-overview.md) | 玩法总览、地区/基地/资源开局、操作与一整局的完整流程 |
| [01-items.md](./game/01-items.md) | 全量物品参考表：ID、名称、物态、分类与燃料参数 |
| [02-buildings.md](./game/02-buildings.md) | 全量建筑参考表：模式、占地、耗电/发电、端口、覆盖与摆放范围 |
| [03-recipes.md](./game/03-recipes.md) | 全量配方参考表：周期、输入输出、激活消耗、环境与兼容设备 |
| [04-regions.md](./game/04-regions.md) | 地区规格、基地尺寸与资源上限、默认配方优先级链 |
| [05-logistics.md](./game/05-logistics.md) | 传送带/管道、双层空间、物流功能件、多物理口、共享总仓与协议储存箱 |
| [06-power.md](./game/06-power.md) | 协议核心供电、断电规则、手动开关、燃料发电、冷启动 |
| [07-production.md](./game/07-production.md) | 激活槽位、环境域与发射器、明/晦/衡阵列、有限资源补给、随机产出、反应池 |
| [08-tick.md](./game/08-tick.md) | 2Hz 最小公共节拍、三阶段时序、逆拓扑推拉调度与阻尼规律 |
| [09-overflow.md](./game/09-overflow.md) | 阻尼溢流、协议储存箱用法、销毁终端、衡阵列满仓临界点 |
| [10-saved-state.md](./game/10-saved-state.md) | 游戏中哪些状态会被保存、保存点包含什么、读档/回档恢复什么 |
