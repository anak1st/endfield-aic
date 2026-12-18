# TODO — 进度与下一步路线图

本文件是项目唯一的进度与待办清单；架构、游戏模式与界面规范见 [docs/README.md](./docs/README.md)。

---

## 一、实时游戏主线（`/` 主舞台）

> 详细玩法流程见 [docs/game/00-overview.md](./docs/game/00-overview.md)，实时界面与交互见 [docs/design/09-frontend.md](./docs/design/09-frontend.md)。

- [ ] **Phase 2 · 设备实时详情与运行态控制**
  - 单击画布设备弹出实时运行态详情（当前配方、进度条、各槽物品数量、运行状态灯）
  - 接入运行态控制：启停开关、切模式、选品配置、从共享总仓手动塞料/取料
- [ ] **Phase 3 · 单件建造与物流连线**
  - 底部横向设备与物流快捷栏；放置模式（`R` 旋转、幽灵预览、连续放置）
  - 传送带与管道正交拖拽铺设（`R` 切换弯折方向）、自动分流/汇流/跨桥与基础撤销/重做
  - 地图常驻协议核心只允许移动与旋转，不提供删除；每座基地始终恰好保留一台
- [ ] **Phase 4 · 生产报表与历史曲线**
  - 服务端汇总实际 1 分钟速率、三档历史曲线（60m / 24h / 7d，按需将 `RegionHistory` 拆分为展示数据与采样检查点）与已运行设备的理论满载速率
  - 前端提供全物品产耗对比表与三档趋势曲线视图
- [ ] **Phase 5 · 批量选择与游戏内蓝图联动**
  - `X` 划选进入批量选择态，长按已勾选组进入操控态（整体移动、`R` 旋转、`C`/`V` 复制粘贴、`D` 删除并保护协议核心）
  - 接入 `Blueprint::capture` / `stamp`，支持在游戏内框选生成用户蓝图与放置已有蓝图
- [ ] **Phase 6 · 表现与架构收口**
  - [x] 2Hz 帧的在途物品连续插值：显示延后一拍、在相邻格锚点间沿中心线滑行并随切线整体旋转（含离场尾段）；画布帧率上限可在设置页选 30 / 60 / 90 / 120 FPS（后端保存在 data/config.json）
  - [ ] 设备状态微动效
  - 为实体引入稳定 `EntityId`，逐步改为服务端权威连通下发

---

## 二、视觉、数据与前端体验

- [ ] **2D 俯视结构图完善**：继续补全建筑独立核心机芯矢量，并让建筑产物角标更清晰地呈现当前配方（见 [docs/design/10-visual-and-canvas.md](./docs/design/10-visual-and-canvas.md)）
- [ ] **武陵外围资源带核查与建图（暂缓）**：待能绘制自然地图后，再核对武陵 5 座基地周边水体、酸液池与气井配额，并支持自然资源点与外置净水节点
- [ ] **农业环境条件建模**：把水蒸气提供的湿润环境与息壤气提供的息壤环境接入农田生长规则；当前只完成了气体散布与环境定义
- [ ] **前端状态与交互打磨**
  - 为桌面端 `desktop/tauri.conf.json` 配置显式 CSP 策略
  - 桌面 sidecar 跨平台验证与异常退出加固：实测 Windows/Linux 的启动、退出与孤儿进程回收（Windows 可评估 Job Object）
  - `gameStore` 按需进一步拆分存档 CRUD 与会话状态并消除单一 `actionBusy` 串扰
  - 四张分析表列定义收口为 `Column[]` 配置
  - 页面返回来源改用 React Router `location.state` 替代全局 `entryOrigin`；按需拆分偏大的 `SavesPage` / `BlueprintLibraryPage` 并统一 `AssetDetailDrawer` 命名

---

## 三、存档与会话

- [ ] **逐条确认仍保留的“兜底”**

  2026-12-17 的重构已取消缺失地区自动补空白，以及非法 `active_region` / `active_zones` 回落（这些情况现在使整个加载失败），也移除了缺失 `version` 的默认补齐。仍需确认：`restore_world_snapshot` 对溢出槽位、非法物品/配方、异常配额余数的清洗只写告警；列表扫描忽略点开头的临时/回收目录与非法命名的顶级目录；自动存档失败只写日志、前端没有失败提示。需要逐条确认哪些保留、哪些改成严格报错或界面提示。

