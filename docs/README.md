# 文档索引

仓库文档分三块：**进度清单**在根目录 [TODO.md](../TODO.md)，**设计与架构说明**在 `docs/design/`，**游戏机制与数据口径**在 `docs/game/`。

---

## 入口与资源

| 文档 | 内容 |
| :--- | :--- |
| [../README.md](../README.md) | 项目介绍、快速上手、常用 `just` 命令与目录总览 |
| [../TODO.md](../TODO.md) | 唯一进度与下一步路线图 |
| [../AGENTS.md](../AGENTS.md) | 协作原则、代码风格与提交检查约定 |
| [./resources.md](./resources.md) | 官方 Wiki、社区数据、字体与素材来源记录 |

---

## 设计与架构（`docs/design/`）

| 文档 | 内容 |
| :--- | :--- |
| [01-architecture.md](./design/01-architecture.md) | 工作区子包分工、技术栈、核心流程与单人会话/保存事务模型 |
| [02-sim.md](./design/02-sim.md) | 2Hz 离散仿真引擎的三阶段推演、逆拓扑物流与存档恢复机制 |
| [03-visual-and-map.md](./design/03-visual-and-map.md) | 2D 俯视纯矢量渲染方案与基地外围资源带中长期规划 |
| [04-runtime-boundary.md](./design/04-runtime-boundary.md) | 前后端数据归属、构建期导出与缓存边界 |
| [05-ui-and-navigation.md](./design/05-ui-and-navigation.md) | 界面视觉语言、页面路由、覆盖层层级、`Esc` 规则与实体弹窗导航 |
| [06-game-mode.md](./design/06-game-mode.md) | 实时游戏模式边界、三层多存档、纯左键交互与分阶段规划 |

---

## 游戏规则与数据口径（`docs/game/`）

与 `crates/aic-data/` 保持同步，记录实机机制与静态数据表：

| 文档 | 内容 |
| :--- | :--- |
| [01-items.md](./game/01-items.md) | 物品目录、物理形态与分类 |
| [02-buildings.md](./game/02-buildings.md) | 建筑目录、占地、端口与摆放范围 |
| [03-recipes.md](./game/03-recipes.md) | 全量原子配方、组合配方与激活/环境条件 |
| [04-regions.md](./game/04-regions.md) | 地区规格、基地尺寸、矿产配额与默认配方优先级链 |
| [05-logistics.md](./game/05-logistics.md) | 传送带、高架管道、暗管与仓库存取线规则 |
| [06-power.md](./game/06-power.md) | 供电覆盖、热能池发电与断电机制 |
| [07-production.md](./game/07-production.md) | 加工设备、反应池、激活口与明/晦/衡阵列机制 |
| [08-tick.md](./game/08-tick.md) | 2Hz 固定拍长、冷却与结算时序 |
| [09-overflow.md](./game/09-overflow.md) | 满仓溢流、储存箱上传与堵料处理 |
