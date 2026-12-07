# aic-cli

命令行交互入口，遵循「薄 CLI / 厚内核」原则，仅负责参数解析、配置加载与终端渲染。

## 当前可用子命令

```bash
# 1. 查询内置静态数据（物品、建筑、配方、地区与基地）
cargo run -p aic-cli -- data items [关键词]
cargo run -p aic-cli -- data buildings [关键词]
cargo run -p aic-cli -- data recipes [关键词]
cargo run -p aic-cli -- data regions

# 2. 读取 TOML 规划配置并渲染统一多树与稳态汇总报表
cargo run -p aic-cli -- plan crates/aic-planner/plans/valley_iv_graduation.toml
cargo run -p aic-cli -- plan crates/aic-planner/plans/wuling_graduation.toml

# 3. 静态校验单基地布局 JSON 或整区布局目录
cargo run -p aic-cli -- layout validate crates/aic-sim/layouts/wuling

# 4. 运行 2Hz 多基地离散仿真验厂并对照规划理论解
cargo run --release -p aic-cli -- sim run crates/aic-sim/layouts/wuling \
  --compare crates/aic-planner/plans/wuling_graduation.toml \
  --duration 60m --warmup 10m --policy out-before-in
```

## 目录结构

```text
src/
├── main.rs        # 程序入口与命令分发
├── cli.rs         # clap 子命令与参数定义
├── config.rs      # TOML 规划配置解析（支持中英文名称混写）
├── commands/      # data / plan / layout / sim 子命令调度
└── render/        # 基于 unicode-width 的无框线多列对齐排版器与依赖树渲染器
```
