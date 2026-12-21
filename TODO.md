# TODO — 活跃待办与路线图

> 本文件是项目唯一的活跃待办清单（当前 32 项），按性质分为三大类：**真正的 Bug**、**当前的考虑不周**（工程健壮性/契约/体验/架构债）与 **游戏内容与产品路线**，每类内部按主次排序。
>
> **维护约定**
> - 每条只保留问题本质、影响与验收标准，不重复堆砌同类审查条目，不写过程日记。
> - 完成并验证后直接从清单移除；代码改动按 `AGENTS.md` 执行 `just check`。
> - 测试保持少而精：只在数据守恒、协议、存档、竞态与容易算错的边界保留最小回归测试，不为文案、样式、布局、重构或常量堆砌测试。

---

## 一、真正的 Bug（明确出错、状态污染、界面故障）

### P0 · 核心正确性与数据安全（优先修复）

- [ ] **前端实时帧未校验 `region/zone` 与订阅代次，重连或切基地可写入错地区数据**
  - 问题：`gameStore.ts` 只检查 `session_id/layout_rev`，重连首帧或切换基地窗口期会把错地区库存、功率和设备详情写进当前视图，且 `selectView` 失败不回滚。
  - 验收：帧入站校验当前 `region/zone` 与订阅代次，丢弃旧代次帧并在 `selectView` 失败时回滚；保留 1 条错地区帧丢弃回归测试。

- [ ] **删除存档/快照未失效在途详情请求，迟到响应回写已删对象；全局 `actionBusy` 串扰**
  - 问题：`gameStore.ts` 删除存档或快照后未递增该资源的请求序号，也未清理 `saveDetailLoading/Errors`；所有写操作共用单个 `actionBusy`，并发动作会互相提前清零。
  - 验收：按资源维护请求代次/`AbortController`，删除或变更时失效在途请求；写操作改为作用域级 busy/error；保留 1 条迟到详情响应不回写的回归测试。

- [ ] **TS 路径展开对空点集与斜线静默截断，与 Rust `expand_path` 不一致**
  - 问题：`web/src/domain/layout/geometry.ts` 对空 `pts` 返回 `[]`、对斜向线段 `continue` 跳过，而 `aic-sim/src/factory/geometry.rs` 返回 `InvalidPath`，导致前端把非法蓝图画成缺一段的合法路径。
  - 验收：TS 几何解析显式返回错误并在预览/校验中呈现；保留 1 条斜线或空路径的 Rust/TS 对照测试。

### P1 · 局部逻辑与界面故障（影响明确、改动聚焦）

- [ ] **仿真报告零观测窗口误报欠压，且 1 拍断电舍成 0 秒漏报**
  - 问题：`aic-sim/src/metrics.rs` 在 `ticks == 0` 时分母取 `max(1)` 导致平均发电 0 而误报欠压；`blackout_secs = blackout_ticks / 2` 把单拍（0.5s）断电舍成 0 秒导致告警漏报。
  - 验收：零观测窗口跳过功率/断电诊断并标记未采样；断电判定基于 tick 数或保留 0.5s 精度；保留 `duration=0` 与 `blackout_ticks=1` 两个回归测试。

- [ ] **规划器建筑上限截断诊断失真，且未知 `disabled_recipes` 被静默忽略**
  - 问题：`resolver.rs` 多建筑触顶时后一个约束覆盖 `capped_building`，`report.rs` 固定宣称“已自动回退至下一顺位配方”即便无后续候选；`request.rs` 不校验 `disabled_recipes` 是否存在，拼写错误静默失效。
  - 验收：记录全部触顶建筑并区分“后续承接 / 后续仍受限 / 形成缺口”；校验 `disabled_recipes` 中全部工艺 ID，未知项报错。

- [ ] **多地区 `bp check`/`bp sim` 遇首个地区失败即中止**
  - 问题：`aic-cli/src/commands/blueprint/mod.rs` 循环遇到首个阻塞错误直接 `bail!`，导致后续地区结果完全不输出。
  - 验收：处理完所有地区并全部渲染后，再根据错误汇总返回非零退出码。

- [ ] **设置页数据状态读取与恢复反馈失真**
  - 问题：`SettingsPage` 获取状态失败时静默置 `null` 并显示“无内置蓝图”；恢复后忽略 `loadBlueprints(true)` 返回值，列表刷新失败仍报成功，且吞掉后端错误原因。
  - 验收：拆为 `loading/error/ready` 三态，加载完成前禁用恢复按钮；区分“已覆盖但重载失败”，透出后端具体错误信息。

