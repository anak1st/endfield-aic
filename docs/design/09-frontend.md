# 前端结构、页面与本地流程

`web/` 是 React 19 + TypeScript + Vite 的单页应用，使用 Zustand 存状态、PixiJS 画实时/蓝图底图、React Flow 展示依赖树、Radix 负责可访问弹窗/下拉、Tailwind 负责样式。前端只通过本机 HTTP 与 WebSocket 同 `aic-server` 交互，不直接读 Rust 数据或文件。

非列表滚动的静态页面保持稳定的页面骨架和视觉节奏。加载、错误、空状态优先替换原有内容槽位，不额外增加页面高度；需要替换内容时沿用原有容器的尺寸、内边距与对齐方式，避免状态切换让主操作区跳动。

## 目录分层与依赖方向

前端按职责分层，层内再按业务概念分组。依赖方向保持单向：`app` 组合 `pages` 和 `features`，页面与业务组件读取 `store`，状态仓库调用 `services`，`services` 与 `engine` 依赖 `domain`；`domain` 只包含类型与纯计算，不依赖 React、Zustand、网络或浏览器存储。

- `web/src/main.tsx` 是唯一入口脚本，只负责创建根节点、挂载路由与全局样式；React 根组件 `App` 放在 `app/`。
- `app/` 放路由、应用外壳、全局菜单、返回逻辑与错误边界；`pages/` 放路由页面，`features/` 放跨页面复用的业务组件，`ui/` 放不含业务状态的通用控件、样式与层级常量。
- `domain/model/` 放静态数据、会话与规划类型；`domain/catalog/` 放生成数据的加载与索引；`domain/layout/` 放几何、拓扑、图层与路径运动；`domain/production/` 放配方、阵列与合成树规则；`domain/game/` 放存档列表等运行态纯逻辑；`domain/view/` 放只依赖领域数据的展示派生。
- `services/http/` 按蓝图、规划、存档、会话和系统拆分接口，共用 `client.ts` 的请求与错误处理；`services/gameTransport.ts` 封装 WebSocket 连接。
- `store/` 放 Zustand 状态仓库与实时帧缓冲区 `simBuffer.ts`；状态仓库统一使用 `xxxStore.ts` 命名。`engine/` 放 Pixi 渲染层，`generated/` 只存放构建期生成的静态 JSON。
- 普通模块使用 `lowerCamelCase.ts`，React 组件使用 `PascalCase.tsx`，hook 使用 `useXxx.ts`。类型按所属业务域命名，不再使用笼统的 `types.ts` 或单文件 `api.ts`。

---

## 一、入口、路由与壳层

- 入口 `web/src/main.tsx`：`BrowserRouter` 包 `ErrorBoundary` 和 `app/App.tsx`。
- 路由表 `web/src/app/App.tsx`，主舞台同步加载，其余页面懒加载：

| 路径 | 页面 |
| :--- | :--- |
| `/` | `GameStartScreen`：独立首页/开始界面，不随会话状态切换内容 |
| `/game` | `GamePage`：已加载会话的实时基地舞台；无会话时回首页 |
| `/menu` | `MainMenuPage`：ESC 主菜单独立页面，承载原有主菜单磁贴与存档/退出操作 |
| `/saves` | `SavesPage`：多存档列表、时间线、重命名/保存/加载/删除 |
| `/blueprints` | `BlueprintLibraryPage`：内置 + 用户蓝图筛选与摘要 |
| `/blueprints/:source/:id` | `BlueprintPreviewPage`：单张蓝图 2D 只读预览、校验与来源信息 |
| `/gallery` | `GalleryPage`：建筑/物品/配方图鉴与详情侧栏 |
| `/plan` | `PlanPage`：配方分析工作台（目标输入、四张表与依赖树） |
| `/settings` | `SettingsPage`：画面帧率、蓝图数据恢复与数据概况 |

`web/src/app/Shell.tsx` 是整个 SPA 的壳：无全局顶栏，承载 `Outlet` 与全局 `EntityDialog`，负责全站键盘/Esc 规则、覆盖层层级以及离开/返回游戏主舞台的自动暂停与恢复。主菜单已改为 `/menu` 路由页面，不再是常驻 Dialog 浮层。**Shell 挂载后会一直维持一条实时 WebSocket 连接并加载存档摘要**，切换功能页不重复握手；卸载时断开。

