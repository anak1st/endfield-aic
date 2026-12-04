# 文档目录与排布规范

## 一、文档排布与命名规则

1. **按阅读优先级编号**：文档文件名以两位数字前缀 `01-`、`02-`、`03-`… 开头，按推荐阅读顺序排列。
2. **小写、明确的英文**：文件名与目录名统一使用小写英文单词，以连字符 `-` 分隔（kebab-case），见名知意。
3. **子文件夹不加数字前缀**：按主题拆分子目录时（如 `design/`、`game/`、`guides/`、`reference/`），目录名**不加**数字前缀；目录内部文档同样遵循 `01-`、`02-`、`03-` 阅读优先级编号。
4. **入口索引文件**：目录根部的 `README.md` 作为导航与规则说明，不加数字前缀。

---

## 二、推荐阅读顺序（新会话快速上手）

> 新开会话继续开发时，只需按序通读以下 1 → 5 份核心文档即可掌握全部工程规范、已锁定决策与当前进度：

1. [01-project-plan.md](./01-project-plan.md) — **必读**：项目总规划、工程与术语规范、技术选型（含已否决库避坑）、当前进度与下一步任务
2. [design/01-crate-architecture-and-pipeline.md](./design/01-crate-architecture-and-pipeline.md) — **必读**：各子包文件结构职责与规划/仿真两条核心业务流水线
3. [02-endfield-mechanics.md](./02-endfield-mechanics.md) — 已验证的终末地工业（AIC）核心机制、版本更正记录与武陵极限验厂基准
4. [03-simulation-deepdive.md](./03-simulation-deepdive.md) — 离散仿真底层 Tick 逻辑、多基地爆仓与性能深度分析
5. [04-community-resources.md](./04-community-resources.md) — 社区开源工具、解包数据与俯视图资产参考清单

---

## 三、内核数据人工审查表（`game/`，自动生成）

> 以下文档均由 `cargo run -p aic-cli -- data export-docs` 直接从 `crates/aic-data` 同步导出。**请勿手工修改**，发现数据误差时直接修正 `crates/aic-data` 后重新导出。

1. [game/01-items.md](./game/01-items.md) — 物品数据审查表（按官方 4 大物品分类）
2. [game/02-buildings.md](./game/02-buildings.md) — 建筑、引入版本、运行模式、占地、电力与端口审查表（按官方 8 大建筑分类）
3. [game/03-recipes.md](./game/03-recipes.md) — 配方、周期、每分钟速率、激活消耗与环境要求审查表（按具体设备本身分节）
4. [game/04-regions-and-priorities.md](./game/04-regions-and-priorities.md) — 默认配方优先级链、地区资源/设备上限与工业基地约束审查表
