# aic-sim

真实 2D 网格摆放校验与固定步长（`2Hz`）多基地离散仿真内核。

## 职责

- 解析纯内部 ID 的声明式基地布局 JSON（按 `layouts/<region>/<zone>.json` 组织，直接反序列化到 `aic-data` 强类型 ID，无外部翻译名与冗余实体 ID）。
- 执行双层空间碰撞（地面设备/传送带层 + 高架管道层）、越界、存取线上限、供电覆盖、开关合法性、端口贴合与暗管配对校验。
- 完全按 `aic-data` 强类型枚举元数据数据驱动编译拓扑：连续传送带/管道折线编译为单个段节点，并按**逆拓扑推拉分层调度表**（下游先于上游：设备与非汇流节点主动 Push，汇流器主动 Pull，同层按蓝图先元件后传送带顺序）统一调度，自然还原阻尼优先级与无间隙长带拉通。
- 支持两种电力仿真模式（`strict` 严格欠电停机 / `infinite` 无限电力调试）、布局声明式冷启动（`initial_warehouse` / `initial_items`）、10s 协议储存箱积压上传、通用反应池输出阻塞通道数达阈值自动清槽、以及数据表驱动的气体环境与 5×5 明/晦/衡阵列原地转化。

## 极简布局 JSON 格式

```json
{
  "buildings": [
    {"kind": "refining_unit", "pos": [2, 19], "mode": "liquid"},
    {"kind": "warehouse_unloader", "pos": [6, 17], "item": "cuprium_ore"},
    {"kind": "protocol_stash", "pos": [1, 39], "storage_mode": true, "disabled": true},
    {"kind": "protocol_stash", "pos": [8, 77], "storage_mode": true, "disabled": true, "initial_items": {"yazhen": 200}},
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
  ],
  "initial_warehouse": {"originium_ore": 2000, "battery_wuling_sc": 12}
}
```

## 目录结构

```text
src/
├── lib.rs            # 仿真内核对外入口（layout_validate / region_compile / region_simulate*）
├── error.rs          # 强类型中文错误定义
├── world.rs          # 扁平数组运行态世界、共享总仓、电力模式与 1/6 余数资源配额池
├── metrics.rs        # 稳态窗口流量汇总、设备利用率与断电/爆仓诊断报告
├── layout/           # 基地布局模型、几何变换与双层静态校验
│   ├── mod.rs        # 模块路由与公开导出
│   ├── schema.rs     # 纯内部 ID 声明式布局与校验报告数据结构
│   ├── geometry.rs   # 旋转、正交路径展开与声明式覆盖范围几何匹配
│   └── validate.rs   # 双层碰撞、供电覆盖、开关合法性与地区上限静态校验
├── compiler/         # 多基地网格拓扑编译器
│   ├── mod.rs        # 模块路由与公开导出
│   ├── schema.rs     # 编译后扁平拓扑数据结构（节点、设备、暗管、投影区、调度动作）
│   ├── devices.rs    # 常规建筑与状态设备行为原型、端口展开及配方白名单构建
│   ├── wiring.rs     # 地区/基地编排、物流件与段节点实例化、桥接解析、端口连线与空间绑定
│   └── schedule.rs   # Kahn 逆拓扑推拉分层调度表与纯物流环回边补偿
└── tick/             # 2Hz 固定步长三阶段推演引擎
    ├── mod.rs        # 模块路由与 tick_step 三阶段编排
    ├── begin.rs      # Phase A：资源配额、实时电网校验、暗管传输、冷却与配方结算、反应池阻塞清槽
    ├── transfer.rs   # Phase B：逆拓扑推拉分层物流调度、路径段内移、汇流 Pull 与设备 Push
    └── finish.rs     # Phase C：激活续期、设备锁料开机、10s 储存箱积压上传与 5×5 阵列转化
layouts/              # 按 <region>/<zone>.json 组织的基地布局文件
├── valley_iv/
│   ├── hub.json          # 四号谷地 · 枢纽区
│   ├── pass.json         # 四号谷地 · 谷地通道
│   ├── originium_park.json # 四号谷地 · 源石研究园
│   └── power_plateau.json  # 四号谷地 · 供能高地
└── wuling/
    ├── city.json         # 武陵 · 武陵城（含冷启动初始库存与预装底料）
    ├── yinglongguan.json # 武陵 · 应龙关
    └── old_dam.json      # 武陵 · 旧水坝
tests/
├── mechanics.rs        # 引擎核心机制独立场景测试（静态校验、桥接、阻尼优先、储存箱、反应池清槽、协议核心端口、严格电网）
└── sim_integration.rs  # 武陵与四号谷地毕业蓝图联合校验、理论满产稳态与满仓防堵集成测试
```

## 常用校验

```bash
cargo test -p aic-sim --release
cargo run --release -p aic-cli -- layout validate crates/aic-sim/layouts/wuling
cargo run --release -p aic-cli -- sim run crates/aic-sim/layouts/wuling
```