页面返回用 React Router 导航；`usePageBack` 依据 `entryOrigin`（`home` / `menu` / `game`）与是否有活跃会话选择首页、主菜单或游戏，不存在的会话页返回首页。从首页调用 `enterFromHome()` 进入功能页并返回首页；从主菜单磁贴进入的页面返回 `/menu`；从游戏舞台左侧入口进入的页面返回 `/game`。

离开 `/game`（进入 `/menu`、蓝图、图鉴、配方分析、设置、存档页等）时，`Shell` 在当前会话未暂停的情况下发送暂停并把该 `session_id` 记为「自动暂停」；回到 `/game` 后只恢复由它暂停的会话。若离开前本来就手动暂停，则回来后仍保持暂停。游戏主舞台上打开的仓库、报表、实体详情等 Dialog 不改路由，不触发暂停。`gameStore.sessionReady` 标记首次 `snapshot` 或 `idle` 是否到达：直接刷新 `/game` 时先显示连接占位，收到快照后显示游戏，收到 `idle` 后回 `/`，不会先闪出开始界面。

---

## 二、静态数据与几何

- `web/src/generated/{items,buildings,recipes,priorities,regions,transport}.json` 由 `just catalog` 从 `aic-data` 生成，供 `domain/catalog/data.ts` 构建 `BUILDING_MAP`、`REGION_MAP`、`RECIPE_INDEX` 等查询索引；生成目录不入库，前端检查和构建前由 just 任务重新生成。
- `domain/layout/geometry.ts` 的 `resolveBaseLayout(baseDef, factory)` 把 `BaseFactory` 的实体坐标、旋转、路径段、端口、暗管展开为 2D 画布用的 `ResolvedBaseLayout`。
- `domain/layout/topology.ts` 的 `buildStaticTopology(layout)` 推导端口/路径的静态连通，用于画布悬停链路高亮与点击；合法性仍以服务端 `ValidationReport` 为准。
- `domain/model/catalog.ts`、`domain/model/game.ts`、`domain/model/plan.ts` 分别定义静态游戏数据、会话存档与规划接口类型；`domain/model/entity.ts` 定义跨页面实体引用。HTTP 接口按业务域放在 `services/http/`，WebSocket 传输在 `services/gameTransport.ts`。
- `domain/layout/layers.ts` 定义画布图层默认可见性与预设；`domain/view/palette.ts` 提供视觉色值；`store/simBuffer.ts` 保存实时帧的逐拍在途数据，避免每拍全量进入 React 状态。

修改 `aic-data` 后必须通过 `just catalog` 重新导出；前端页面不应手写与导出重复的数值常量。

---

## 三、Zustand 状态仓库

| 仓库 | 职责 | 关键状态 |
| :--- | :--- | :--- |
| `gameStore.ts` | 实时会话骨架、帧标量、存档列表/详情与全部存档动作 | `session: SessionSnapshot?`、`sessionReady`、`viewRegion`、`viewZone`、`layout`、`topology`、`validation`、`tick/worldSecs/paused/speed`、`warehouse`、`favoriteItems`、`saves`、`saveDetails`、`actionBusy`、`actionError`、`appExited` |
| `blueprintStore.ts` | 蓝图摘要列表、单图详情缓存、当前蓝图 2D 布局与拓扑 | `entries`、`detailCache`、`active*`、`layout/topology` |
| `blueprintViewStore.ts` | 蓝图画布视图设置 | `layers`、`selection`、`traceEnabled`、`viewRotation`、`cameraCommand` |
| `entityNavStore.ts` | 全局实体弹窗的历史栈 | `stack`、`push/back/close` |
| `galleryStore.ts` | 图鉴筛选与选中项 | 类别/搜索/选中 |
| `planStore.ts` | 规划请求与最近结果 | 目标/地区/参数/`PlanResult` |
| `overlayStore.ts` | 跨页面来源与返回目标判定 | `entryOrigin`（`home` / `menu` / `game`） |
| `displayPrefsStore.ts` | 画面帧率等后端持久化设置 | `renderFps`、`loaded`、`saving`、`error` |

