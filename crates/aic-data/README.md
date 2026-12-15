# aic-data

终末地工业（AIC）内置静态游戏数据底座，是整个工作区的单一事实来源（Code-as-Data，仅依赖 `serde`）。

## 职责

- 以强类型 Rust 枚举与常量维护全量静态数据，不包含规划调度或仿真算法。
- 通过只读单例 `CATALOG` 对 `aic-planner`、`aic-sim`、`aic-cli` 与 `aic-server` 提供零分配查询接口。
- 单元测试自动校验全量 ID 唯一性、端口坐标合法性、版本排序、默认配方优先级图无环、`(region, zone)` 基地定位一致性，以及每个常规生产设备各运行模式的 `MachineSlotLayout` 与该模式全部候选配方精确对应。

## 目录结构

```text
src/
├── lib.rs        # 顶层重导出入口（外部统一通过 `aic_data::*` 访问）
├── common.rs     # 跨领域基础类型（GameVersion / Direction / ItemAmount / RateAmount）
├── catalog.rs    # 只读统一查询目录 Catalog 与全局单例 CATALOG
├── tests.rs      # 静态数据完整性与无环自检
├── items/        # 物品 ID、结构与官方 4 大分类表
├── buildings/    # 建筑 ID、结构（端口/模式/溢流/覆盖）与官方分类表（当前收录 7 类，保留第 8 类扩展位）
├── recipes/      # 原子配方（按执行设备拆分）、标准组合配方与显式默认优先级链
└── regions/      # 地区与工业基地规格（通过 region + zone 定位，保留 zone_name 与建设点名）
```

## 常用校验

```bash
cargo test -p aic-data
```
