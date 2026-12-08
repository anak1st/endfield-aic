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
cargo run -p aic-cli -- plan plans/valley_iv_graduation.toml
cargo run -p aic-cli -- plan plans/wuling_graduation.toml

# 3. 蓝图工具集：静态校验、终端逐张预览与 2Hz 离散仿真验厂（短别名 bp）
cargo run -p aic-cli -- blueprint check blueprints/wuling
cargo run -p aic-cli -- bp preview blueprints/wuling                 # 含管道基地默认自动分出地面层 + 高架管道层两张独立图
cargo run -p aic-cli -- bp preview blueprints/wuling/city.json --layer power
cargo run -p aic-cli -- bp preview blueprints/wuling/city.json --crop 0,15,24,14 --ascii
cargo run --release -p aic-cli -- bp sim blueprints/wuling \
  --duration 24h --warmup 1h --policy out-before-in --power-mode strict
```

## 目录结构

```text
src/
├── main.rs        # 程序入口与命令分发
├── cli.rs         # clap 子命令与参数定义（data / plan / blueprint(bp)）
├── config.rs      # TOML 规划配置解析（支持中英文名称混写）
├── commands/      # data / plan / blueprint/{check,preview,sim} 子命令调度
└── render/        # 无框线多列排版器、统一依赖树渲染器与基地 2D 终端预览渲染器
```
