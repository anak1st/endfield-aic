# 模块分工、核心流程与会话事务模型

本文说明工作区各子包的分工与依赖关系、主要数据链路，以及单人实时会话与三层存档的事务模型。

---

## 一、子包分工与技术栈

| 子包 | 负责什么 |
| :--- | :--- |
| `aic-data` | 物品、建筑、配方、地区、默认优先级与环境域能力；配方显式声明默认/兼容设备、主产物与随机产出分支，阵列数值由相位规则表派生（仅依赖 `serde`） |
| `aic-planner` | 稳态产线规划：按优先级展开配方、建筑上限回退、副产抵扣、闭环收敛与环境维持 |
| `aic-sim` | 单地区工厂校验、扁平拓扑编译、2Hz 离散仿真引擎与原生 `RegionSave` 恢复 |
| `aic-blueprint` | 蓝图文档读写（`placement` / `info` / `requirements`）、旋转、提取、原子落位与多文件/通配符地区装配 |
| `aic-game` | 游戏运行态与持久化核心：三层多存档（`SaveStore`）、三档生产历史（`RegionHistory`）、单人实时多地区会话（`GameSessionManager`）、生命周期事务门面（`GameRuntime`）与蓝图目录缓存 |
| `aic-cli` | 薄命令行壳：`data` / `plan` / `bp` / `sim` 参数解析与终端报表/地图渲染 |
| `aic-server` | 薄本地 HTTP + WebSocket 服务壳（Axum）：映射路由、Origin 防护、随包数据同步与可选前端静态托管 |
| `web/` | React + TypeScript + Vite + Tailwind + Zustand + Radix UI + PixiJS + React Flow 前端界面 |
| `desktop/` | Tauri 2 独立桌面交付壳（`exclude = ["desktop"]`），进程内绑定随机本机端口启动 `aic-server` 并随附默认资源与 CLI |

**依赖方向**：运行期严格单向——`aic-data` 在最底层，`aic-planner` 仅依赖 `aic-data`，`aic-sim` → `aic-blueprint` → `aic-game` → `aic-server` 逐层向上（测试期例外：`aic-sim` 的 `dev-dependencies` 引用 `aic-blueprint` 以复用内置蓝图做集成仿真测试）。前端仅通过本机 HTTP 与 WebSocket 通信，不直接依赖 Rust 代码。

---

## 二、三条核心流程

### 1. 静态产线规划

```text
TOML 配置或网页请求 → 合并地区限制与用户覆写 → 迭代收敛稳态流量
→ 生成拓扑依赖图与共享独立多树 → 输出稳态速率、设备清单、资源占比与告警
```

同样的输入产出确定性结果；建筑上限触顶回退与环境/资源缺口均带显式告警。阵列用量单独记为直穿格、整带、阵列区与投影片，不与实体设备台数混用；规划按五条直线满带的最优摆法估算，实际蓝图仿真仍逐格处理任意布局。

### 2. 蓝图装配与离线仿真

```text
读取单/多张蓝图（支持通配符）或已有 RegionSave → 展开双层网格并做静态校验
→ 编译成扁平拓扑并恢复运行态 → 逐拍推进 2Hz 三阶段仿真 → 导出新存档与统计报告
```

预热（`--warmup`）仅过滤统计观测窗口，不改变物理演化轨迹；手工改过的 `RegionSave` 恢复时会自动清洗非法运行态并输出诊断告警。

### 3. 本地实时游玩与桌面交付

```text
独立服务或桌面壳启动（绑定 data_dir）
→ 前端直接导入构建期导出的静态目录（web/src/generated/）
→ HTTP 管局外资源（蓝图、规划、存档管理、会话生命周期）
→ 单条 WebSocket（/api/session/ws）承载局内订阅、实时命令与 2Hz 动态帧推送
```

---

## 三、单人会话与保存事务模型

软件定位为**单人单会话本地工具**，所有实时状态、版本与落盘权威都在后端 `aic-game`：

```mermaid
flowchart LR
    Client["浏览器 / 桌面窗口"] -->|"HTTP 生命周期"| Runtime["GameRuntime (lifecycle_lock)"]
    Client <-->|"唯一 WS (4001 接管)"| Session["GameSessionManager"]
    Runtime -->|"load / delete / close"| Session
    Runtime -->|"save / create / delete"| Store["SaveStore (write_lock)"]
    Session -->|"10m 后台自动存档"| Store
```

1. **时钟所有权**：
   - 每个地区的 `SimWorld` 独立拥有自身物理拍号 `world.tick`，加载与步进均不强行改写；
   - 会话级统一时钟 `unified_tick` 从 `snapshot.json` 的 `tick` 恢复，每推进一拍递增 `1`，用于前端世界时钟与三档历史桶 `end_tick`。
2. **版本与未保存标记**：
   - 每次加载生成唯一 `session_id`，`state_rev` 与 `saved_rev` 归零；每推进一步或调整总仓库存 `state_rev += 1`；
   - 权威未保存标记 `dirty = (state_rev > saved_rev) || save_id.is_none()`，随每次 `Snapshot`、`Frame` 与保存回执下发，前端不自行推算。
3. **保存提交顺序与冲突处理**：
   - 落盘写入前在内存短锁内捕获 `CapturedSessionState { session_id, state_rev, ... }`，文件 IO 放在阻塞线程池完成；
   - `SaveStore` 在 `write_lock` 下写入临时目录并原子重命名入位；同一 `session_id` 内仅当 `draft.state_rev >= slot.latest_state_rev` 时推进 `save.json` 的 `latest_snapshot_id`（不同 `session_id` 如读档新分支则推进为新 latest），杜绝迟到自动存档把最新指针回退到旧状态；
   - 落盘后调用 `mark_saved` 校验当前活跃会话的 `(session_id, save_id)`：若落盘期间已切换或关闭会话，手动保存返回 **HTTP `409 Conflict`**，后台自动存档静默放弃回写且不广播 `AutoSaved`；前端收到 `SaveSessionResponse` 后同样核对 `session_id` 才回写状态。
4. **生命周期串行与整档 fail-closed**：
   - `GameRuntime` 用异步 `lifecycle_lock` 串行化「建档并加载」「读档」「删档」「删快照」「关闭会话」，杜绝删除活跃存档与读档之间的 TOCTOU；服务端禁止删除当前活跃存档或存档内唯一快照；
   - 存档采用**整档 fail-closed**：扫描或加载某存档时，若 `save.json`、`latest_snapshot_id` 或任意快照的 `snapshot.json`、地区清单 `regions`、以及所声明的 `regions/<r>.json` / `history/<r>.json` 缺失或损坏，均将该存档整体标记为损坏并拒绝加载（不影响同目录下其他独立存档的展示与加载）。
5. **单 WebSocket 接管语义**：
   - 同一时刻至多存在一条活跃 `/api/session/ws` 连接；新连接接入时，服务端向旧连接发送专用关闭码 **`4001 (superseded)`** 并结束旧连接；
   - 前端收到 `4001` 后立即进入 `superseded` 状态并**停止自动重连**（防止多标签页互踢），顶部提示用户并保留「重新接管」按钮。