### gameStore 的权威状态

- `session` 保存 `SessionSnapshot`：`session_id`、存档身份、`paused/speed/tick/world_secs`、全部地区静态布局与校验，以及当前存档的 `favorite_items`。`sessionReady` 在首次收到 `snapshot` 或 `idle` 后置真，用于区分刷新时的尚未同步与真正的空会话。
- 每次 `frame` 消息先核对当前 `session_id` 与 `layout_rev`，不匹配的迟到帧直接丢弃；匹配时只把低频标量（`tick`、`worldSecs`、`paused`、`speed`、`power*`、`warehouse`、`inTransitCount`）写入 store；在途格槽/设备状态/阵列帧明细写入全局 `simFrameBuffer`，由 Pixi 渲染层按帧读取，防止每拍 React 重渲染。
- `snapshot` 消息到来时清空旧帧缓冲并调用 `applySnapshot(snapshot, true)`：重置 `session`、`viewRegion` 为 `default_region`、`viewZone` 为该地区默认基地、重新计算布局/拓扑/校验并发送 `subscribe`。
- `idle` 消息清空会话、视角、布局、仓库与收藏；`auto_saved` 在仍是同一存档时显示提示并刷新存档列表/详情，不更新任何版本号；`ack` 交给 `GameSessionTransport` 按 `req_id` 匹配调用方的 Promise。
- 报表星标调用 `setFavoriteItem(item, favorite)`，经 WS 发送 `set_favorite_item`；服务端修改当前活跃会话并在回执后推送 `favorite_items { items }`，store 用该消息覆盖 `favoriteItems`。收藏属于当前存档并随每次快照写入顶层 `favorite_items`，读档/回档时按快照恢复，新存档初始为空。
- 对于切档/旧会话回执，`saveCurrent` 会用响应 `session_id` 与当前 `session.session_id` 比对，不匹配就不回写。

---

## 四、传输客户端（`GameSessionTransport`）

- `connect()` 按当前页面 URL 构造同源 WS；保存连接代次并自动重连（退避）；主动断开或 `appExited` 不重连。
- 发送普通命令时自动加 `req_id`（`req-<n>`），`ack` 由 `resolveAck(req_id, ok, error)` 完成 Promise；8 秒超时。
- 收到关闭码 `4001` 或 reason `superseded` 时进入 `superseded` 状态并**停止自动重连**，保留「重新接管」入口；状态通过 `useGameStore.wsStatus` 显示在 HUD/外壳。
- 连接状态 `connecting/open/reconnecting/superseded/idle` 驱动顶部提示与开始界面可用性。
- `connect()` 在 `Shell` 挂载时调用；`disconnect()` 在卸载或退出桌面时调用。

---

## 五、主要交互流程

### 1. 应用进入与游戏开始

1. `Shell` 挂载 → `useGameStore.connect()` + `refreshSaves()`（GET `/api/saves`）。
2. `/` 始终渲染独立的 `GameStartScreen`：「继续游戏」始终占位，有最近有效存档时可点击，读取中或没有存档时置灰禁用并显示原因；「开始新游戏」打开 `NewGameDialog`。即使服务端仍保留上一局的活跃会话，刷新 `/` 也不会自动跳进游戏；会话同步后首页上的活跃会话会自动暂停。
3. `NewGameDialog` 收集存档名以及两个地区各自的开局方式（`blueprint` / `blank`），提交 `createAndOpenSave`：
   - POST `/api/saves`（`load: true`，同时带 `region_seeds`、`paused:false`）。
   - 后端建初始快照、加载会话并返回 `SessionSnapshot`。
   - 前端 `applySnapshot` 设会话，WS 将收到 `snapshot`+`frame`；成功后导航到 `/game` 进入画布模式。
4. 继续最近存档调用 `openSave(saveId)`：POST `/api/session/load { save_id }`，以返回的 `SessionSnapshot` 更新 store，成功后导航到 `/game`。
5. 刷新 `/game` 时 `sessionReady=false` 先显示连接占位、不渲染开始界面；收到 `snapshot` 后进入游戏，若服务端返回 `idle` 则替换跳转 `/`。从 `/game` 离开到任何其他路由（包括 ESC 主菜单 `/menu`、蓝图、存档页等）会自动暂停；回 `/game` 只恢复由这次离开触发的暂停。手动暂停后离开再回来仍保持暂停，仓库/报表/物品等不改路由的浮层不会触发暂停。

