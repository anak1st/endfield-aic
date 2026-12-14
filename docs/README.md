# 文档索引与排布规则

> 协作方向与项目共识见仓库根目录 [AGENTS.md](../AGENTS.md)。
> 文档记录当前做法与理由；UI 数值以 `web/` 的 token 为准，游戏数据以 `aic-data/` 为准，规则调整时同步更新对应文档即可。

## 一、排布规则

1. **短文件名 + 两位数字序号**：按阅读先后顺序编号（`01-`、`02-`…），使用简短小写英文命名。
2. **职责分离**：项目文档放在顶层，工程设计放在 `design/`，所有游戏数据与机制资料统一放在 `game/`，互不混杂。
3. **入口文件**：`README.md` 作为导航索引，不加数字前缀。

---

## 二、项目与工程设计文档

0. [TODO.md](../TODO.md) — **当前执行清单与进度**（根目录，随做随更新）
1. [01-plan.md](./01-plan.md) — 长期路线、技术选型与阶段状态
2. [02-resources.md](./02-resources.md) — 社区开源工具、解包数据与资产参考清单
3. [03-review.md](./03-review.md) — 架构评审结论、问题清单与演进顺序
4. [design/01-architecture.md](./design/01-architecture.md) — 工作区子包架构与规划/仿真业务流水线
5. [design/02-sim.md](./design/02-sim.md) — 离散仿真内核工程设计、压测策略与性能评估
6. [design/03-visual-and-map.md](./design/03-visual-and-map.md) — 2D 俯视结构图与基地外围资源区长期规划
7. [design/04-runtime-boundary.md](./design/04-runtime-boundary.md) — 前后端边界、四类数据、静态定义交付与前端目录归属
8. [design/05-ui-language.md](./design/05-ui-language.md) — 字体、色彩与信息密度
9. [design/06-entity-navigation.md](./design/06-entity-navigation.md) — 实体导航、全局弹窗与合成链设计
10. [design/07-ui-system.md](./design/07-ui-system.md) — 壳层、工作区、侧栏与覆盖层的结构

---

## 三、游戏资料（`game/`，按基础数据 → 机制 → 底层原理排序）

### 静态数据参考表（与 `crates/aic-data/` 同步维护）
1. [game/01-items.md](./game/01-items.md) — 物品静态表（官方 4 分类）
2. [game/02-buildings.md](./game/02-buildings.md) — 建筑静态表（官方 8 分类、模式、占地、耗电与端口）
3. [game/03-recipes.md](./game/03-recipes.md) — 配方静态表（周期、速率、激活消耗与环境要求）
4. [game/04-regions.md](./game/04-regions.md) — 地区资源上限、工业基地规格与默认配方优先级

### 核心游戏机制与底层原理
5. [game/05-logistics.md](./game/05-logistics.md) — 基础物流通道、双层空间、多口设备与仓库/协议储存箱
6. [game/06-power.md](./game/06-power.md) — 电力系统、建筑开关权限、7 种燃料基准与冷启动
7. [game/07-production.md](./game/07-production.md) — 激活消耗、环境发射器、5×5 明/晦/衡阵列与 `10s` 资源配额
8. [game/08-tick.md](./game/08-tick.md) — 底层 Tick 时序、推拉调度与 7 条阻尼优先级原理
9. [game/09-overflow.md](./game/09-overflow.md) — 溢流原理、反应池双通道阻塞清槽与满仓边界防堵
