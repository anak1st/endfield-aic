# 文档索引与排布规则

> 工程规范、代码注释要求、数据纪律与 Git 提交规范统一收口在仓库根目录 [AGENTS.md](../AGENTS.md)。

## 一、命名与排布规则

1. **按阅读优先级编号**：文档文件名以两位数字前缀 `01-`、`02-`、`03-`… 开头。
2. **小写连字符英文**：文件名与目录名使用小写 `kebab-case`。
3. **子目录不加编号**：按主题拆分子目录（如 `design/`、`game/`）不加数字前缀，目录内文档继续使用两位数字编号。
4. **入口文件**：`README.md` 作为导航索引，不加数字前缀。

---

## 二、核心设计与技术文档

1. [01-project-plan.md](./01-project-plan.md) — 分阶段路线图、技术选型、CLI/API 规划与当前进度
2. [design/01-crate-architecture-and-pipeline.md](./design/01-crate-architecture-and-pipeline.md) — 各 crate 模块结构与规划/仿真两条核心业务流水线
3. [02-endfield-mechanics.md](./02-endfield-mechanics.md) — 已验证的终末地工业（AIC）核心机制与地区/基地数值基准
4. [03-simulation-deepdive.md](./03-simulation-deepdive.md) — 离散仿真底层 Tick 逻辑、多基地爆仓与性能深度分析
5. [04-community-resources.md](./04-community-resources.md) — 社区开源工具、解包数据与俯视图资产参考清单

---

## 三、游戏静态数据参考表（`game/`，人工维护）

与 `crates/aic-data/` 同步手工维护，便于查阅与核对：

1. [game/01-items.md](./game/01-items.md) — 物品数据参考表（按官方 4 分类）
2. [game/02-buildings.md](./game/02-buildings.md) — 建筑、版本、模式、占地、耗电与端口参考表（按官方 8 分类）
3. [game/03-recipes.md](./game/03-recipes.md) — 配方、周期、速率、激活消耗与环境要求参考表（按执行设备分节）
4. [game/04-regions-and-priorities.md](./game/04-regions-and-priorities.md) — 默认配方优先级链、地区资源/建筑上限与工业基地约束