### 2. 游戏主舞台

- `TopDownViewport` 以 `liveSim` 打开，读取 store 中的 `layout/topology` 与 `simFrameBuffer` 绘制在途物品（按格槽冷却连续插值）、设备状态灯、供电/气体/阵列区范围、总仓等。设置页的“画面”可把画面帧率上限调为 30 / 60 / 90 / 120 FPS；该偏好通过后端配置接口保存在 `<data_dir>/config.json` 的 `render_fps`，不进入存档。
- 顶部 HUD：左侧为 ESC 菜单与地区-基地切换（发送 `subscribe`），电网功率与断电状态居中，右侧为暂停/继续、倍速 1×/2×/4× 与单步（`step` 默认 1 拍）。底部 HUD：左侧图层切换与归位，中间为可展开的底部设备栏占位（收起态为底部居中入口，展开后收起按钮并入设备列表上方标题行）；右侧连接异常时显示“连接中 / 重连中 / 已被接管”状态 tag，连接正常时显示当前悬浮设备的图标与名称。
- 局内快捷入口竖排在左侧居中：仓库（`WarehouseDialog` 修改当前地区共享总仓，`adjust_warehouse`）、生产报表（`ProductionReportDialog`）、蓝图库。存档页仍从主菜单进入。
- 设备侧栏：单击画布任意对象（建筑、传送带段、高架管道段或 5×5 阵列虚拟设备）选中并展开悬浮在右侧的 `SidePanel`（复用蓝图侧栏宽度断点，不改变画布尺寸与相机位置），采用三段式——顶栏与 `PageHeader` 同高，左侧为“播放控制”文字，右侧播放控制保持原主舞台右上的相同位置；设备身份（关闭按钮位于设备名右侧）与页签，建筑为“运行 / 设备”，路径为“运行 / 路径”。
  - “运行”页签读取后端随帧下发的 `inspected: DeviceRuntimeDetail`：设备启用开关、当前配置（仅在有可配置项时显示；选项较少的用只读分段按钮组，其余用只读下拉框；开关项用只读开关；数值项用统一宽度的输入框，数字与文字输入统一左对齐，单位嵌在输入框右侧，清空输入后用 `undefined` 表示未启用；限速通行与定量通行仅在准入口已选择过滤物品时显示，且管道准入口不显示定量通行；外部供料仅在暗管出口或已选品且贴边、输入口朝外且输出口朝内的准入口上显示；当前仅在控件内编辑，尚未接入会话写回）、运行通道（配方名、输入与产出、按视觉拍插值的进度条与剩余时间、输出阻塞；后端下发 `halt` 最近通道时标注精确停滞原因且不插值；单通道保留当前/最近一条，反应池按配方去重并有界 LRU，阵列按可转化输入去重，清除规则由后端维护）、激活配方（气体环境维持配方按输入/环境展示，明晦炉维持按输入/阵列展示，机器激活供料按输入展示），以及输入/输出或共享缓存（按设备角色区分，正方形缓存槽右下角标数量，物品可点击进入图鉴）。8 类 1×1 物流功能件使用同一 `DeviceRuntimeDetail` 的 `detail_kind = "logistics"` 分支，逐通道只放一个固定高度的物品槽：数量角标 `×0` / `×1` 只由物品槽图形显示一次，不再重复写物品名、状态或数量文字。分流器、汇流器、桥接器的空槽只显示空槽；物品准入口为空时在槽里回退显示静态配置的准入物品并标 `×0`，有当前物品时显示当前物品 `×1`。功能件不展示单格容量、冷却拍数、限流窗口配额或“本次累计放行”；只有配置了定量通行的物品准入口额外显示一行持久化的“定量通行累计 已放行 / 上限”。所有状态切换都复用同一固定高度槽位，避免详情帧到达时卡片高度跳动。路径的“运行”页签统计当前路径格上的在途物品与总容量（每格 1 件），显示占用进度、当前件数与总容量。
  - 气体环境状态在运行页签顶部以独立卡片展示，标签只显示稳定环境 / 酸性环境 / 湿润环境 / 息壤环境及满足状态，不显示 `units`、发射器或阵列。气体散布机与明晦炉 / 分影明晦炉的激活维持通道显示在“运行通道”中，配方名可点击打开配方详情；明晦炉通道的标签为“阵列”。
  - 激活速度按 `activation_speed_per_min` 显示为当前 `6/min`、`12/min` 等 6 的倍数（最近 10s 统计），不显示 60s 平均的 21。配置速度仍按管道上限 120/min、限流器 6~60/min 步进 6、激活槽 6~30/min 步进 6 展示。
  - 阵列虚拟设备：画布与蓝图检视均以 5×5 阵列区命中并高亮，不按 1×1 建筑处理；与传送带同格时进入同格候选弹窗。侧栏显示阵列身份、5×5 占地、理论相位 / 理论层数与实际相位 / 实际层数（用 `实际层数/理论层数` 的数字，如 `4/4`，不写“理论等级 / 实际等级”文字）；阵列区始终显示，不因炉子关闭而隐藏。运行时按阵列区内物品把当前执行的转化配方显示为带读秒的运行通道，相位或层数变化后按实际使用；设备页签与蓝图检视使用统一的候选配方卡片和规格布局。阵列不是 `DeviceRuntimeDetail`，不显示启停开关或缓存槽。
  - “设备”页签复用蓝图检视的静态详情（规格、候选配方、物理端口与上下游链路）；“路径”页签复用路径几何与对接信息。
  - 选中建筑时发送带 `inspect: [x, y]` 的 `subscribe`，选中路径或关闭侧栏时清空；重连快照会恢复当前检视。`gameStore` 保存 `inspectPos` 与显式检视状态 `inspection: idle / loading / ready / unsupported / error`，按坐标与 `kind` 校验防止旧帧串入；服务端确认订阅后的首帧没有详情即进入 `unsupported`，等待详情超过 5 秒或订阅失败/断开进入 `error`，两种终态均可同坐标重新订阅重试，不再把 `null` 一律渲染成加载中。
  - 侧栏展开时主舞台不重排，主舞台右上的播放控制消失并移入侧栏顶栏，右下角悬停设备或连接状态 tag 不再显示（被悬浮侧栏覆盖）。
