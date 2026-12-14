# 架构评审与演进结论

> 基线：2026-12-14，提交 `d2788f1`。本文由外部评审稿收敛而来，并按源码逐条核对：
> **✅** 已对源码核对；**⚠️** 未复现或依赖环境；**📝** 属判断而非事实。
> 当前执行清单见 [TODO.md](../TODO.md)，前后端边界见 [design/04-runtime-boundary.md](./design/04-runtime-boundary.md)。

---

## 一、总体判断

1. 现有主线值得保留：强类型静态数据 → 声明式蓝图/存档 → 不可变编译拓扑 → 可变离散世界 → 2Hz 确定性 tick。
2. 不需要改成 60Hz 服务端，不需要前端推进世界，也不需要重写成 ECS。
3. 真正要补的是五个边界：会话所有权、实例身份、四类契约、动画时间线、渲染中立的场景与资产。
4. 近期优先级是**先修存档往返与接口边界**，再补会话与协议；3D 与框架迁移不进入当前路线。

当前规模：Rust 约 2.7 万行、TS 约 1.2 万行；Rust 64 个测试 + 前端 19 个测试，`just check` 全绿；主包 813.40 kB（gzip 249.36 kB）。

---

## 二、当前真实链路

### 1. 批处理仿真

```text
aic sim run / aic bp sim
  → RegionSave::simulate_with_progress
      → compile() → SimWorld::new → restore_world_snapshot
      → 逐个 tick_step
      → SimReport + capture_world_snapshot → 新 RegionSave
```

- `SimWorld<'a>` 借用 `&'a CompiledRegion`（`aic-sim/src/world.rs:325`）；世界生命周期只在一次函数调用内。
- 暂停、倍速、单步、编辑、订阅、自动保存，不是在这个函数外面套一层循环就能得到的。

### 2. Web 检视

```text
bootstrap / selectRegion
  → catalogStore（/api/catalog + /api/blueprints）
  → resolveBaseLayout + buildStaticTopology
  → TopDownViewport（Pixi 分层 + 相机补间 + simFrameBuffer 占位）
```

静态分工是清楚的；风险在于继续把网络、帧同步、插值、状态机、特效塞进 `TopDownViewport`，会变成同时懂世界、编辑与渲染的巨型模块。

### 3. 实例身份

```text
BaseFactory.buildings / belts / pipes: Vec<_>
  → 数组下标 → SelectionRef { type, index }
  → 拓扑节点键 / 侧栏 / 命中测试
```

下标适合只读蓝图，不适合编辑与动画：删除、排序、移动、撤销都会让下标失去身份；`layout_rev` 只能作废旧帧，不能替代稳定 ID。

---

## 三、目标分层

| 层 | 负责 | 不应负责 |
| :--- | :--- | :--- |
| 数据 / 布局 | 定义与玩家想建什么 | 每帧位置、GPU 对象 |
| 编译器 | 布局 → 不可变高效拓扑 | 网络、动画 |
| 世界 / tick | 下一拍世界是什么 | 颜色、模型、音效 |
| 会话 | 世界所有权、命令顺序、时钟与保存 | React、渲染器 |
| 帧 / 事件 | 跨边界的权威事实 | 补间、粒子、镜头语言 |
| 时间线 | 离散事实 → 连续时间 | 修改世界 |
| 场景视图模型 | 可显示实体、变换、视觉状态 | 推进规则 |
| 表现层 | 动画、特效、音频、反馈 | 决定库存与配方 |
| 渲染器 | 具体绘制与拾取 | 会话、存档、规划 |

---

## 四、实时会话要点

1. **所有权**：长期会话同时持有 `Arc<CompiledRegion>` 与 `SimWorld` 会形成自引用；应把 `SimWorld` 改为持有 `Arc<CompiledRegion>`，或让二者在专用仿真线程的同一作用域内长期存在，不用 `unsafe` / `Box::leak` / 伪 `'static` 绕过。
2. **CLI 与 Web 共用**：CLI 创建会话 → 推进 N 拍 → 出报告/存档；Web 创建会话 → 收命令/时钟 → 持续发帧。原 `simulate` 保留为批处理外观。
3. **配置拆分**：`WorldConfig`（影响物理与回放，进存档）、`BatchRunOptions`（时长、预热、进度）、`PlaybackConfig`（暂停、倍速、单步，不影响相同拍数的结果）。
4. **命令是事务**：`CommandEnvelope { session_id, idempotency_key, expected_layout_rev, payload }`；在拍边界校验 → 候选布局 → 校验与编译 → 恢复世界 → 一次性提交 → `layout_rev + 1` → 返回 canonical 布局。失败不提交，旧 rev 拒绝，重复命令不重复生效。
5. **四类 DTO 不混用**：Command（意图）、Event（已提交事实）、Frame（某 rev/tick 的只读投影）、Save（完整检查点）。
6. **四类标识**：静态定义 ID（BuildingId/ItemId/RecipeId）、存档内 `EntityId`、编译内稠密下标、渲染句柄。外部命令、选择、撤销、动画、2D/3D 导航一律用 `EntityId`；编译器内部继续用下标。
7. **协议**：首版就带 `session_id / epoch / seq / tick / layout_rev / protocol_version / catalog_version`；先做 2Hz 全量稀疏帧 + 有界最新帧背压，帧可合并、事件不可静默丢失，缺口即重同步。
8. **自动保存**：拍点捕获 owned save，再后台串行写盘；世界锁内不做编译与文件 IO；保存按代际 latest-wins。

