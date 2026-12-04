# endfield-aic

《明日方舟：终末地》（Arknights: Endfield）工业区（AIC: *Automated Industry Complex*）**产线规划与真实 2D 摆放离散仿真工具**。

- **CLI 优先 + TUI 交互**：先以纯 Rust 命令行 + `ratatui` 终端界面跑通核心规划与仿真，阶段 3 再按需接入 Web 图形界面。
- **代码内置数据（Code-as-Data）**：物品、建筑与端口、配方、显式默认优先级与地区基地约束均以强类型 Rust 代码按领域内聚手工维护在 `crates/aic-data`，不依赖外部 JSON；同时在 `docs/game/` 中以人工维护的方式保留配套数据参考文档。
- **跨平台易编译**：核心库与 CLI 为 100% 纯 Rust（零 C/C++ 系统库依赖），在 macOS / Windows（PowerShell 7）/ Linux 上装好 Rust 工具链即可直接 `cargo build`。
- **文档与中文注释双重保障**：全仓库代码注释、错误信息与终端输出统一使用中文，兼顾实用性与可读性。

---

## 目录结构

```text
crates/
├── aic-data/       # ✅ 强类型内置游戏数据（128 项物品 / 39 项建筑 / 184 条配方 / 28 条默认优先级）
├── aic-planner/    # ✅ 确定性优先级产线规划与依赖树引擎（纯 Rust 自研两层不动点收敛）
├── aic-sim/        # ⏳ 2D 网格摆放与 2Hz (dt = 0.5s) 离散仿真内核（Phase 2）
├── aic-cli/        # 🚧 命令行与 ratatui TUI 入口（已完成 data 查询与 plan 依赖树/导出）
└── aic-server/     # ⏳ 后期 HTTP / WebSocket + SQLite 服务（Phase 3 启用）
scenarios/          # 毕业产线 TOML 场景预设（四号谷地 / 武陵 v1.7）
docs/
├── README.md                   # 文档排布规范与阅读索引（新会话建议优先阅读）
├── 01-project-plan.md          # 项目规划、工程规范、技术选型与当前实施进度
├── 02-endfield-mechanics.md    # 已验证的终末地工业机制与武陵验厂基准
├── 03-simulation-deepdive.md   # 底层 Tick、爆仓与性能深度分析
├── 04-community-resources.md   # 社区资料与参考索引
├── design/                     # 模块结构与核心业务流水线设计
└── game/                       # 人工维护核对的游戏静态数据参考文档
```

---

## 常用命令

```bash
# 编译、测试与静态检查
cargo test --workspace
cargo clippy --workspace --all-targets

# 内置静态数据终端查询
cargo run -p aic-cli -- data items [关键词]
cargo run -p aic-cli -- data buildings [关键词]
cargo run -p aic-cli -- data recipes [关键词]
cargo run -p aic-cli -- data regions

# 产线规划与多列依赖树分析（支持 tree | table | json | mermaid | dot）
cargo run -p aic-cli -- plan --region wuling --target "高容武陵电池:6,铜封明壤元件:30"
cargo run -p aic-cli -- plan --config scenarios/valley_iv_graduation.toml
cargo run -p aic-cli -- plan --config scenarios/wuling_graduation.toml --format table
```

（仓库根目录同样提供 `justfile`，可使用 `just check` / `just test` / `just clippy` 等快捷命令。）
