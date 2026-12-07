# AGENTS.md — 协作方式与当前项目约定

本文件记录 `endfield-aic` 当前阶段的协作方式、架构约定与开发习惯，方便新会话快速对齐上下文。

---

## 一、协作原则（先于具体约定）

1. **所有约定均可演进**：文档里的内容代表当下阶段的共识，而不是一成不变的死规则。
2. **积极讨论、敢于提出不同想法**：最终拍板由项目作者确认，但作者的想法也可能存在盲区或随阶段变化。如果发现更合适的方案、潜在风险或值得重新权衡的设计，欢迎直接提出理由和取舍，一起讨论后再动手。
3. **先对齐、再大改**：涉及架构方向、交互形态或游戏实机规则拿不准的地方，先沟通确认，避免盲猜返工。

---

## 二、架构与技术偏好

1. **核心与 CLI 保持纯 Rust**：`aic-data`、`aic-planner`、`aic-sim`、`aic-cli` 目前尽量保持纯 Rust、无 C/C++ 系统库依赖，方便在 macOS / Windows（PowerShell 7）/ Linux 直接 `cargo build`。
2. **薄 CLI / 厚内核**：计算、求解、校验与仿真逻辑放在库 crate；`aic-cli` 专注参数解析、配置加载与终端渲染。
3. **数据驱动**：引擎逻辑尽量按通用机制分类实现，把具体数值、上限与默认优先级统一收口在 `crates/aic-data`，少对单条配方或单个设备写特判。
4. **轻量依赖**：现阶段优先复用已有的轻量自研模块（确定性优先级求解器、数组索引依赖图、无框线多列排版与树渲染器）；如果后续阶段有明显更优的库或方案，随时提出一起评估。

---

## 三、代码、注释与交互习惯

1. **统一中文**：代码注释（`//!`、`///`、`//`）、终端输出、错误信息（`thiserror` / `anyhow`）与测试断言说明统一使用中文。
2. **注释精简自包含**：
   - 说清楚当前模块、结构、函数或字段本身是什么、做什么即可；
   - 不在代码注释里举具体游戏实体例子，少跨文件引用无关模块；
   - 不在注释中提及 `temp/` 等未纳入 Git 追踪的本地文件路径。
3. **CLI 当前形态**：
   - `aic plan` 目前以 **TOML 场景配置文件**作为入口，默认只保留 **tree 模式**（统一多树结构 + 稳态汇总表）；后续若有新交互想法再按需扩展。
4. **工具链习惯**：
   - 优先用官方 Cargo 命令（`cargo add` / `cargo remove`）增删依赖；
   - `justfile` 在 Windows 侧使用 `pwsh.exe`。

---

## 四、游戏数据与文档维护

1. **代码即数据（Code-as-Data）**：游戏静态数据目前以强类型 Rust 常量手工维护在 `crates/aic-data/`，`docs/game/` 下的四份参考表同步人工维护，修改数据时记得两边保持一致。
2. **命名与分类口径**：
   - **倒置后缀命名法（文件名、强类型 ID、函数名通用）**：同类型或同概念的实体/模块/函数统一把**共同核心名词放在前面**，细分差异或变体使用**后缀**区分，不机械直译英文词序（如 `belt` / `belt_splitter` / `belt_connector`、`mining_rig_electric` / `mining_rig_hydro`、`pump_fluid` / `pump_acid_mk2` / `pump_gas`、`reactor_crucible` / `reactor_crucible_expanded`、`forge_of_luminance` / `forge_of_luminance_bipolar`、`transmuting_unit_solid_gas` / `transmuting_unit_fluid_gas`、`cuprium_red` / `cuprium_bright_gas_clear`、`battery_wuling_hc`、`tick_begin` / `tick_transfer` / `tick_finish`）；
   - 强类型 ID 统一使用英文 `snake_case`，布局 JSON 与仿真内核直接使用内部 ID，不做二次翻译；
   - 物品按官方 4 分类：`自然资源`、`工业产物`、`可用道具`、`功能道具`；
   - 建筑按官方 8 分类：`物流设备`、`资源开采`、`仓库存取`、`基础生产`、`合成制造`、`电力供应`、`功能设备`、`战斗辅助`；
   - 设备按官方 4 模式：`基础`、`固体`、`液体`、`气体`；
   - 配方文件按执行设备拆放在 `crates/aic-data/src/recipes/machines/`；
   - 激活机制统一称为「激活」与「激活消耗」。
3. **版本与排序**：
   - 使用游戏引入版本号 `GameVersion`（`V1_0` → `V1_7`），不用 `T1/T2/T3` 阶位标签；
   - `introduced_in` 只用于记录与排序，默认配方优先级显式写在 `crates/aic-data/src/recipes/priorities.rs`；
   - 地区、建筑、配方、基地列表按**先四号谷地、后武陵**、版本由低到高排列；
   - 默认优先级候选图保持有向无环（农作正增益循环除外），由 `aic-data` 单测协助校验。
4. **参考仓库**：`temp/` 已被 `.gitignore` 忽略，仅供离线核对参数，不入库也不盲信；有疑问的实机规则优先向作者确认。
5. **文档分工**：
   - `AGENTS.md`：协作方式与当前项目约定（本文件）；
   - `README.md`：项目简介与快速上手；
   - `crates/*/README.md`：各子 crate 的职责、目录结构与入口说明；
   - `docs/01-project-plan.md`：分阶段路线图、技术选型与进度；
   - `docs/design/`：子包结构设计与业务流水线；
   - `docs/game/`：静态游戏数据参考表。
   - 改动架构、命令或进度时顺手更新对应文档，清理过时或重复的描述。

---

## 五、Git 提交格式与提交前检查

- 提交信息采用 **Conventional Commits + 中文标题 + 空行 + 中文简述正文**：

```text
<type>(<scope>): <中文标题>

- <中文核心变更简述 1>
- <中文核心变更简述 2>
```

- 常用 `<type>`：`feat`、`fix`、`refactor`、`docs`、`test`、`chore`。
- 提交代码或数据改动前，跑一遍下面两条命令确认通过：

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
