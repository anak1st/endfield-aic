# 终末地（AIC）社区解包、俯视图与工业工具参考清单

本文档汇总当前可公开查阅的《明日方舟：终末地》工业系统（AIC）社区资料、解包数据仓库与开源仿真/蓝图工具，按**“我们要解决的具体问题”**分类整理，方便逐个查看验证。

---

## 一、快速对照索引（按用途）

| 你想解决什么问题 | 优先看哪个 | 核心内容 |
| :--- | :--- | :--- |
| **找官方风格 2D 建筑俯视图** | `hsyhhssyy/IndustrialPlanner` + `Endfield-Building-TopView-Assets` | 社区整理的建筑俯视图贴图与物流动画资源 |
| **查设备尺寸（`W×H`）与输入/输出口位置** | `hsyhhssyy/IndustrialPlanner`、`rmxlinux/EndfieldData` | `portMetadata` 端口元数据 / `FactoryBuildingTable.json` |
| **看带流动画的俯视图蓝图自动排线** | `fypklanfanqie/endfield-auto-generate-blueprint` | 物品准入口图标、俯视图贴图、自动生成蓝图 |
| **查原始解包配置表（`TableCfg`）** | `rmxlinux/EndfieldData`、`OoWJZZoO/endfield-recipes` | `FactoryBuildingTable`、`FactoryMachineCraftTable` 及 Python 解析脚本 |
| **查物品/配方/蓝图码格式与机制** | `https://www.akedata.wiki/`（`AKEData`） | 非官方资料库、配方追踪、AKEBluePrint 跨服蓝图转换 |

---

## 二、重点资源详情

### 1. AKEData 资料站（游戏数据总库 & 蓝图工具）
- **地址**：<https://www.akedata.wiki/>
- **关联开源库**：GitHub `NagiYume/AKEDatabase`
- **说明**：
  - 上游社区计算器（如 `temp/factoriolab`）的 `meta["game-data-source"]` 即标注源自 `"akedata"` 体系数据源。
  - 提供全量道具、配方、设备、干员、敌人的解包检索与机制整理。
  - 站内还提供 **AKEBluePrint（跨服蓝图转换）** 等实用工具，可顺带用于研究游戏内官方蓝图码结构。

### 2. IndustrialPlanner（开源网页可运行 AIC 仿真器 + 俯视图资产）
- **GitHub**：<https://github.com/hsyhhssyy/IndustrialPlanner>
- **在线体验**：
  - 国际站：<https://endfield.anonymous-test.top/>
  - 大陆镜像：<https://endfield.amiyabot.com/>
- **俯视图资产端点**（见其仓库 `AGENTS.md` 说明）：
  - <https://hsyhhssyy.github.io/Endfield-Building-TopView-Assets/>
- **重点看什么**：
  - 技术栈与本项目规划高度一致（`TypeScript + React + PixiJS + MobX`）。
  - 仓库内已处理 `portMetadata`、`occlusionMetadata` 等建筑元数据，明确记录了建筑占地、传送带/管道输入输出口坐标、朝向及优先级。
  - 支持最高 16 倍速仿真、堵料/缺料/电力检查、蓝图导入导出与多基地布局。

### 3. endfield-auto-generate-blueprint（自动产线规划 & 俯视图）
- **GitHub**：<https://github.com/fypklanfanqie/endfield-auto-generate-blueprint>
- **重点看什么**：
  - 浏览器端自动化产线与蓝图生成工具。
  - 仓库介绍中带有**物品准入口图标、俯视图贴图以及物流流动动画**，适合参考“端口提示怎么画最清晰”以及“密集布线时的视觉表现”。

### 4. EndfieldData（客户端 `TableCfg` 原始解包配置表）
- **GitHub**：<https://github.com/rmxlinux/EndfieldData>
- **重点看什么**：
  - 备份了终末地客户端解包出来的 `TableCfg` JSON、Lua、ExtendData（覆盖到 1.7 等版本）。
  - **关键文件**：
    - `TableCfg/FactoryBuildingTable.json`：建筑 ID、占位尺寸、方向、端口连接定义、耗电等底层配置；
    - `FactoryMachineCraftTable`：机器配方、工艺时长与环境气/投影关联；
    - `FactoryBuildingItemTable` / `FactoryItemTable` / `ItemTable`：物品与建筑映射；
    - `I18nTextTable_CN`：中文本地化文本表。

### 5. endfield-recipes（解包表解析脚本参考）
- **GitHub**：<https://github.com/OoWJZZoO/endfield-recipes>
- **重点看什么**：
  - 仿游戏原生 UI 的制造链路查看器。
  - 仓库中的 `extract_game_data.py` 脚本直接演示了如何从 `rmxlinux/EndfieldData` 解析 `FactoryBuildingTable`、`FactoryMachineCraftTable` 等表并提取占地、端口、耗电与配方比例，适合在核对并补充 `crates/aic-data` 内置 Rust 数据时对照查阅。

---

## 三、其他相关社区工具与资源（选看）

- **FactorioLab（终末地分支，已本地克隆参考）**：<https://github.com/endfield-calc/factoriolab/>
  - 已克隆置于本地 `temp/factoriolab/`（`.gitignore` 忽略，仅供人工/开发对照，不入库）。
  - 其中 `src/app/helpers/environment-runs.ts` 补充定义了 `vaporizer_1`（气体散布机 `3×3`）和 `magic_spawner_2`（分影明晦炉 `5×5`）的衍生规则（注意：`息壤（碳块·惰气）` 与 `息壤（稳定碳块）` 的惰气环境要求已在 `crates/aic-data` 按实机纠偏）。
- **EndfieldTools.DEV**：<https://endfieldtools.dev/>
  - 在线 AIC 蓝图编辑器与社区蓝图分享库，适合参考蓝图分类、UI 交互与社区常用产线结构。
- **EnKAD Factory Planner**（Enka Network 团队）：CAD 风格网页规划器，可参考电力覆盖范围圈与网格辅助线交互。
- **EIHRTeam/icon**（GitHub）：终末地游戏内矢量化图标集合，阶段 3 做 Web UI 时可参考对接。
- **StarryReverie/aepc**（GitHub）：Rust 编写的终端产线计算器，擅长处理多产物循环管线与副产物回流计算，可作配平校验参考。

---

## 四、参考资料使用纪律

1. 本项目坚持**代码即数据（Code-as-Data）**：所有权威数据直接以强类型 Rust 静态表维护在 `crates/aic-data/`，不生成外部 `data.json` 或 `buildings_meta.json` 运行时文件。
2. `.gitignore` 已忽略 `temp/`；参考仓库（`temp/factoriolab`、`temp/IndustrialPlanner` 等）仅用于离线核对建筑占地、端口坐标、配方周期与俯视图贴图风格，核实无误后手工维护录入 `crates/aic-data/` 并人工同步更新 `docs/game/` 参考文档。
