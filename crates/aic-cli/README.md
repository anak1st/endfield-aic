# aic-cli

命令行交互入口，遵循「薄 CLI / 厚内核」原则，严格划分为「参数解析 → 领域调度 → 终端渲染 → 统一输出」四段单向流水线。

> 仓库根目录另提供 `just cli` 与 Release 版 `just cli-release` 入口，下文保留 `cargo run` 的原始调用方式。

## 当前可用子命令

```bash
# 1. 查询内置静态数据（物品、建筑、配方、地区与基地）
cargo run -p aic-cli -- data items [关键词]
cargo run -p aic-cli -- data buildings [关键词]
cargo run -p aic-cli -- data recipes [关键词]
cargo run -p aic-cli -- data regions

# 导出静态目录（按物品/建筑/配方/地区拆分为多个 JSON；--check 只校验不写入）
cargo run -p aic-cli -- data export --out web/src/generated
cargo run -p aic-cli -- data export --out web/src/generated --check

# 2. 读取 TOML 规划配置并渲染统一多树与稳态汇总报表
cargo run -p aic-cli -- plan data/plans/valley_iv_graduation.toml
cargo run -p aic-cli -- plan data/plans/wuling_graduation.toml

# 3. 蓝图插件工具：静态校验、终端逐张预览、导出初始存档与一键验厂（短别名 bp）
#    支持传入单个或多个 JSON 文件、通配符选择器（如 "data/blueprints/builtin/wuling_*.json"）或目录（如 data/blueprints/builtin，按 intended 自动分地区运行）
cargo run -p aic-cli -- blueprint check "data/blueprints/builtin/wuling_*.json"
cargo run -p aic-cli -- bp preview "data/blueprints/builtin/wuling_*.json"             # 含管道基地默认自动分出地面层 + 高架管道层两张独立图
cargo run -p aic-cli -- bp preview data/blueprints/builtin/wuling_city.json --layer power
cargo run -p aic-cli -- bp preview data/blueprints/builtin/wuling_city.json --crop 0,15,24,14 --ascii
cargo run -p aic-cli -- bp to-save "data/blueprints/builtin/wuling_*.json" -o wuling_init.save.json
cargo run --release -p aic-cli -- bp sim "data/blueprints/builtin/wuling_*.json" \
  --duration 24h --warmup 1h --save-out wuling_24h.save.json

# 4. 地区存档与离散仿真引擎（不依赖蓝图，支持存档 -> 存档断点续跑）
cargo run -p aic-cli -- sim info wuling_24h.save.json
cargo run -p aic-cli -- sim check wuling_24h.save.json
cargo run -p aic-cli -- sim preview wuling_24h.save.json
cargo run --release -p aic-cli -- sim run wuling_24h.save.json \
  --duration 12h --save-out wuling_36h.save.json
```

## 目录结构

```text
src/
├── main.rs        # 程序入口与顶层命令分发
├── cli.rs         # clap 子命令、ValueEnum 与强类型参数解析器（data / plan / blueprint(bp) / sim）
├── config.rs      # TOML 规划配置解析（支持中英文名称混写）
├── output.rs      # 统一 stdout / -o 文件文本输出收口
├── commands/      # 薄调度层：data / plan / blueprint / sim/{check,preview,run,info}
└── render/        # 纯文本/ANSI 渲染层：fmt / columns / progress / data_tables / tree / check_report / sim_report / factory_map/
```
