# 文档目录与排布规范

## 一、文档排布与命名规则

1. **按阅读优先级编号**：文档文件名以两位数字前缀 `01-`、`02-`、`03-`… 开头，按推荐阅读顺序排列。
2. **小写、明确的英文**：文件名与目录名统一使用小写英文单词，以连字符 `-` 分隔（kebab-case），见名知意。
3. **子文件夹不加数字前缀**：按主题拆分子目录时（如 `design/`、`architecture/`、`guides/`、`reference/`），目录名**不加**数字前缀；目录内部文档同样遵循 `01-`、`02-`、`03-` 阅读优先级编号。
4. **入口索引文件**：目录根部的 `README.md` 作为导航与规则说明，不加数字前缀。

---

## 二、当前文档阅读顺序

1. [01-project-plan.md](./01-project-plan.md) — 项目总体规划、主流库选型、CLI/API 形态与分阶段路线图
2. [02-endfield-mechanics.md](./02-endfield-mechanics.md) — 已验证的终末地工业（AIC）核心机制与武陵极限验厂基准
3. [03-simulation-deepdive.md](./03-simulation-deepdive.md) — 离散仿真底层 Tick 逻辑、多基地爆仓与性能深度分析
4. [04-community-resources.md](./04-community-resources.md) — 社区开源工具、解包数据与俯视图资产参考清单

### 子目录：`design/`（架构与模块设计）
1. [design/01-crate-architecture-and-pipeline.md](./design/01-crate-architecture-and-pipeline.md) — 各子包文件结构职责与规划/仿真两条核心业务流水线

### 子目录：`game/`（内核内置游戏数据审查表）
> 以下文档均由 `cargo run -p aic-cli -- data export-docs` 直接从 `crates/aic-data` 同步生成，供人工逐项审查核对。

1. [game/01-items.md](./game/01-items.md) — 物品数据审查表
2. [game/02-buildings.md](./game/02-buildings.md) — 建筑、占地、电力与端口审查表
3. [game/03-recipes.md](./game/03-recipes.md) — 配方、周期、每分钟速率、激活消耗与环境要求审查表
4. [game/04-regions-and-priorities.md](./game/04-regions-and-priorities.md) — 地区资源/设备上限、基地规格与默认配方优先级审查表