- 同格多对象：一个格子同时命中高架层与地面层多个可见对象时，不直接按优先级单选，而是弹出 `SelectionPickerDialog` 列出对象（图标、名称、ID、所属层）供选择；蓝图预览与游戏主舞台共用该弹窗。
- 图层弹层：普通图层开关、“默认 / 供电”预设、管道专注与“链路高亮”开关（原蓝图设备 / 路径侧栏里的链路按钮移到这里）；环境层拆为“环境气体”和“阵列区”两个独立开关。管道、环境气体与阵列区只在对应能力存在的地区/蓝图预览显示（四号谷地三者都没有，所以整项隐藏，不显示禁用灰态）。切换地区时重置为该地区的默认预设（支持时默认开启管道、环境气体与阵列区）；开启管道专注会保证管道层可见，关闭管道层会同时退出管道专注，因此专注模式不会在没有管道层时悬空。「高架管道与暗管」图层同时控制高架管道、管道功能件和暗管端点及其配对弧线；关闭时暗管端点不再绘制，也不参与点击、悬停或候选列表命中，开启地面层不会单独露出暗管。游戏主舞台默认开启链路高亮：选中设备时在画布上同时标出其上下游链路，可在图层弹层中关闭；蓝图页同样从图层弹层切换。
- 环境气体与阵列区图层默认开启；画布按格判定阵列区叠层，明为亮黄、晦为近黑暖灰棕、衡（明晦重叠）为深蓝绿，三态填充与描边透明度一致。只看供电预设会关闭环境气体与阵列区。
- 右侧检视/设备侧栏宽度统一取自 `--layout-inspector`，四档为 `300 / 320 / 360 / 400px`（基础 / ≥1440 / ≥1680 / ≥1920），蓝图页与游戏悬浮侧栏共用。
- 当前已实现 Phase 1 的观察与仓库/播放控制，以及设备侧栏的实时运行态与静态详情；底部设备栏仍是占位，设备运行态控制、建造、批量操作等是 TODO 中后续阶段，不在当前交互内。
- 局内提示：`notice` 三秒后自动清除；`actionError` 常驻直到用户主动清除或新动作重设。

