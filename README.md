# endfield-aic

《明日方舟：终末地》（Arknights: Endfield）工业区（AIC）**产线规划、2D 蓝图检视与多基地离散仿真工具**（Rust 核心/CLI/服务 + React/PixiJS 前端 + Tauri 2 独立桌面壳）。

---

## 当前可用功能

1. **内置游戏数据查询（`aic data`）**：内置四号谷地与武陵（`v1.0 → v1.7`）物品、建筑、配方、默认配方优先级与地区基地约束，支持中英文关键词检索。
2. **静态产线规划与统一多树分析（`aic plan`）**：
   - 统一读取 TOML 场景配置，支持最终净目标（`[targets]`）、中间产物稳态总产速控制（`[productions]`）、配方优先级覆写、禁用配方、外部直供与上限覆写；
   - 自动处理地区建筑/资源上限截断回退、副产物抵扣回收、单配方自返料、正增益种植闭环、固定激活消耗与环境发射设备维持；
   - 输出统一多列对齐依赖树（共享中间产物自动独立成树）、全量物品稳态速率、设备清单、明晦阵列过带与投影理论下限、源头资源占比、净副产盈余、电网功耗与诊断告警。
3. **蓝图工具集（`aic blueprint`，短别名 `bp`）**：
   - **静态校验（`check`）**：校验单座基地蓝图 JSON 或整区蓝图目录的双层空间碰撞、供电覆盖、开关合法性、端口对接、暗管配对与基地规格上限；
   - **终端逐张预览（`preview`）**：默认 Unicode 半块 24-bit 彩图，遇到含高架管道的基地自动拆为「地面层」与「高架管道层」两张独立图纵向输出（不重叠遮挡，管道层同时高亮两端带管道端口的设备），支持 `--layer auto|ground|pipe|power`、`--crop x,y,w,h` 局部精细放大与 `--ascii` 无彩导出；
   - **生成初始存档（`to-save`）**：将单张蓝图或整区蓝图目录落位并导出为初始地区存档 JSON（`tick = 0`）；
   - **蓝图一键验厂（`sim`）**：从蓝图装配初始存档并驱动 `aic-sim` 执行 2Hz 离散仿真，可选通过 `--save-out` 导出推进后的存档。
4. **地区存档与离散仿真引擎（`aic sim`）**：
   - 不依赖蓝图插件，直接围绕地区存档（`RegionSave`）执行 `run`（存档 → 仿真 → 新存档，支持断点续跑与手工编辑后鲁棒恢复）、`check`、`preview` 与 `info`。
5. **Web 2D 蓝图检视器与独立桌面壳（`aic-server` + `web/` + `desktop/`）**：
   - `aic-server` 作为极薄 HTTP 领域接口服务，统一围绕单一可读写根目录 `data_dir` 工作，直接暴露原生静态目录、蓝图装配存档与静态校验报告，并可选托管前端静态产物；
   - `web/` 基于 React + PixiJS 8 提供终末地亮色 2D 俯视蓝图检视器，支持地区/基地切换、双层图层显隐、管道专注模式、建筑/物流选检与静态链路高亮，并抽象统一视口契约与高频帧缓冲区以平滑衔接后续实时仿真与 3D 视图；
   - `desktop/` 基于 Tauri 2 提供隔离于主工作区的独立桌面交付壳，进程内运行 `aic-server` 并随包交付 `web/dist` 与 `aic-cli` / `aic-server` 独立可执行文件。

---

## 快速上手

