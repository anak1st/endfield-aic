# 项目路线与技术选型

项目围绕“静态产线规划”和“多基地离散仿真”两个引擎展开，共用一套静态游戏数据（`aic-data`），分别通过命令行（`aic-cli`）和本地服务（`aic-server` → `web/` / `desktop/`）提供使用入口。

```text
                ┌──────────────────────────┐
                │   aic-data (静态游戏数据)  │
                └───────┬──────────┬───────┘
                        │          │
             ┌──────────▼──┐    ┌──▼───────────────┐
             │ aic-planner │    │     aic-sim      │
             │   产线规划   │    │  校验 + 2Hz 仿真  │
             └──────┬──────┘    └────────┬─────────┘
                    │                    ▲
                    │           ┌────────┴─────────┐
                    │           │  aic-blueprint   │
                    │           └────────┬─────────┘
                 ┌──┴────────────────────┴──┐
                 ▼                          ▼
         ┌────────────────┐         ┌────────────────┐
         │    aic-cli     │         │   aic-server   │
         └────────────────┘         └───────┬────────┘
                                            ▼
                                    ┌────────────────┐
                                    │   web (React)  │
                                    └───────┬────────┘
                                            ▼
                                    ┌────────────────┐
                                    │ desktop(Tauri2)│
                                    └────────────────┘
```

---

## 技术选型

### Rust 核心工作区
- `clap`：命令行参数解析
- `unicode-width`：终端表格宽度对齐
- `thiserror` / `anyhow`：库内类型化错误与命令行错误链
- `tracing` / `tracing-subscriber`：日志与耗时输出
- `serde` / `serde_json` / `toml`：配置、蓝图、存档与接口序列化
- `axum` / `tokio` / `tower-http`：本地 HTTP 接口、跨域限制与静态资源托管

### 前端与桌面壳
- `web/`：React + TypeScript + Vite + Tailwind CSS + Zustand + Radix UI + PixiJS + React Router + React Flow
- `desktop/`：Tauri 2（独立工作区，进程内启动 `aic-server` 并随包提供静态前端与命令行工具）
- 字体：自托管 MiSans 与 JetBrains Mono，不入库，由脚本按需下载

---

## 接口形态

### 命令行（`aic-cli`）

```bash
aic-cli data items|buildings|recipes|regions [关键词]
aic-cli data export --out <目录> [--check]
aic-cli plan plans/<场景>.toml [--ascii] [-o report.txt]
aic-cli blueprint check|preview|to-save|sim blueprints/builtin/<地区> ...
aic-cli sim info|check|preview|run <存档> ...
```

### HTTP（`aic-server`）

已实现：
- `GET /api/health`：存活检查
- `GET /api/blueprints`：平铺扫描 `builtin/` 与 `user/` 目录的全部蓝图摘要（按来源与 `info.tags` 展示，单文件损坏隔离）
- `GET /api/blueprints/{source}/{id}`、`POST /api/blueprints/user`、`DELETE /api/blueprints/user/{id}`：单张蓝图完整详情（含 `requirements.core` 建议核心位置）与用户蓝图保存/删除
- `POST /api/plan`：多目标产线规划求解
- `GET /api/data/status` 与 `POST /api/data/restore`：查询随包资源并覆盖恢复本地默认数据
- `GET/POST /api/saves`、`GET/PATCH/DELETE /api/saves/{id}`、`DELETE /api/saves/{id}/snapshots/{snapshot_id}`：全游戏三层多存档与历史快照管理
- `POST /api/session/{load,save,close}`：游戏会话生命周期（加载存档、保存至当前存档、关局）
- `WS /api/session/ws`：局内唯一实时双向通道（连接私有视角订阅 `subscribe`、播放/步进/仓库命令与有序 `ack` / `snapshot` / 2Hz `frame` 推送）
- 静态游戏数据：构建期由 `aic-cli data export` 导出到 `web/src/generated/`，随前端一起打包

后续规划：
- 实时会话内的设备建造、连线、批量操作、仓库调节、生产报表与用户蓝图保存接口

---

## 阶段状态

| 阶段 | 状态 | 关键能力 |
| :--- | :--- | :--- |
| **Phase 1** 数据与命令行 | ✅ | 物品、建筑、配方、默认优先级与 `aic data` |
| **Phase 2** 规划与仿真 | ✅ | 多树规划、蓝图校验、存档格式与 2Hz 离散仿真 |
| **Phase 3** 界面与桌面包 | 🚧 | 2D 蓝图预览、图鉴、实体互跳与合成树、配方分析、Tauri 桌面包与内置数据恢复 |
| **Phase 4** 实时与编辑 | ⏳ | 实时仿真会话、动画插值、蓝图编辑与保存 |
| **Phase 5** 产线图与 3D | ⏳ | 自由产线图与 3D 视口 |
