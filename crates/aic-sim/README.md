# aic-sim

地区存档（`RegionSave`）、基地实体工厂（`BaseFactory`）静态校验、2D 双层空间展开与固定步长（`2Hz`）多基地离散仿真内核（不依赖蓝图插件）。

## 职责

- 维护地区存档（`RegionSave` = 地区布局 + 共享总仓 + 可选离散运行态快照 `WorldSnapshot`）及单座基地实体建设状态（`BaseFactory`）与 2D 双层空间快照（`BaseGrid`）。
- 仿真本质为「存档 → 存档」的确定性推进：预热仅作为最终稳态报告的观测窗口过滤边界，与物理世界演化及导出存档完全解耦。
- 支持面向手工编辑或布局变更后存档的**鲁棒恢复**：按语义坐标锚点恢复各设备与物流节点状态，自动裁剪溢出库存与冷却、清理非法形态物品与不兼容配方通道并产出清晰诊断告警。
- 执行双层空间碰撞（地面设备/传送带层 + 高架管道层）、越界、存取线上限、供电覆盖、开关合法性、端口贴合与暗管配对校验（`factory_validate` / `factory_inspect`）。
- 完全按 `aic-data` 强类型枚举元数据数据驱动编译拓扑：连续传送带/管道折线编译为单个段节点，并按**逆拓扑推拉分层调度表**（下游先于上游：设备与非汇流节点主动 Push，汇流器主动 Pull，同层按放置先元件后传送带顺序）统一调度，自然还原阻尼优先级与无间隙长带拉通。
- 支持两种电力仿真模式（`strict` 严格欠电停机 / `infinite` 无限电力调试）、显式冷启动（`initial_warehouse` / `initial_items`）、10s 协议储存箱积压上传、通用反应池输出阻塞通道数达阈值自动清槽、以及数据表驱动的气体环境与 5×5 明/晦/衡阵列原地转化。

## 基地实体 JSON 结构（亦为蓝图落位后的通用数据骨架）

```json
{
  "buildings": [
    {"kind": "refining_unit", "pos": [2, 19], "mode": "liquid"},
    {"kind": "warehouse_unloader", "pos": [6, 17], "item": "cuprium_ore"},
    {"kind": "protocol_stash", "pos": [1, 39], "storage_mode": true, "disabled": true},
    {"kind": "protocol_stash", "pos": [8, 77], "storage_mode": true, "disabled": true, "initial_items": {"yazhen": 200}},
    {"kind": "belt_admission", "pos": [68, 18], "item": "battery_wuling_sc", "limit": 12},
    {"kind": "pipe_admission", "pos": [24, 16], "rot": 270, "item": "xiragen", "rate": 30},
    {"kind": "forge_of_luminance_bipolar", "pos": [18, 26], "rot": 180, "formations": ["light", "dark"]}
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
├── lib.rs            # 仿真内核对外入口（RegionSave / factory_validate / factory_inspect / region_compile / region_simulate*）
├── error.rs          # 强类型中文错误定义
├── world.rs          # 扁平数组纯物理运行态世界、观测统计窗口、电力模式与 1/6 余数资源配额池
├── metrics.rs        # 稳态窗口流量汇总、设备利用率与断电/爆仓/恢复诊断报告
├── ledger.rs         # 单拍观测记账：采样开关与计量事件
├── save/             # 地区工业存档与鲁棒恢复引擎
│   ├── mod.rs        # RegionSave 统一流水线入口（validate / inspect / compile / simulate*）
│   ├── schema.rs     # RegionSave、WorldSnapshot、SaveSummary 与 JSON 序列化读写
│   └── restore.rs    # 运行态快照拍摄与面向手工编辑存档的语义锚点鲁棒恢复清洗
├── factory/          # 基地实体工厂模型、几何变换、双层空间快照与静态校验
│   ├── mod.rs        # 模块路由与公开导出
│   ├── schema.rs     # BaseFactory、建筑摆放、路径段与校验报告数据结构
│   ├── geometry.rs   # 旋转、正交路径展开、共享供电/管道端口判定与声明式覆盖范围匹配
│   ├── grid.rs       # 2D 双层空间展开快照（BaseGrid）与联合检查入口（factory_inspect）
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
    └── finish.rs     # Phase C：物流后补结算、激活续期、设备锁料开机、10s 储存箱积压上传与 5×5 阵列转化
tests/
├── mechanics.rs        # 引擎核心机制独立场景测试（静态校验、桥接、阻尼优先、储存箱、反应池清槽、协议核心端口、严格电网）
└── sim_integration.rs  # 武陵与四号谷地毕业蓝图联合校验、理论满产稳态与满仓防堵集成测试
```

内置整基地蓝图文件位于仓库根目录 `data/blueprints/builtin/`（按 `<region>_<zone>.json` 扁平命名，含四号谷地 4 座基地与武陵 3 座基地）。

## 常用校验

```bash
cargo test -p aic-sim --release
cargo run --release -p aic-cli -- bp check "data/blueprints/builtin/wuling_*.json"
cargo run --release -p aic-cli -- bp sim "data/blueprints/builtin/wuling_*.json"
```