- [ ] **仓库弹窗编辑数量按 Esc 关闭整个弹窗，右上角 X 关闭残留旧草稿**
  - 问题：Radix Dialog 在捕获阶段拦截 Esc，早于输入框冒泡处理；右上角关闭未走统一清理逻辑，重开弹窗会带回旧 `editingItem` 与 `draftValue`。
  - 验收：抽出唯一 `closeWarehouse()` 清理编辑态；`Dialog.Content.onEscapeKeyDown` 在编辑态优先仅取消本次编辑。

- [ ] **断线期间通道进度继续按本地 rAF 推进至虚假 100% / 0 秒**
  - 问题：`ChannelProgressRow` 未绑定 WebSocket 连接状态与帧龄，断线或接管期间旧帧继续用 `performance.now()` 推进，重连后再跳回。
  - 验收：仅在 `connected` 且帧未过期时插值，断线冻结进度并提示“同步中断/数据陈旧”。

- [ ] **`PlanSidebar` 目标产速无法退格清空，且 `formatTicks` 在 119.6s 显示“1 分 60 秒”**
  - 问题：受控 number input 对空字符串直接 `return`，无法清空重输；`formatTicks` 先拆分钟再四舍五入余秒。
  - 验收：改用字符串草稿并在 blur/Enter 校验范围与非法输入；`formatTicks` 先对总秒数取整再拆分钟与秒（保留 60 / 119.6 边界测试）。

- [ ] **`PageHeader` 左区不可收缩挤出右侧按钮，图层按钮 Tooltip 与 Popover 冲突**
  - 问题：`PageHeader` 左侧 `shrink-0` 导致长蓝图名/多标签在 1024/1280 宽下把操作区挤出视口；`LayerVisibilityPopover` 同按钮叠用 Tooltip 和 Popover，高 z-index 的 Tooltip 会盖住已打开的弹层。
  - 验收：`PageHeader` 左区改 `min-w-0 flex-1` 并截断；Popover 打开时禁用或移除该按钮 Tooltip。

---

## 二、当前的考虑不周（工程健壮性、契约与架构债）

### P1 · 运维兜底、跨端契约与运行时健壮性

- [ ] **前端异常分级兜底、持久化日志与桌面 CSP**
  - 缺口：当前仅最外层单个 `ErrorBoundary` 且只打 `console.error`，桌面端事后取不到前端崩溃栈与上下文；重试只清 `error` 对确定性报错无效；兜底文案固定称“游戏仍在后台运行”；`desktop/tauri.conf.json` 的 `csp` 为 `null`。
  - 验收：增加经服务端/桌面落盘的限频前端错误日志桥；按路由页、弹窗、画布分级设边界并支持重挂子树/重载；根据会话态显示准确兜底文案；配置可用 CSP 并打包验证。

- [ ] **`StepTicks` 同步阻塞 actor、前端超时失配与无界消息队列背压**
  - 缺口：`runtime.rs` 在 Tokio 任务里同步跑最多 1200 拍，与前端 8s ack 超时失配；命令通道与 WS 下行通道无界，慢客户端会无限堆积帧；`aic-server` 与 `desktop` 存在重复日志初始化代码。
  - 验收：保持单所有者串行语义，将重计算移至阻塞池或分片让出；WS 下行改有界队列并明确慢客户端断开重连/合并最新帧策略；抽轻量共享 `init_logging` 模块。

- [ ] **桌面 sidecar 端口绑定竞态（TOCTOU）与异常退出跨平台回收**
  - 缺口：`desktop/src/main.rs` 先绑后放探测端口且仅凭 TCP 可连接判就绪，可能误连其他进程；Windows/Linux 异常退出缺少孤儿 sidecar 回收加固。
  - 验收：`aic-server` 支持 `--port 0` 自绑定并经受控通道上报真实监听地址与校验令牌，删除先绑后放；补齐 Windows Job Object / Linux 父进程退出回收并手工验证。

- [ ] **厘清 `net_warehouse_per_min` 指标口径（待对齐命名与公式）**
  - 缺口：`aic-sim/src/metrics.rs` 中 `warehouse_in - warehouse_out + mined + rebuilding` 把未入仓的重建交付混进仓库净流，无法与 `stock_delta` 对账。
  - 验收：与作者确认拆分为“真实总仓净变化（可对账 `stock_delta`）”和“净交付/净产出”两个口径，或改名写清公式，并同步 CLI、前端与现有断言。

- [ ] **Rust→TS 协议类型自动生成与跨端模型收口**
  - 缺口：`web/src/domain/model/{catalog,game,plan}.ts` 纯手工镜像且存在字段缺漏（如规划请求高级选项）与 `as unknown as` 断言；规划器环境/阵列缺口仅拼在中文 `warnings` 中无结构化字段；`WarehouseBusSpec` 是少数 PascalCase JSON 枚举迫使前端特判。
  - 验收：在 `PlanResult` 暴露结构化环境/阵列缺口；统一 `WarehouseBusSpec` 为 `snake_case`；引入 `ts-rs` 等自动生成协议/报告类型并纳入 `just check`，移除 `as unknown as` 断言。

