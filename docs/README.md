# 文档索引

> 文档记录当前做法与设计取舍，改动代码或规则时顺手保持同步。游戏数值以 `crates/aic-data/` 为准，界面样式变量以 `web/src/index.css` 为准。

## 项目与工程设计

1. [TODO.md](../TODO.md) — 待办事项清单
2. [01-plan.md](./01-plan.md) — 长期目标、技术选型与阶段状态
3. [02-resources.md](./02-resources.md) — 社区开源工具、解包数据与资产参考
4. [03-review.md](./03-review.md) — 后续演进的架构参考与工程改进项
5. [design/01-architecture.md](./design/01-architecture.md) — 各子包分工与三条核心业务流程
6. [design/02-sim.md](./design/02-sim.md) — 离散仿真引擎的取舍与性能特征
7. [design/03-visual-and-map.md](./design/03-visual-and-map.md) — 2D 俯视图绘制思路与基地外围资源区规划
8. [design/04-runtime-boundary.md](./design/04-runtime-boundary.md) — 前后端职责分工与数据流向
9. [design/05-ui-language.md](./design/05-ui-language.md) — 界面风格、字体、色彩与排版思路
10. [design/06-entity-navigation.md](./design/06-entity-navigation.md) — 物品、配方、设备互跳弹窗与合成树设计
11. [design/07-ui-system.md](./design/07-ui-system.md) — 页面布局、全局弹窗与按键返回规则
12. [design/08-game-mode.md](./design/08-game-mode.md) — 实时游戏模式架构、纯左键交互状态机与分阶段规划

---

## 游戏资料（`game/`，与 `crates/aic-data/` 同步）

### 静态数据表
1. [game/01-items.md](./game/01-items.md) — 物品列表
2. [game/02-buildings.md](./game/02-buildings.md) — 建筑规格与端口
3. [game/03-recipes.md](./game/03-recipes.md) — 配方周期、速率与特殊条件
4. [game/04-regions.md](./game/04-regions.md) — 地区资源上限、基地尺寸与默认配方优先级

### 游戏机制说明
5. [game/05-logistics.md](./game/05-logistics.md) — 传送带、管道、多口设备与仓库存取线
6. [game/06-power.md](./game/06-power.md) — 电力系统、建筑开关、燃料参数与冷启动
7. [game/07-production.md](./game/07-production.md) — 激活消耗、环境维持、明晦阵列与 `10s` 配额
8. [game/08-tick.md](./game/08-tick.md) — 底层 Tick 时序、推拉调度与阻尼优先级
9. [game/09-overflow.md](./game/09-overflow.md) — 溢流规则、反应池阻塞清槽与满仓防堵
