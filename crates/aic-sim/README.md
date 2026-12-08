# aic-sim

真实 2D 网格摆放校验与固定步长（`2Hz`）多基地离散仿真内核。

## 职责

- 解析纯内部 ID 的声明式基地布局 JSON（按 `layouts/<region>/<zone>.json` 组织，直接反序列化到 `aic-data` 强类型 ID，无外部翻译名与冗余实体 ID）。
- 执行双层空间碰撞（地面设备/传送带层 + 高架管道层）、越界、存取线上限、供电桩 12×12 覆盖、端口贴合与暗管配对校验。
- 将多座基地编译为扁平整数索引拓扑（完整支持分流轮询/背压溢出、汇流触发的协议储存箱阻尼优先级、桥接器 NS/EW 双独立通道、10s 准入口限流与定量通行阀、通用设备关闭省电开关、协议储存箱仓储模式/无线传输模式与存货口优先入仓、多通道反应池全阻塞自动清空销毁、气体散布 13×13 覆盖与 5×5 明/晦/衡阵列原地转化）。
- 推进 2Hz 两阶段离散仿真，核验全区共享总仓吞吐、满仓溢流销毁与电网供需。

## 极简布局 JSON 格式

```json
{
  "buildings": [
    {"kind": "refining_unit", "pos": [2, 19], "mode": "liquid"},
    {"kind": "warehouse_unloader", "pos": [6, 17], "item": "cuprium_ore"},
    {"kind": "protocol_stash", "pos": [1, 39], "storage_mode": true, "disabled": true},
    {"kind": "belt_admission", "pos": [68, 18], "item": "battery_wuling_sc", "limit": 12},
    {"kind": "pipe_admission", "pos": [24, 16], "rot": 270, "item": "xiragen", "rate": 30},
    {"kind": "forge_of_luminance_bipolar", "pos": [18, 26], "rot": 180, "projections": ["light", "dark"]}
  ],
  "belts": [
    {"in": "north", "out": "south", "pts": [[16, 22], [16, 25]]}
  ],
  "pipes": [
    {"in": "north", "out": "south", "pts": [[11, 25], [11, 29]]}
  ],
  "conduits": [
    [[29, 1], [11, 0]]
  ]
}
```

## 目录结构

```text
src/
├── lib.rs            # 仿真内核对外入口（layout_validate / region_compile / region_simulate）
├── error.rs          # 强类型中文错误定义
├── layout.rs         # 纯内部 ID 布局模型、折线展开与双层静态校验器
├── compiler.rs       # 多基地网格拓扑编译器（端口连线、桥接双通道、环境与投影区预计算）
├── world.rs          # 扁平数组运行态世界、共享总仓与 1/6 余数资源配额池
├── tick.rs           # 2Hz 两阶段离散步进引擎（tick_begin / tick_transfer / tick_finish）
└── metrics.rs        # 稳态窗口流量汇总、设备利用率与诊断报告
layouts/              # 按 <region>/<zone>.json 组织的基地布局文件
└── wuling/
    ├── city.json         # 武陵 · 武陵城
    ├── yinglongguan.json # 武陵 · 应龙关
    └── old_dam.json      # 武陵 · 旧水坝
tests/
└── sim_integration.rs  # 武陵三基地毕业基建稳态与满仓溢流压测集成测试
```

## 常用校验

```bash
cargo test -p aic-sim --release
cargo run --release -p aic-cli -- layout validate crates/aic-sim/layouts/wuling
cargo run --release -p aic-cli -- sim run crates/aic-sim/layouts/wuling
```