- [ ] **前端管道层归属统一改按 `HeightRange` 判定**
  - 缺口：`web/src/domain/layout/geometry.ts` 与图层绘制仍按 `role.logistics.channel === 'pipe'` 特判管道层，当前仅因 3–3 高度恰巧只有两个 `pipe_*` 建筑而巧合一致。
  - 验收：占位归属与绘制分层统一由建筑 `height_range` 相对管道高度推导，仅路径本体按通道区分；保留 1 条分层对照测试。

- [ ] **实时传输心跳看门狗、存档改名推送与连接/接管契约对齐**
  - 缺口：协议定义了 `ping/pong` 但前端从未发心跳，半开连接会长期显示 `connected`；活跃存档改名不广播给当前 WS 连接，依赖前端本地补丁；代码与文档在 `connected/open`、`4001/superseded` 与 `supports_formations` 命名上未统一。
  - 验收：定时发送应用层 `ping` 并对无响应超时主动重连（带随机抖动）；活跃存档改名推送权威事件或刷新快照并删前端本地补丁；统一连接状态与接管契约并保留 1 条心跳超时重连测试。

- [ ] **前端全局用户行为 E2E 测试（Playwright + 真实 `aic-server`）**
  - 缺口：当前 `web/tests/` 仅在 Node 环境覆盖纯算法与状态机，缺少真实浏览器下的路由、Radix 弹窗/快捷键、ReactFlow 合成树、PixiJS WebGL 画布及真实 Rust↔TS 协议端到端验证。
  - 验收：`aic-server` 支持打印/上报 `--port 0` 真实监听地址并处理 Unix `SIGTERM`；新增独立 `just e2e` 入口，为每个测试隔离临时 `--data-dir` 启动真实 `aic-server` 托管 `web/dist`；用 Playwright 编写 6–7 条核心用户旅程剧本（首启建档与实时运行、局内交互与仓库/报表/实体弹窗栈、菜单自动暂停与双窗口 4001 接管、存档时间线 CRUD、蓝图库与预览、产线规划与合成树、设置持久化与内置数据恢复），全局断言零 `pageerror`/`console.error` 与无 `VIEWPORT FAULT`，常规控件优先语义定位，仅对画布与无语义读数补少量稳定钩子；保持 Vitest 仅测纯算法/竞态、不引入 jsdom 组件单测。

- [ ] **存档接口边界、裁剪失败可观测性与历史不变量校验**
  - 缺口：`CreateSaveParams` 混杂目录路径与流程开关并静默接受 `load=false, paused=true`；`prune_auto_snapshots` 吞掉删除失败无日志；`history.rs` 对篡改的容量/计数/相位用 `% 120` 静默修正；直接运行 `pnpm dev/build` 不触发/提示 `catalog` 同步。
  - 验收：拆分或校验 `CreateSaveParams` 非法组合；裁剪失败逐条 `warn!` 并暴露部分失败语义；历史快照解码严格校验结构不变量；给直接 `pnpm` 入口补齐目录同步检查或清晰提示。

### P2 · 可访问性与状态体验

- [ ] **可访问性补齐：对比度 AA、Tabs ARIA 与表单/通知/颜色语义**
  - 缺口：多处 placeholder 与红色错误条对比度低于 WCAG AA 4.5:1；`PlanPage`/`GalleryPage` 的 Radix Tabs 缺少 `Tabs.Content`，`GameDeviceSidebar` 手写半套 ARIA；动态通知缺少 `role=status/alert`，多处搜索/命名输入缺 `aria-label`，损坏状态仅靠红点颜色。
  - 验收：调深 placeholder 与 destructive 文本色达 4.5:1；补齐完整 `Tabs.Content` 或复用 `ui/Tabs`；为通知、输入、损坏态补齐语义角色、标签与文本/图标。

- [ ] **统一等待/加载/规划求解中状态反馈与中文文案层级**
  - 缺口：`App.tsx` 的 `LOADING...`、`PlanPage` 的 `SOLVING...` 等纯英文加载态与其余中文界面割裂；规划重新求解时仅给旧结果加 `opacity-60`，未标注“更新中/旧结果”且未防止叠加请求。
  - 验收：加载/求解态改带对象的中文提示并设 `role=status` / `aria-busy`，明确旧结果状态并避免连续请求覆盖（`usePlanSolve` 保留 1 条旧响应不覆盖测试）。

### P2 · 架构拆分、测试确定性与文档债（按需顺手还，编辑期前置优先）

