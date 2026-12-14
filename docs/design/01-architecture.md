# 子包结构与核心流水线

> 记录各 crate 的职责边界与三条主流水线，帮助定位“某个能力应该改在哪”。
> 具体文件清单不在这里逐项抄录——目录会变，`cargo doc` 与仓库本身就是准确来源。
> 依赖关系图与技术选型见 [01-plan.md](../01-plan.md)，前后端边界见 [04-runtime-boundary.md](./04-runtime-boundary.md)。

---

## 一、子包职责

| 子包 | 职责 | 关键入口 |
| :--- | :--- | :--- |
| `aic-data` | 游戏静态数据的唯一来源：物品、建筑、配方、地区与优先级；只依赖 `serde`，不含算法 | `CATALOG`、各 `*_GROUPS` |
| `aic-planner` | 确定性静态规划：优先级展开、上限截断回退、副产抵扣、闭环收敛、环境维持 | `plan(&PlanRequest)` |
| `aic-sim` | 地区存档、基地实体校验、拓扑编译与 2Hz 固步仿真；不依赖蓝图插件 | `RegionSave`、`region_simulate` |
| `aic-blueprint` | 蓝图文档：`placement` / `info` / `requirements` 三段，落位、反向提取与地区种子装配 | `Blueprint`、`stamp`、`to_test_factory`、`load_region_blueprints` |
| `aic-cli` | 参数解析、配置加载与终端渲染；不写业务计算 | `commands/*`、`render/*` |
| `aic-server` | 极薄 HTTP 层：把原生领域结构序列化出去，可选托管前端静态产物 | `build_router_with_web` |
| `web/` | 浏览器端：目录消费、几何展开、静态拓扑、PixiJS 渲染与实体导航 | `store/*`、`domain/*`、`engine/*` |
| `desktop/` | Tauri 2 壳：进程内启动 `aic-server`，打包前端产物与随附可执行文件 | `desktop/src/main.rs` |

数据流是单向的：`aic-data` 被规划器、仿真、服务与 CLI 消费；`aic-blueprint` 依赖仿真但不反向；`web/` 只通过 HTTP 拿数据，不直接依赖任何 Rust crate。

---

## 二、流水线 A：静态规划与依赖树

```text
1. 场景加载（aic-cli::config）
   TOML → PlanRequest：地区、净目标、中间产物控产、配方覆写/禁用、外部直供、上限覆写
        ↓
2. 规则合并（aic-planner::request）
   默认优先级链 + 地区限制 + 用户覆写 → EffectiveRules
        ↓
3. 两层不动点收敛（resolver + cycle + environment）
   内层：优先级分配、建筑上限截断回退、副产抵扣回收、控产余缺、正增益闭环
   外层：按实建台数回灌固定激活消耗与环境发射设备维持
        ↓
4. 依赖图与统一多树（graph + report）
   Kahn 拓扑分层 → 共享中间产物独立成树 → 合并目标树与环境维持
   → 物品稳态速率、设备 BOM、资源占比、净副产、功耗、告警
        ↓
5. 终端渲染（aic-cli::render）
```

关键不变量：同一份输入必须得到同一结果；触顶回退与告警都要可解释。

---

## 三、流水线 B：蓝图落位、存档与离散仿真

```text
1. 输入装配
   aic-blueprint::io 加载并落位 → 初始 RegionSave（tick = 0）
   或直接从文件读取已有存档
        ↓
2. 空间展开与校验（aic-sim::factory）
   双层空间展开 → BaseGrid + ValidationReport（errors / warnings + 结构化 issues）
        ↓
3. 拓扑编译与恢复（compiler + save::restore）
   多基地网格拍平为整数索引表；若存档带运行态快照，按锚点恢复并清洗非法项
        ↓
4. 固定步长推演（aic-sim::tick）
   Phase A 资源与结算 → Phase B 逆拓扑推拉物流 → Phase C 开机与区域规则
   预热只影响观测窗口，不影响物理轨迹
        ↓
5. 导出与报告（save::restore + metrics）
   拍摄新 WorldSnapshot → 新存档（可续跑）；按观测窗口输出吞吐、利用率与诊断
```

---

## 四、流水线 C：Web 检视与桌面交付

```text
1. 服务启动（aic-server 独立进程，或 desktop 进程内启动）
   绑定 data_dir，暴露 /api/*，可选托管 web/dist
        ↓
2. 数据加载
   静态定义：domain/catalogData 构建期导入 src/generated/*.json
   地区存档：store/blueprintStore 拉取 /api/blueprints/{region}
        ↓
3. 前端领域推导（domain/geometry + topology + recipes）
   建筑尺寸、旋转、端口、覆盖范围 → ResolvedBaseLayout + StaticTopology
        ↓
4. 视口渲染（engine/TopDownViewport）
   PixiJS 分层绘制，预留 simFrameBuffer 承接后续实时帧
```

几何展开放在前端是有意的：编辑与 hover 需要本地即时计算；但“合不合法”只由 Rust 判定，前端消费 `ValidationReport`，不复制规则。

---

## 五、三条流水线如何衔接

```text
规划 aic plan plans/<场景>.toml   → 依赖多树、稳态速率、设备 BOM
        ↓
摆放 blueprints/<地区>/<基地>.json → 按 BOM 落位为可复用蓝图
        ↓
校验 aic bp check / 画布检视       → 冲突与供电检查
        ↓
建档 aic bp to-save               → 初始存档（tick = 0）
        ↓
推演 aic sim run / aic bp sim     → 存档 → 存档，可断点续跑
```

---

## 六、改动落点速查

- 新增物品 / 建筑 / 配方 / 地区：只改 `aic-data`，并同步 `docs/game/`；
- 规划规则（优先级、抵扣、上限回退）：`aic-planner`；
- 空间规则（碰撞、供电、端口、上限）：`aic-sim::factory::validate`；
- 物流时序与调度：`aic-sim::compiler` + `aic-sim::tick`；
- 蓝图格式与落位：`aic-blueprint`；
- 终端呈现：`aic-cli::render`；
- 接口形态：`aic-server::routes`；
- 交互与视觉：`web/src/store`、`web/src/features`、`web/src/engine`。

改到跨层的规则时，先确认它属于“数据、规则还是表现”，再决定放在哪一层。
