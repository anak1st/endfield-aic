# endfield-aic

《明日方舟：终末地》集成工业区（AIC）产线规划、2D 蓝图查看、多基地离散仿真与本地实时游戏工作台。

---

## 能做什么

1. **游戏数据查询（`aic data`）**：内置四号谷地与武陵的物品、建筑、配方和地区限制，支持中英文搜索。
2. **产线规划（`aic plan` / 网页「配方分析」页）**：根据目标产物和产速计算上游依赖树、设备清单、资源配额占比和电网功耗，支持切换配方或标为已有库存。
3. **蓝图校验与导出（`aic blueprint` / `bp`）**：检查基地蓝图的碰撞、供电、端口连接与地区上限，可在终端预览或导出为地区存档。
4. **多基地离散仿真（`aic sim`）**：按 0.5 秒一拍推进地区存档，输出各产线稳态吞吐、设备利用率和堵料/断电诊断，支持从保存点继续运行。
5. **桌面端与网页端**：内置单人本地 HTTP + WebSocket 服务驱动 React + PixiJS 界面，提供实时游戏主舞台、本地多存档管理、局内共享仓库、图鉴、蓝图库、2D 俯视只读预览与配方分析工作台，并可打包为跨平台桌面应用。

---

## 快速上手

日常任务通过仓库根目录的 `justfile` 运行（`just` 按 Rust / Web / Desktop 目录顺序分组查看全部命令）：

```bash
# 首次准备：安装前端与桌面依赖
just setup

# 可选：下载自托管字体；不下载时使用系统回退字体，不影响开发、构建和检查
just fonts

# 查询内置游戏数据
just cli data items 电池
just cli data regions

# 运行内置毕业产线规划
just cli plan data/plans/wuling_graduation.toml

# 蓝图校验、终端预览与仿真（支持单文件、多文件、通配符选择器或目录，严格按蓝图内 intended 自动分地区运行）
just cli bp check "data/blueprints/builtin/wuling_*.json"
just cli bp preview "data/blueprints/builtin/wuling_*.json"
just cli-release bp sim "data/blueprints/builtin/wuling_*.json" --duration 24h --save-out wuling_24h.save.json

# 本地启动网页版（两个终端分别运行）
just server
just web

# 启动或打包桌面端
just desktop-dev
just desktop-build
```

### 规划配置示例

```toml
region = "wuling" # valley_iv / 四号谷地，或 wuling / 武陵

[targets] # 最终净产出目标（个/分钟）
"高容武陵电池" = 6
"灼铜装备原件" = 6

[productions] # 可选：固定中间产物的稳态总产速
"重息壤" = 60

[recipe_overrides] # 可选：优先使用的配方
bright_cuprium = ["bright_cuprium_from_gas"]
```

---

## 仓库目录

```text
endfield-aic/
├── crates/
│   ├── aic-data/       # 物品、建筑、配方、地区的静态数据
│   ├── aic-planner/    # 产线规划与依赖树计算
│   ├── aic-sim/        # 地区存档、工厂校验与 2Hz 离散仿真
│   ├── aic-blueprint/  # 蓝图格式、落位、提取与多文件/通配符地区装配
│   ├── aic-game/       # 实时游戏会话、本地多存档、三档历史与蓝图目录缓存
│   ├── aic-cli/        # 命令行入口（data / plan / blueprint / sim）
│   └── aic-server/     # 单人本地 HTTP + WebSocket 接口壳与静态网页托管
├── data/               # 本地数据根：blueprints/、plans/、saves/、logs/、config.json
│   ├── blueprints/     # 蓝图目录（builtin/ 内置只读预设，user/ 用户自建）
│   └── plans/          # 产线规划 TOML 示例配置
├── web/                # React + PixiJS 前端界面
├── desktop/            # Tauri 2 桌面安装包壳
├── scripts/            # 字体、参考仓库等维护脚本
└── docs/               # 设计说明与游戏规则整理
```

---

## 提交前检查

```bash
just fmt    # 格式化 Rust 代码与 justfile
just check  # 格式检查 + Clippy + Rust 测试 + 桌面壳检查 + 前端检查与构建
just clean  # 清理编译产物（保留依赖、下载字体与用户数据）
```

详细文档索引见 [docs/README.md](./docs/README.md)。