---

## 五、动画与 3D 要点

1. 服务器保持 2Hz，客户端按刷新率渲染；位置与进度可插值，库存、配方、合法性不插值；通常落后权威帧一个传输间隔。
2. 乱序、重复、断线、epoch/rev 变化一律重置；暂停冻结世界表现时间，但相机补间仍用 wall time。
3. 物流动画不能靠“同物品最近格匹配”猜身份；应由实际搬运生成轻量运动段（`motion_id + item + from/to + start_tick + duration`），关键帧负责纠偏。
4. 设备视觉状态由 Rust 投影（Idle / Starting / Working / Blocked / Unpowered / Disabled），前端只做过渡，不重猜规则。
5. 3D 与 2D 共享场景、选择、帧与视觉状态，不共享 Pixi/Three 对象、相机与拾取；`BaseViewportProps` 应拆成通用场景契约 + 各自视口选项。
6. `domain/geometry.ts` 与 `domain/topology.ts` 的布局/拓扑可映射到 3D XZ 平面，不需要重写；`CELL_SIZE` 只属于 2D。

---

## 六、前端形态

1. 当前保持单包。出现独立消费者（CLI 可视化、独立 3D 应用、多端）后再拆 pnpm workspace，不预建空包。
2. 未来目录增量：`runtime/`（会话客户端、帧时间线）、`scene/`（场景视图模型）、`presentation/`（动画/音效调度）、`protocol/`（生成的 DTO 与解码）；高频逐格状态放非响应式实例，不进 Zustand。
3. **类型漂移已存在**：Rust `BuildingDef.placement`、`RegionSave.runtime` 未镜像到 `web/src/domain/types.ts`。应改为生成类型 + 新鲜度门禁 + 契约 fixtures，而不是继续手抄。
4. **静态目录已改为构建期产物**：`aic data export` 生成 `web/public/data/` 下按类别拆分的 JSON，随静态资源托管，`/api/catalog` 已下线；类型同源（生成 `.d.ts`）仍待做。详见 [design/04-runtime-boundary.md](./design/04-runtime-boundary.md)。

---

## 七、问题清单

分级标准：P0 影响已有对外结果（存档往返、CLI 报告与仿真一致性）；P1 影响规则一致性与接口健壮性；P2 属工程改进。

### P0 存档往返与静默丢料

| 问题 | 证据 | 核对 |
| :--- | :--- | :--- |
| 储液/储气罐内容在恢复时被当固态丢弃 | 罐子编译为 `ProtocolStash`（`compiler/devices.rs:136`），恢复只放行 `ItemMatter::Solid`（`save/restore.rs:422`） | ✅ |
| 暗管运行期 8 个物槽、恢复期只有 4 个 | `tick/transfer.rs:393` 与 `save/restore.rs:477` 的 `try_add` 上限不一致 | ✅ |
| 暗管搬运先扣入口，出口塞不下也不回滚 | 出口只按数量判容量、不判“8 种流体已满”，`try_add` 失败被忽略且 `moved` 照加（`tick/begin.rs:102`） | ✅ |
| 机器/反应池产物写入失败仍移除通道并记产量 | `can_fit` 未覆盖 `max_output_slots`，`try_add` 返回值未检查（`tick/begin.rs:218`） | ✅ |
| 断电终止拍资源可重发 | 补给后判定终止，`tick` 不自增，续跑在同一拍再次补给（`tick/begin.rs:11`、`save/mod.rs:95`） | ✅ |
| 热能池被关闭后仍计入发电 | `current_power_generation` 只看 `channels.first()`，不查设备开关与运行态（`world.rs:500`） | ✅ |

> 内置毕业蓝图未使用储罐，前两条目前属潜在缺陷；但对“存档 → 存档可续跑”的承诺是实打实的风险。

### P1 规则一致性与接口健壮性