```bash
# 1. 查询内置静态数据
cargo run -p aic-cli -- data items [关键词]
cargo run -p aic-cli -- data buildings [关键词]
cargo run -p aic-cli -- data recipes [关键词]
cargo run -p aic-cli -- data regions

# 2. 运行内置毕业产线规划配置
cargo run -p aic-cli -- plan plans/valley_iv_graduation.toml
cargo run -p aic-cli -- plan plans/wuling_graduation.toml

# 3. 兼容旧终端使用纯 ASCII 树线，或导出报告至文件
cargo run -p aic-cli -- plan plans/wuling_graduation.toml --ascii -o report.txt

# 4. 蓝图静态校验、终端逐张预览、导出初始存档与一键验厂（支持短别名 bp）
cargo run -p aic-cli -- blueprint check blueprints/wuling
cargo run -p aic-cli -- bp preview blueprints/wuling
cargo run -p aic-cli -- bp preview blueprints/wuling/city.json --crop 0,15,24,14
cargo run -p aic-cli -- bp to-save blueprints/wuling -o wuling_init.save.json
cargo run --release -p aic-cli -- bp sim blueprints/wuling --duration 24h --save-out wuling_24h.save.json

# 5. 直接围绕地区存档执行校验、预览、查看状态与断点续跑（存档 -> 存档）
cargo run -p aic-cli -- sim info wuling_24h.save.json
cargo run -p aic-cli -- sim preview wuling_24h.save.json
cargo run --release -p aic-cli -- sim run wuling_24h.save.json --duration 12h --save-out wuling_36h.save.json

# 6. 启动本地 Web 2D 蓝图检视器（两个终端分别运行，或用 just）
just server                                          # http://127.0.0.1:3001
just web                                             # 首次需先 cd web && pnpm install

# 说明：字体文件不入库，`just web` / `just web-build` 会自动执行 `just fonts`
# 下载 MiSans / JetBrains Mono；离线环境需先联网完成一次。

# 7. 运行或打包独立 Tauri 2 桌面端（详情见 desktop/README.md）
just desktop-dev
just desktop-build
```

### TOML 场景配置结构示例

```toml
region = "wuling" # 可选 valley_iv / 四号谷地、wuling / 武陵

[targets] # 最终净产出目标（个/分钟）
"高容武陵电池" = 6
"灼铜装备原件" = 6

[productions] # 可选：锁定中间或共享产物的稳态总产速（下游消耗自动扣减）
"重息壤" = 60
"灼铜零件" = 18

[recipe_overrides] # 可选：覆写指定物品的配方优先级链
bright_cuprium = ["bright_cuprium_from_gas"]

# 其他可选字段：disabled_recipes / external_inputs /
# building_limit_overrides / resource_limit_overrides / enforce_building_limits
```

---

## 仓库目录

```text
endfield-aic/
├── AGENTS.md       # 协作方式与当前项目约定
├── TODO.md         # 当前执行清单与进度（随做随更新）
├── Cargo.toml      # Rust Workspace（Edition 2024）
├── justfile        # 跨平台构建与测试快捷命令
├── plans/          # 产线规划 TOML 场景配置（四号谷地 / 武陵毕业配置）
├── blueprints/     # 按 <region>/<zone>.json 组织的基地 2D 蓝图文件
├── crates/
│   ├── aic-data/       # 强类型内置静态游戏数据底座
│   ├── aic-planner/    # 确定性优先级产线规划引擎
│   ├── aic-sim/        # 地区存档、基地实体校验、双层空间快照与 2Hz 离散仿真内核
│   ├── aic-blueprint/  # 独立蓝图插件层（相对坐标模板、旋转/框选提取/落位成存档）
│   ├── aic-cli/        # 命令行入口（data / plan / blueprint(bp) / sim）
│   └── aic-server/     # 极薄 HTTP 领域接口与可选静态托管服务（统一 data_dir）
├── web/            # React + PixiJS 8 前端 2D 俯视蓝图检视器
├── desktop/        # 独立 Tauri 2 桌面交付壳（排除于主工作区之外，内嵌 aic-server + 前端，并随附 aic-cli / aic-server）
└── docs/           # 长期路线、架构/交互设计与人工维护的游戏参考表
```

---

## 开发与校验

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

更多工程规范请见 [AGENTS.md](./AGENTS.md)，详细路线图、架构设计与游戏参考文档索引请见 [docs/README.md](./docs/README.md)。