- [ ] **补充失败路径与并发测试**

  现有测试覆盖同一命令队列下的并发读取、自动存档计时（暂停也计时）、同档加载最新幂等、旧连接命令拒绝、切档先保存、退出先保存、活跃存档删快照、最新按时间取与自动裁剪。仍缺：写盘失败时留在原会话/原存档的具体断言、自动存档与手动保存同时到达的确定时序、多进程同时写同一数据目录的处理（当前没有跨进程互斥）。

- [ ] **存档术语与代码名统一**

  文档已经把槽位下的原子单位叫“存档”，代码类型仍叫 `SnapshotMeta` / `snapshot_id` / `snapshots/`。需要在后续外观与接口命名重构中决定是否统一，不影响当前行为。

---

## 四、近期审查未关闭项（2026-12-17）

> 已完成的审查项已删除；以下只保留当前仍未关闭的问题。

### 文档与注释

- [ ] **中｜同一实现细节在多篇文档重复且已开始漂移**：自动存档 600s/10 份/暂停计时至少出现在 `docs/README.md`、`docs/design/01-architecture.md`、`docs/design/06-session.md`、`docs/design/07-saves.md`、`docs/game/00-overview.md`、`docs/game/10-saved-state.md`；应指定一篇主文档，其余只链接。
- [ ] **中｜设计文档逐字段抄 Rust 结构体，维护成本过高**：`docs/design/02-data.md`、`05-simulation.md`、`06-session.md`、`07-saves.md` 仍有字段/类型清单；建议只保留稳定契约/不变量，或明确标注“实现快照，以代码为准”。
- [ ] **中｜“存档/快照”术语仍混用**：设计文档仍大量以“快照”指槽下的存档（如 `docs/design/07-saves.md` 与 `docs/README.md`）；需要定一套用户术语并保留代码名的单次映射。

### 命名、参数与可维护性

- [ ] **中｜`CreateSaveParams` 把文件路径与流程开关混入领域参数**：`crates/aic-game/src/runtime.rs` 的 `builtin_blueprints_dir: PathBuf`、`load`、`paused` 分别属于存储适配、用例编排与会话启动选项，建议拆成种子来源对象与打开选项，避免非法组合 `paused=true,load=false`。
- [ ] **低｜多个函数靠 `allow(clippy::too_many_arguments)` 压告警**：`aic-sim` 的 `compile_device` / `compile_device_behavior` / `base_compile` / `compile_logistics_fitting` / `push_single_cell_node` / `validate_path_layer` / `fill_checked_buffer` 等 7 处，以及 `aic-planner/src/graph.rs` 的 3 个递归构建函数；应优先为共享上下文（编译、树构建、恢复缓冲区）建模。另有 `formation.rs` 的缺输入回退到硬编码 `Xiranite` 应改为数据校验失败，`resolver.rs` 的 600/32/0.5/1e12 常量缺用途说明。
- [ ] **低｜前端仍有硬编码的物品展示色**：`web/src/engine/layers/simItemsLayer.ts` 的 `FLUID_ITEM_COLORS` / `CATEGORY_DOT_COLORS` 不在 `aic-data` 单一来源内；建议导出展示元数据，否则新增物品不会自动获得约定颜色。
- [ ] **低｜注释详略与语气尚未统一**：同目录中仍并存冗长步骤说明与极简组件；本轮已去掉部分“不再 / 收口 / 口径”等过程措辞与旧实现对比，但后续改到相关文件时应按“模块头说明职责、公共项说明不变量、函数内只注非显然步骤”补齐，不强行统一点数。
- [ ] **低｜测试存在时序假设与组件覆盖缺口**：`aic-game` 的部分运行时测试用真实 `sleep`/超时断言“仍在等待”；前端 Vitest 运行在 `node` 环境，没有组件交互测试，Select 键盘行为与原生关窗保存仍未自动化覆盖。另见第三节的失败路径与并发测试缺口。