### 3. 生产报表 `ProductionReportDialog`

- 全宽大表格不拆左右栏，一行对应一个物品；列从左到右固定为收藏星标、物品、历史曲线、现状、理论。每行第一个单元格是收藏按钮，点击即切换收藏（不弹确认）。收藏项排在表格最前，收藏项之间与其余物品都保持 `ItemId::ALL` 的默认目录顺序，不按数量排序。只列出当前查看地区有实际、理论或历史流量的物品；顶部用搜索框按中文名或 `snake_case` ID 筛选，用种类按钮按全部 / 自然资源 / 工业产物 / 可用道具 / 功能道具筛选，并用一组全局范围按钮统一切换整张表的 `60m / 24h / 7d`；不提供“只看收藏”筛选。
- `GET /api/session/report?region=` 每秒轮询，切档、切地区或关闭面板时中止旧请求并核对 `session_id`/`region`，避免旧响应串入；加载、错误与空历史替换主体内容槽位，不改变弹窗高度。
- 每行历史曲线来自同地区 `RegionHistory` 的 1 分钟 / 1 小时 / 12 小时桶并折算为每分钟件数；生产与消耗叠在同一数值坐标系中，从零线向上按本行峰值缩放。蓝色实心面积表示生产、黄色实心面积表示消耗；消耗高于生产时，差值区域和该段消耗折线改用橙色实心覆盖。三种填充各带细纹理，不使用渐变或数据点圆点；表格不写末点关系、副标题或图例。横轴按当前序列首尾桶的 `end_tick` 铺满整行、零线只画在数据范围内，不读取会话实时 `tick`，新桶结算前曲线保持静止。
- 现状与理论两列只显示加粗的两行速率数字（上为深蓝的生产、下为深黄的消耗，单位件/分钟；消耗大于生产时该消耗数字改用深橙），不再画柱状条；现状取最近完整 1 分钟的实际账本，理论取设备近期配方缓存、外部供源、资源配额、重建终端固定配额与阵列已记录转化通道的满载折算（未关闭设备按当前/最近配方，反应池按有界最近集合；阵列按静态理论相位/阶数与区内实际带格数计算，不读取带格当前物品，同一阵列区的多个缓存通道各自显示单项共享上限、不可相加，表头悬停提示该口径）。理论产耗独立，消耗高于生产用于提示原料缺口，不做截断。
- 收藏通过 WS `set_favorite_item` 修改当前活跃会话，服务端推送 `favorite_items` 更新界面；收藏字段随当前存档快照保存和恢复，回档会恢复该快照自己的收藏，不跨存档共享。
- 历史采样与状态定义见 [06-session.md](./06-session.md#六历史采样与运行统计)，接口见 [08-server.md](./08-server.md#二路由表api-前缀)。

### 4. 存档页 `SavesPage`

- 顶栏在游戏进行中显示当前存档名称与手动保存名称输入框；「保存」调用 `saveCurrent({label})` → POST `/api/session/save`。
- 左栏列表来自 `refreshSaves`；右栏选中槽位后 `loadSaveDetail(saveId)` → GET `/api/saves/{id}`，展示完整时间线与最新标记（列表中第一条为最新）。
- 操作：
  - 重命名槽位 → PATCH；成功后同步 `session.save_name`。
  - 加载最新/指定快照 → POST `/api/session/load`；服务端在切档前自动保存当前会话（失败则留在原会话）。
  - 删除整个存档（确认弹窗；活跃存档服务端拒绝）；删除一条快照（确认弹窗；至少保留一条）。
  - 删除后刷新列表与详情；当前没有本地乐观改写时间线。
- `exitSession` 调用 `/api/session/close`；服务端先保存当前状态，成功后才清空会话、缓冲与存档相关状态，前端随后刷新列表。
- 退出能力：`Shell` 挂载时调用 `refreshCapabilities()` → GET `/api/app/capabilities`，把 `can_quit` 存入 `gameStore.canQuitApp`（加载中为 `null`，按不可用处理；请求失败回落 `false`）。纯前端浏览器模式下两处“结束游戏”按钮置灰禁用、不带悬停红色，文案保持 `QUIT` 不变，`quitApp()` 动作本身也直接拒绝且不发请求。只有桌面宿主（`aic-server --exit-on-quit`）才返回 `can_quit: true`。
- `quitApp()`：`canQuitApp === true` 时 POST `/api/app/quit`，服务端先保存再关闭会话并触发宿主停机；成功后断开 WS、置 `appExited`，不再调用 `window.close()`。失败时留在会话并显示错误。主菜单的退出确认只有“保存并返回 / 保存并结束”一条路径，没有“丢弃并退出”。

### 5. 蓝图库与预览

- `BlueprintLibraryPage`：`loadBlueprints()` → GET `/api/blueprints`；按来源/标签/关键词筛选；右侧展示选中摘要、来源与校验。打开单图调用 `openBlueprint(source,id)` → GET `/api/blueprints/{source}/{id}` 并缓存。
- `blueprintStore` 为当前预览生成 `ResolvedBaseLayout`/`StaticTopology`；`BlueprintPreviewPage` 用 `TopDownViewport` 静态渲染（`liveSim=false`），可切图层、切换链路高亮、旋转视图、点选实体、打开 `EntityDialog`。
- 用户蓝图删除走 `deleteUserBlueprint`；删除后清缓存并刷新列表。保存用户蓝图由 HTTP `POST /api/blueprints/user` 完成（蓝图编辑/提取入口当前在 CLI 与后端能力上，页面管理主要是查看和删除）。

### 6. 图鉴与配方分析

- `/gallery` 使用构建期 `CATALOG` 数据，按物品/建筑/配方 Grid 展示；点击任意实体写入全局 `entityNavStore` 栈并打开 `EntityDialog`，可连续点关联内容、按面包屑返回。
- `/plan` 由 `PlanPage`/`PlanSidebar`/`usePlanSolve` 组成：用户选地区、添加目标与产速、选择已有库存、覆盖配方/限制后调用 POST `/api/plan`；结果分多张表（配方汇总、设备/阵列用量、资源/BOM、物品流量）与依赖树。规划结果是后端 `PlanResult`，前端只做格式化与图形化。
- `/settings` 调用 `/api/data/status`（存在 bundled 源时）、`/api/data/restore` 覆盖随包内置蓝图；此外展示运行概况。

### 7. 全局实体弹窗与依赖树

- `features/entity` 的 `EntityDialog` 依赖 `entityNavStore` 历史栈；能根据选中实体解析物品/配方/建筑/合成树视图。
- `features/chain` 的 `ItemTreeView` 从成品向左展开合成树；遇到祖先环或自返料循环截断并标注；多配方节点可切换优先工艺。
- 主菜单为独立路由页面；`EntityDialog`、仓库、报表、删除确认等浮层仍基于 Radix，确保焦点圈、Esc 逐层关闭和无障碍标注。

---

## 六、错误、忙碌与并发现状

- `gameStore.actionBusy` 是存档/会话动作的单一布尔：任何保存、删除、加载、退出期间会禁用这些按钮；不同动作共享它，不能区分是哪一个在忙。`actionError` 也是同一文字区。
- 并发由服务端处理：列表、详情与会话操作都进入 `GameRuntime` 的同一命令队列，由单一状态所有者依次完成；前端不设置额外的存档请求队列或 409 重试。
- 请求没有全局取消；HTTP `fetchJson` 在非 2xx 时读取 `{error}` 并抛出 `Error`，store 捕获后写 `actionError`。
- 画布 `simFrameBuffer` 与 store 的逐拍标量分开更新；任何写操作后如需立即看到最新状态，由 store 显式调用 `refreshSaves/loadSaveDetail` 或等待 WS 消息。
- 路由页面懒加载，主舞台与外壳不懒加载以缩短首次进入游戏时间。

---

## 七、相关文档

- 视觉语言、画布层次、覆盖层顺序与 Esc 规则：[10-visual-and-canvas.md](./10-visual-and-canvas.md)。
- 后端接口、错误码、静态托管：[08-server.md](./08-server.md)。
- 实时消息与状态版本：[06-session.md](./06-session.md)；存档动作与数据：[07-saves.md](./07-saves.md)。
