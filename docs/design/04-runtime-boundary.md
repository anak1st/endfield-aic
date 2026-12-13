# 前后端边界、运行态契约与前端目录归属

> 本文回答三个问题：**谁是真值**、**什么跨过边界**、**每个能力大致该放在哪个目录**。
> 文中字段、频率、体积与目录都只是**当前阶段的初始基线**，用于对齐当下实现；
> 阶段推进后按实测与交互手感调整，调整时同步更新本文即可，不视为破坏约定。

---

## 一、三条边界

| 层 | 真值所在 | 跨边界的内容 | 前端能否自行推导 |
| :--- | :--- | :--- | :--- |
| **静态数据**（物品/建筑/配方/地区） | `aic-data` 编译期常量 | `/api/catalog` 的原生定义 | 可以：派生索引、速率折算、合成链 |
| **结构**（基地布局） | 服务端会话持有的 `RegionSave` | 布局 + `ValidationReport` + `layout_rev` | 可以：展开为 `ResolvedBaseLayout` 供渲染 |
| **运行态**（世界） | 服务端 `SimWorld` | 2Hz 帧（槽位/设备/仓库/电网/阵列） | **不可以**：只能插值与表现 |

一句话：**前端可以重算「怎么画」，不能重算「世界怎么走」。**

---

## 二、职责表

| 能力 | 服务端 | 前端 |
| :--- | :--- | :--- |
| 静态数据查询 | 直接序列化 `CATALOG` | 建 `itemMap` / `buildingMap` / `recipeIndex` |
| 布局读写 | 校验、落盘、版本号 | 编辑交互、乐观预览、渲染 |
| 离散推演 | 唯一执行者（2Hz 定步长） | 消费帧、60fps 插值、特效 |
| 合法性判定 | **裁判**（返回 canonical 结果） | 即时提示（放置预览、端口连通） |
| 配方选择 | 按来料动态挑选并写入帧 | 展示「当前配方」+「候选配方」 |
| 持久化 | `saves/` 原子写、自动存档 | 只发命令，不直接写 `data_dir` |
| 蓝图 | 导入/导出（`capture`/`stamp`） | 框选、命名、导入导出对话框 |

---

## 三、四条数据流

```text
A. 读静态   GET /api/catalog ──────────────► domain/catalog + domain/recipes（一次性缓存）
B. 读结构   GET /api/session/layout ───────► resolveBaseLayout + buildStaticTopology
             （当前为 /api/blueprints/{region}，字段不变，仅换语义）
C. 读运行态 WS /ws/session（2Hz 帧）───────► simFrameBuffer ──► 60fps 插值渲染
D. 写       POST /api/session/commands ────► 校验 → 应用 → 重编译 → 恢复 → 返回 canonical
```

关键点：

1. **B 与 C 用 `layout_rev` 绑定**：帧只对生成它的布局版本有效，编辑后旧帧一律丢弃。
2. **D 的返回即权威**：结构编辑后服务端回全量布局与校验，前端不合并本地推导结果。
3. 静态数据不带版本号变化语义：它是编译期常量，随二进制一起升级。

---

## 四、帧契约（初始形态，可演进）

> 下列字段与频率是实时推演落地时的第一版草案；进入实现后按实测带宽、CPU 与手感调整。

```text
Frame {
  seq: u64,              // 单调递增，断线重连据此判断丢帧
  tick: u64,             // 世界离散拍号（2Hz）
  layout_rev: u32,       // 与布局版本绑定
  power_outage: bool,
  warehouse: [{item, count}],                    // 稀疏非零
  devices:  [{dev, state, recipe?, progress?, outputs?}],
  nodes:    [{node, cells: [{offset, item, cooldown}]}],   // 稀疏
  formations: [{area, accum, active}],
}
```

- 索引与版本：`dev` / `node` 使用布局内稠密下标，由 `layout_rev` 保证两侧一致；越界即视为版本不匹配并请求全量布局。这是当前阶段最省带宽的取法，若后续出现跨基地/跨地区视图，可改为语义锚点。
- 频率与体积：默认跟随 2Hz 世界节拍；倍速或高密度基地下可提高帧率、合帧或降频，具体策略按实测确定，不预设硬上限。首发单帧体积按几十 KB 量级控制，随物品密度与压缩方式调整。
- 全量/增量：初期可先用「逐帧全量 + 稀疏槽位」，数据规模尚小、实现最简；带宽或解析成本不合算时再引入周期性关键帧 + delta。断线重连一律先收一次全量。

---

## 五、命令契约（首批命令，可扩展）

```text
POST /api/session/commands
{ idempotency_key, command }

→ { layout_rev, validation[], frame_seq, result }
```

| 命令 | 语义 | 是否触发重编译 |
| :--- | :--- | :--- |
| `place` / `remove` / `rotate` | 建筑与物流增删改 | 是 |
| `set_mode` / `set_recipe_lock` | 运行模式与配方锁定 | 是 |
| `set_rate` / `set_limit` | 准入限流与定量通行 | 是 |
| `toggle` | 设备开关 | 是（拓扑不变，成本更低） |
| `import_blueprint` / `export_blueprint` | 框选导入导出 | 是 |
| `undo` / `redo` | 布局快照栈 | 是 |
| `play` / `pause` / `speed` / `step` | 推演控制 | 否 |