- [ ] **编辑期前置地基：引入稳定 `EntityId`、拆分 `runtime.rs` 并建立 `editor/`**
  - 范围：为建筑/路径/节点建立跨编辑、恢复、检视、观测统一的 `EntityId`；将约 1500 行的 `aic-game/src/runtime.rs` 按门面/命令/存档/会话拆分，并建立 `editor/`（`EditTransaction` / `UndoStack` / 热改与拓扑重编两档）。

- [ ] **前端核心模块拆分与画布资源生命周期加固**
  - 范围：拆 `gameStore.ts` 为 `gameSessionStore` / `savesStore` / `viewportStore`；拆 `GameDeviceRuntimePanel.tsx` 并与蓝图详情共享骨架；加固 `TopDownViewport.tsx`（去掉 `host.innerHTML`、init 失败与卸载完整销毁含 `simItemsLayer`、抽出 controller）；拆分 `simItemsLayer.ts`（独立状态灯、避免 2Hz 全量重画 Graphics、统一单次图标解码与流体配色数据源）；收口 `SavesPage`/`BlueprintLibraryPage`、返回来源 `location.state` 及目录反向 import（清理下层反向依赖 `app/` 与跨页直接 import）。

- [ ] **后端大文件拆分、模块解耦与重复规则收口**
  - 范围：按职责拆分 `aic-planner/src/graph.rs`、`aic-sim/src/save/restore.rs`、`aic-sim/src/factory/validate.rs`；收口校验/构造/搬运/恢复四处的设备接收与容量规则；抽离环境与阵列发射器公共选型流程（保留领域类型独立）；消除 `aic-sim` 内部 `world ↔ tick/save`、`compiler ↔ factory` 双向引用，拆 `history/schema` 与 `history/tracker`，收拢阵列静态容量计算 API 与 CLI 重复数值格式化，消除 `FormationKind` 双份字段及 `aic-sim` dev-dependency 反向依赖 `aic-blueprint`。

- [ ] **测试确定性与去脆弱化**
  - 范围：消除 `aic-game/tests/runtime.rs` 真实 `sleep` 排序与轮询，给 `aic-server` 原始 WS 测试加超时，测试临时目录改用 `tempfile::TempDir` RAII；清理恒真断言、硬编码目录数量/真实配方 ID 的脆弱测试与重复 `FakeSocket`；补齐 3 种 `FullWarehousePolicy` / 反应池清槽临界边界与核心静态数据不变量测试；评估常规测试与慢毕业仿真的分层执行。

- [ ] **全仓文档与陈旧注释收口**
  - 范围：按当前代码统一 `docs/design/{02-data,03-planner,04-blueprint,05-simulation,06-session,08-server,09-frontend,12-cli}.md` 与 `docs/game/{00-overview,05-logistics}.md`、子目录 README（修复旧帧字段/旧 WS 架构/旧激活倒计时描述/失效锚点/安装与零分配说明），收敛自动存档等重复事实源；清理源码中残留的旧术语（“投影域”“双层空间碰撞”“权威保存版本”等）与过程式口号措辞。

---

## 三、游戏内容与产品路线（未开发功能）

### 主线 · 实时操控与建造编辑

- [ ] **Phase 2（后半）· 设备运行态实时控制**
  - 内容：接入启停开关、切换运行模式、选品/出货配置、限流与定量通行、阵列相位配置、手动从共享总仓塞料/取料；通过 `EditTransaction`/热改路径替换当前只读假控件。

- [ ] **Phase 3 · 单件建造、物流拖拽铺设与协议核心保护**
  - 内容：底部横向设备与物流快捷栏；放置模式（`R` 旋转、幽灵预览、连续放置）；传送带/管道正交拖拽铺设（`R` 切换弯折方向）、自动分流/汇流/跨桥与基础撤销/重做；协议核心仅允许移动与旋转、不可删除，每座基地始终恰好保留一台。

- [ ] **Phase 5 · 批量选择与游戏内蓝图联动**
  - 内容：`X` 划选进入批量选择态，长按已选组整体移动、`R` 旋转、`C/V` 复制粘贴、`D` 删除（保护协议核心）；支持游戏内框选生成用户蓝图与放置已有蓝图，蓝图保持局部坐标、刚体变换放在编辑层。

### 次线 · 视觉表现与远期玩法

- [ ] **Phase 6 · 表现与画质补完**
  - 内容：设备状态微动效；补全 2D 俯视建筑核心机芯矢量并提升产物角标清晰度。

- [ ] **远期玩法扩展**
  - 内容：将水蒸气湿润环境与息壤气环境接入农田生长条件；待自然地图绘制能力落地后，补建武陵外围资源带与自然资源点。