| 问题 | 证据 | 核对 |
| :--- | :--- | :--- |
| 环境维持绕过禁用列表与设备上限 | `compute_auxiliary_demands` 直接按发射器台数生成维持配方与需求（`planner/environment.rs:200`） | ✅ |
| 外层 32 次不收敛仍返回 `Ok` | `for _ in 0..MAX_OUTER_ITERS` 后无条件单遍求解并返回（`planner/resolver.rs:19,110`） | ✅ |
| 理论台数与整数 BOM 可不一致 | 每配方各自 `safe_ceil` 后按建筑相加，地区上限只标记不约束（`planner/report.rs:264,404`） | ✅ |
| 副产专属物品的显式覆写被短路 | 命中 `byproduct_only_items` 时直接记缺口，不再尝试候选链（`planner/resolver.rs:343`） | ✅ |
| 正小目标被静默跳过 | 实际阈值是 `demand <= 1e-9`；更该做的是最小速率校验，而不是把它当主要缺陷 | ✅（措辞已修正） |
| 蓝图旋转只转锚点，不转 `rot` 与占地 | `rotate_cw` 只改 `placement.pos`（`blueprint/model/geometry.rs:107`）；当前 CLI 的 `stamp` 只传 `rot = 0`，属未引爆隐患 | ✅ |
| 一个损坏地区会阻断整个初始化 | `/api/blueprints` 任一地区失败即 500（`server/routes/blueprints.rs:82`），前端 `Promise.all` 一起失败 | ✅（已用损坏副本复现） |
| 地区切换存在旧响应覆盖新选择的竞态 | `catalogStore.selectRegion` 无请求序号/取消 | ✅ |
| 旧校验响应的兼容分支先访问 `issues.length` | `BaseOverview.tsx:35` 在旧响应下会抛错而非退化 | ✅ |
| Rust 与前端类型漂移 | `placement` / `runtime` 等字段未镜像 | ✅ |
| SPA 回退与 API 404 语义混淆 | `ServeDir::not_found_service` 强制 404，未知 `/api/*` 返回 HTML 而非 JSON | ✅（新增，已实测） |
| CORS 全开 | 当前只读无碍，写接口落地前必须收紧 | ✅（新增） |

### P2 工程改进

- 存档与蓝图直接 `fs::write`，应改同目录临时文件 + 原子替换；存档 `version` 不校验、不迁移。
- 规划诊断顺序受 `HashMap` 迭代影响，输出前应排序（不影响物理调度）。
- `aic-planner/src/graph.rs` 约 1,409 行，按“依赖图 / 树分析 / 树构建”拆，不按行数机械拆。
- `Catalog` 线性查找、全量 tick 扫描等优化先 profile，再决定是否预编译索引。
- 仓库无 CI 工作流、无 `rust-toolchain.toml` 或 `rust-version`；建议 CI 直接复用 `just check`，补 frozen lockfile。
- 评审稿中的 24h 武陵 benchmark（3.709s / 46,600 ticks/s）在当前 HEAD 未复现：`target/release/aic-cli` 是旧二进制，蓝图格式已改，运行即报 `missing field buildings`。结论方向可信，引用前需在 Release 下重测。

---

## 八、测试补充方向

| 类别 | 建议 |
| :--- | :--- |
| 契约 | 接口 DTO 的 JSON fixtures、版本兼容、静态目录生成物新鲜度 |
| 守恒 | 满槽、多新产物、暗管满物槽、终止拍、任意切点续跑 |
| 时间 | 假时钟下的乱序/重复/丢帧/rev/epoch/暂停/倍速/seek |
| 身份 | `EntityId ↔ 编译下标`、删除后选择失效 |
| 会话 | 单步 N 次 = `advance(N)` = 批处理 N 拍；命令幂等；旧 rev 拒绝 |
| 渲染 | Playwright 真浏览器、WebGL context loss、固定 tick/DPR 视觉回归 |
| 性能 | 最大基地 + 峰值物流的 p95/p99、长任务、内存与字节率 |

---

## 九、实施顺序

1. **现在**：修 P0 存档往返与静默丢料，补对应回归；收口接口边界（逐地区错误隔离、SPA/JSON 404、CORS、目录缓存与 rev 雏形）。
2. **然后**：回到产品线——合成链 → 一级 Tab 与路由 → 计划页；计划 API 成本主要在 UI，`PlanRequest` / `PlanResult` 已可双向序列化。
3. **再后**：会话所有权、`EntityId`、帧/事件契约与第一条动画；方向已明确，等编辑与实时需求落地再启动，避免为不存在的需求先付成本。
4. **暂不做**：3D 视口、GPUI/Bevy/Godot 迁移、二进制帧、增量编译、多包拆分。

---

## 附录：外部框架结论

GPUI 是 GPU 加速的应用 UI 框架，不是游戏引擎；迁移它不会自动解决会话、身份、时间线、资产与存档问题。Bevy 更贴近“Rust 原生游戏优先”的产品路线，Godot 更适合内容驱动的完整 3D 游戏，两者都意味着表现层重写，不是性能补丁。当前没有证据表明需要迁移：先建立自己的性能基线（编译、tick、帧传输、绘制），优化现有传输与 Pixi 图层，再评估。