当前约定：

1. 命令幂等，重复提交同一 `idempotency_key` 返回同一结果；命令集合按玩法需要继续增补。
2. 结构类命令默认「暂停 → 应用 → 恢复」。当前实测编译与恢复均在几十毫秒量级，可交互；若后续蓝图规模显著增长，可改为后台重编译 + 帧暂停提示。
3. 失败返回结构化错误码（`code` + 中文 `message`），前端可定位到具体建筑与格子。

---

## 六、两层校验的定位

1. **前端**：即时提示，关注交互体验（放置越界、端口未对接、供电未覆盖、路径冲突）。
2. **服务端**：最终裁判，关注存档合法性与仿真安全。
3. 冲突时**以服务端为准**，前端不得静默保留自己的判定；UI 应直接展示服务端返回的 `ValidationReport`。
4. 前端校验可以比服务端更宽松（允许暂时悬空、未供电），但不得比服务端更严格而阻止合法操作。

---

## 七、前端目录归属与拆分规则

### 1. 准入规则（当前版本）

`features/<name>/` 优先在同时满足以下两条时建立：

1. 有两个及以上页面消费者；
2. 内部包含多个组件或自身交互状态。

依赖方向建议保持 `features → domain + ui`、`pages → features`，避免 `features → pages/shell` 反向依赖；单页面专用视图留在对应 `pages/` 子目录，不预建空目录。若后续出现需要跨页面共享状态的场景，允许新增轻量共享层，但需先更新本节。

### 2. 规划表（按落地顺序）

| 能力 | 归属目录 | 建立时机 | 备注 |
| :--- | :--- | :--- | :--- |
| 配方卡与物品一跳配方 | `features/recipe/`（✅ 已建） | 已落地 | 侧栏只展示直接配方与限量条目 |
| 实体弹窗与互跳 | `features/entity/` | A 阶段 | 设备/配方/物品统一视图栈，三个一级界面共用 |
| 工艺图工作区（合成链 / 全部配方） | `features/recipe/chain/` | P1 | 覆盖层形态；侧栏不再递归展开 |
| 会话协议（帧解码 / rev 校验） | `domain/session.ts` | P0.5 | 纯逻辑，可单测 |
| 会话状态（连接 / 播放 / 倍速） | `shell/sessionStore.ts` | P0.5 | 独立 zustand 切片，不塞进 `workspaceStore` |
| 运行态控制条（播放/暂停/倍速/单步） | `features/runtime/` | 出现第二个消费者（统计页或报告页）时 | 不足两个消费者就先留在蓝图页 |
| 存档库 / 自动保存指示 / 导入导出对话框 | `features/save/` | 顶栏菜单或开始页接入时 | |
| 指标图表（吞吐/利用率/电网） | `features/metrics/` | 蓝图 HUD 与报告页共用时 | 图表数据整形函数放 `domain/` |
| 建造工具条 / 幽灵预览 / 网格吸附 | `pages/blueprint/editor/` | 编辑功能落地时 | 仅画布消费，不升级为 feature |
| 规划工作台 | `pages/plan/` | 规划页落地时 | 独立一级视图 |
| 3D 视口 | `engine/` | 3D 阶段 | 复用 `BaseViewportProps` 契约 |

### 3. 体量取向（防止目录失衡，不作硬性卡线）

- 组件文件明显变长（量级上超过约 300 行）时，优先按「容器 / 卡片 / 子视图 / 纯函数」拆分，而不是在文件里堆分支。
- 同一目录文件数明显增多时，按职责再分层（例如卡片与容器分开），保持一眼能看出入口文件。
- 同一目录内不混放纯逻辑与 React 组件：可复用的纯逻辑下沉 `domain/`，仅本切片使用的表现格式化可留原处。
- 新增一级目录时同步更新 `web/README.md` 与 [01-architecture.md](./01-architecture.md)，保持文档与实现一致。

---

## 八、服务端目录规划（草案）

```text
crates/aic-sim/src/session/     # SimSession：Arc<CompiledRegion> + SimWorld + 编辑恢复
├── mod.rs                      # 会话生命周期与命令入口
├── command.rs                  # 编辑/控制命令枚举与幂等键
└── frame.rs                    # 帧结构、关键帧与 delta 生成

crates/aic-server/src/routes/
└── session.rs                  # /api/session/* 与 /ws/session
```

原则：`aic-sim` 只依赖 `aic-data` 与标准库；会话层不进 `aic-server`，保证 CLI 未来也能复用同一套「可编辑世界」。

---

## 九、当前阶段的不变量（可修订）

> 以下为当下阶段性的硬边界，用于避免返工；若未来引入客户端预测、离线模式或多端协同，先修订本节再改实现。

1. 前端永不推进 tick。
2. 帧不得脱离 `layout_rev` 使用。
3. 写命令必须经服务端校验后才落盘。
4. `saves/` 是唯一持久化真值，`blueprints/` 只是 IO 格式与种子数据。
5. 客户端不直接写 `data_dir`。
6. 静态数据只增不改语义：新增字段必须对旧前端可忽略。
