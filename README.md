# endfield-aic

《明日方舟：终末地》（Arknights: Endfield）工业区（AIC）**产线规划与 2D 摆放离散仿真工具**（纯 Rust 工作区）。

---

## 当前可用功能

1. **内置游戏数据查询（`aic data`）**：内置四号谷地与武陵（`v1.0 → v1.7`）128 种物品、39 种建筑、184 条配方、28 条默认配方优先级与地区基地约束，支持中英文关键词检索。
2. **静态产线规划与统一多树分析（`aic plan`）**：
   - 统一读取 TOML 场景配置，支持最终净目标（`[targets]`）、中间产物稳态总产速控制（`[productions]`）、配方优先级覆写、禁用配方、外部直供与上限覆写；
   - 自动处理地区建筑/资源上限截断回退、副产物抵扣回收、单配方自返料、正增益种植闭环、固定激活消耗与环境发射设备维持；
   - 输出统一多列对齐依赖树（共享中间产物自动独立成树）、全量物品稳态速率、设备清单、明晦阵列过带与投影理论下限、源头资源占比、净副产盈余、电网功耗与诊断告警。

---

## 快速上手

```bash
# 1. 查询内置静态数据
cargo run -p aic-cli -- data items [关键词]
cargo run -p aic-cli -- data buildings [关键词]
cargo run -p aic-cli -- data recipes [关键词]
cargo run -p aic-cli -- data regions

# 2. 运行内置毕业产线规划配置
cargo run -p aic-cli -- plan crates/aic-planner/plans/valley_iv_graduation.toml
cargo run -p aic-cli -- plan crates/aic-planner/plans/wuling_graduation.toml

# 3. 兼容旧终端使用纯 ASCII 树线，或导出报告至文件
cargo run -p aic-cli -- plan crates/aic-planner/plans/wuling_graduation.toml --ascii -o report.txt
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
├── Cargo.toml      # Rust Workspace（Edition 2024）
├── justfile        # 跨平台构建与测试快捷命令
├── crates/
│   ├── aic-data/       # 强类型内置静态游戏数据底座
│   ├── aic-planner/    # 确定性优先级产线规划引擎（plans/ 含内置毕业规划配置）
│   ├── aic-cli/        # 命令行入口（data 查询 + plan 多树规划）
│   ├── aic-sim/        # 2D 网格摆放与 2Hz 离散仿真内核（layouts/ 含基地布局 JSON）
│   └── aic-server/     # REST / WebSocket + SQLite 服务（Phase 3）
└── docs/           # 路线图、架构设计、机制分析与人工维护的游戏参考表
```

---

## 开发与校验

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

更多工程规范请见 [AGENTS.md](./AGENTS.md)，详细路线图、架构设计与游戏参考文档索引请见 [docs/README.md](./docs/README.md)。
