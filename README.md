# endfield-aic

《明日方舟：终末地》（Arknights: Endfield）工业区（AIC: *Automated Industry Complex*）**产线规划与真实 2D 摆放离散仿真工具**。

- **CLI 优先 + TUI 交互**：先以纯 Rust 命令行 + `ratatui` 终端界面跑通核心规划与仿真，后期再按需接入 Web 图形界面。
- **代码内置数据**：游戏物品、配方、建筑占地与端口、地区配额均以强类型 Rust 代码定义在 `crates/aic-data`，不依赖外部 JSON。
- **跨平台易编译**：核心与 CLI 为 100% 纯 Rust（零 C/C++ 系统库依赖），在 macOS / Windows / Linux 上装好 Rust 工具链即可直接 `cargo build`。

---

## 目录结构

```text
crates/
├── aic-data/       # 强类型内置游戏数据（物品、建筑端口、配方、默认优先级、地区）
├── aic-planner/    # 确定性优先级产线规划与依赖树（纯 Rust 自研算法）
├── aic-sim/        # 2D 网格摆放与 2Hz (dt = 0.5s) 离散仿真内核
├── aic-cli/        # 命令行与 ratatui TUI 入口
└── aic-server/     # 后期 HTTP / WebSocket 服务（阶段 3 启用）
docs/
├── README.md                   # 文档排布规范与阅读索引
├── 01-project-plan.md          # 项目规划、主流库选型与路线图
├── 02-endfield-mechanics.md    # 已验证的终末地工业机制与武陵验厂基准
├── 03-simulation-deepdive.md   # 底层 Tick、爆仓与性能深度分析
└── 04-community-resources.md   # 社区资料与参考索引
```

---

## 常用命令

```bash
cargo check --workspace
cargo test --workspace
cargo run -p aic-cli
```
