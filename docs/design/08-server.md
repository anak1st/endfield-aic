# 本地 HTTP 服务与通信协议

`aic-server` 是薄传输层：解析请求、调用 `aic-game`/`aic-planner`/`aic-blueprint`，把错误映射成 HTTP 状态码，并托管静态前端。游戏规则不在这里。

---

## 一、启动与 `AppState`

`AppState` 字段：

| 字段 | 内容 |
| :--- | :--- |
| `data_dir: PathBuf` | 可读写数据根目录 |
| `bundled_dir: Option<PathBuf>` | 可选的随包只读默认资源目录 |
| `game: GameRuntime` | 多存档、会话与蓝图缓存的命令句柄；操作进入单一状态所有者的队列，所有会话/存档状态由它独占 |
| `quit_signal: Option<Arc<tokio::sync::Notify>>` | 可选的宿主退出信号；存在时才允许结束宿主应用 |
| `builtin_data_lock: tokio::sync::RwLock<()>` | 随包内置数据恢复写锁；蓝图列表/详情、数据状态与蓝图开局读取时取读锁，避免扫描到写入中的集合 |
| `config_lock: tokio::sync::Mutex<()>` | 串行化应用级本地配置文件 `<data_dir>/config.json` 的读写 |

构造函数：

- `AppState::new(data_dir)` → `with_bundled_dir(data_dir, None)`
- `AppState::with_bundled_dir(data_dir, bundled_dir)` → `GameRuntime::new(data_dir.join("saves"))`
- `AppState::with_quit_signal(Arc<Notify>)` → 绑定宿主退出信号；`can_quit_app()` 声明是否允许结束宿主应用

路径约定：`blueprints/builtin`、`blueprints/user`、`saves`、`logs` 与 `config.json` 都位于 `data_dir` 下。`distinct_bundled_dir()` 仅在 `bundled_dir` 存在且确实不是同一个 `data_dir` 时返回 `Some`，避免开发态把资源覆盖到自己。

服务入口 `aic-server` 参数：`--host`（默认 `127.0.0.1`）、`--port`（默认 `3001`）、`--data-dir`（默认 `data`，即仓库根下的本地数据目录）、`--bundled-dir`、`--web-dir`、`--exit-on-quit`。`--web-dir` 传入时同时托管静态前端；`--bundled-dir` 传入时启动即把随包 `blueprints/builtin` 覆盖同步进数据目录。`--exit-on-quit` 使本次进程作为桌面宿主服务运行：绑定退出信号、声明 `can_quit=true`，保存关闭会话后优雅停机。没有该参数（例如 `just server`）即纯前端浏览器模式。收到 Ctrl+C 后同样优雅停机。

日志由 `tracing` + `tracing_subscriber` 输出到终端与 `<data_dir>/logs/server.log.<日期>`，按天轮转并保留最近 7 个文件；`RUST_LOG` 覆盖默认过滤级别。

---

## 二、路由表（`/api` 前缀）

| 方法 | 路径 | 作用 | 请求/响应要点 |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/health` | 存活检查 | `{ "status": "ok" }` |
| `GET` | `/api/app/capabilities` | 声明宿主能力 | `{ "can_quit": boolean }`；纯前端浏览器模式为 `false` |
| `POST` | `/api/app/quit` | 仅宿主模式可用；先保存当前会话，成功后再关闭并由宿主退出进程 | 成功 `{ "closing": true }`；纯前端模式 403；保存失败返回错误，不触发退出 |
| `GET` | `/api/config` | 读取应用级本地配置 | `AppConfig { "render_fps": number }`；文件不存在时为默认 `60` |
| `PUT` | `/api/config` | 校验并原子写入 `<data_dir>/config.json` | 请求与响应均为 `AppConfig`；`render_fps` 只接受 `30/60/90/120`，非法值返回 400 |
| `GET` | `/api/blueprints` | 合并用户 + 内置蓝图摘要 | `Vec<BlueprintSummary>` |
| `POST` | `/api/blueprints/user` | 保存用户蓝图 | `{ id?, blueprint }` → 摘要；结构校验、原子写、清缓存 |
| `DELETE` | `/api/blueprints/user/{id}` | 删除用户蓝图 | `{ deleted_id }` |
| `GET` | `/api/blueprints/{source}/{id}` | 单张蓝图详情 | `{ source, id, bounds, blueprint, preview_factory, validation? }` |
| `GET` | `/api/data/status` | 随包数据状态 | `{ has_bundled_source, scopes[] }` |
| `POST` | `/api/data/restore` | 把随包蓝图覆盖写入本地内置目录 | `{ scopes[] }` → `{ restored_scopes, files_written, direct_source }` |
| `POST` | `/api/plan` | 静态产线规划 | `PlanRequest` → `PlanResult` |
| `GET` | `/api/saves` | 列出存档摘要 | `Vec<GameSaveSummary>` |
| `POST` | `/api/saves` | 新建存档 | `CreateSaveRequest` → `{ slot, snapshot, session? }` |
| `GET` | `/api/saves/{id}` | 存档详情与时间线 | `GameSaveDetail { slot, snapshots[] }` |
| `PATCH` | `/api/saves/{id}` | 重命名 | `{ name }` → `SaveSlotMeta` |
| `DELETE` | `/api/saves/{id}` | 删除整个存档 | `{ deleted_id }`；不允许活跃存档 |
| `DELETE` | `/api/saves/{id}/snapshots/{snapshot_id}` | 删除一条时间线记录 | `{ save_id, deleted_snapshot_id }`；至少保留一份 |
| `POST` | `/api/session/load` | 加载最新或指定历史快照并激活会话 | `{ save_id, snapshot_id?, paused? }` → `SessionSnapshot` |
| `POST` | `/api/session/save` | 手动保存当前活跃会话 | `{ label? }` → `{ session_id, slot, snapshot }` |
| `GET` | `/api/session/report` | 当前会话与地区的生产报表 | `?region=` 可省略（默认当前查看地区）；返回 `ProductionReport`，空历史仍返回完整骨架，无活跃会话返回 400 |
| `POST` | `/api/session/close` | 先保存当前会话，成功后再关闭 | `{ closed: true }`；保存失败返回错误 |
| `GET` | `/api/session/ws` | WebSocket 实时连接 | 见 [06-session.md](./06-session.md) |

未知 `/api/*` 路由统一返回 `404` 与 `{ "error": "接口不存在" }`。

### 请求模型要点

- `CreateSaveRequest`：`name?`、`active_region?`（slug，默认 `valley_iv`）、`seed`（`blank`/`blueprint`）、`region_seeds?`、`load?`、`paused?`。路由把名称留空时的默认名设为「新建游戏存档」/「蓝图开局存档」；未知地区/地区种子返回 400。
- `RenameSaveRequest`：`name`。
- `LoadSessionRequest`：`save_id`、`snapshot_id?`、`paused?`（默认 `false`）。
- `SaveSessionRequest`：`label?`。请求不携带 `session_id`；`GameRuntime::save_active_session` 保存服务器当前的活跃会话，前端在收到响应后核对 `session_id` 是否匹配。响应为 `{ session_id, slot, snapshot }`。
- 所有会话与存档请求（包括列表、详情）都进入 `aic-game` 的同一命令队列，按到达顺序完成；不再返回 `409 Conflict`。磁盘写完后才处理下一条命令。自动存档由同一所有者用截止时间触发，不与前台请求抢锁或跳过。
- 蓝图详情来源字符串仅接受 `builtin` / `user`；非法 ID 返回 400。
- 数据恢复作用域当前只有 `blueprints`；未知作用域 400；请求 `scopes` 为空则恢复所有可用作用域。
- `AppConfig` 保存在 `<data_dir>/config.json`；读取到损坏或非法值时回退默认配置并记录告警，写入使用原子替换。

### 响应与错误

`ApiError` 映射：

| 变体 | HTTP 状态 |
| :--- | :--- |
| `GameRuntimeError::InvalidInput` | 400 |
| `Forbidden` | 403 |
| `NotFound` | 404 |
| `Storage` / `Internal` | 500 |

错误体统一为 `{ "error": "中文说明" }`。领域错误的中文消息由 `aic-game` / `aic-blueprint` / `aic-planner` / `aic-sim` 提供，CLI 与网页共用。

---

## 三、WebSocket

- 路由：`GET /api/session/ws`（同一路径，协议升级）。
- 客户端/服务端消息与字段在 [06-session.md](./06-session.md#四实时阵列与协议) 完整列出。
- 传输层额外责任：
  - `register_ws_connection()` 生成连接代次；新连接替换旧连接，旧连接收到关闭码 `4001 (superseded)`；
  - `Broadcast` 滞后时根据本地 `(session_id, layout_rev)` 检查点 `resync_after_lag`：会话改变或没有检查点时补 `Snapshot+Frame`，同布局时补 `Frame`；
  - 每条连接维护自己的 `ViewSubscription`（地区、基地、可选检视设备）；视角与整个会话的默认视角/上次基地相互独立；
  - 客户端携带 `req_id` 的命令会收到同 ID 的 `ack`；`ping` 对应 `pong`。

---

## 四、源站限制与静态托管

`build_router_with_web(state, web_dir?)`：

1. 把 `/api` 嵌套到 `api_router().with_state(state)`。
2. 若给出 `web_dir`：`ServeDir::new(dir)` 并以 `ServeFile::new(index.html)` 作为 `fallback`，即静态文件存在则直接返回，前端子路由（如 `/saves` 刷新）回退 `index.html`；**未知 `/api` 在 API 嵌套层返回 404，不会被 SPA 回退吞掉**。
3. 中间件顺序：`verify_local_origin`、`CompressionLayer`、`CorsLayer`、`TraceLayer`。
4. `is_allowed_local_origin`：只允许 `http://localhost[:port]`、`http://127.0.0.1[:port]`、`http://[::1][:port]`、`https://` 同类的本机来源，以及 Tauri 桌面来源（`tauri://localhost` / `http://tauri.localhost` / `https://tauri.localhost`，具体以代码为准）。对非 GET/HEAD/OPTIONS 的请求（以及刻意伪造 `Upgrade: websocket`）若带不允许的 `Origin`，返回 403；GET 导航不要求 Origin（浏览器直接打开允许）。
5. CORS 对允许来源开放常用方法和镜像请求头。
6. 静态前端由 `web/dist` 构建（`just web-build`）；桌面壳用自己的随包 `web_dist`。

---

## 五、随包数据恢复

`BUNDLED_SCOPES` 当前只有 `blueprints` → `blueprints/builtin`。

- `sync_bundled_to_data_dir(bundled, data)`：若两目录是同一个真实路径直接跳过；对每个作用域，将随包目录递归复制覆盖到 `data_dir` 对应目录。**不做差异比较**；同名文件直接覆盖；目标目录中额外存在的文件不删除。
- `POST /api/data/restore`：请求 `scopes` 为空 → 所有可用作用域；指定未知作用域 400；指定不含该目录的作用域 404。持有 `builtin_data_lock` 写锁期间在阻塞线程池逐文件原子替换；列表/详情/数据状态/蓝图开局读取都先取读锁，恢复完成后 `blueprint_cache.clear()`。
- 若没有独立 `bundled_dir` 或指向同目录：只清蓝图缓存，`direct_source: true`，不复制。
- 打包桌面端的 `aic-server` 子进程启动时若传入 `--bundled-dir`，也直接调用 `sync_bundled_to_data_dir` 覆盖同步内置蓝图（只影响内置目录，不动用户目录）。开发态不传该参数，不会覆盖仓库里的蓝图。
- 随包复制失败写日志；不清理用户目录。

---

## 六、应用退出

- 能力接口 `GET /api/app/capabilities` 返回 `{ can_quit }`：只有绑定宿主退出信号（`--exit-on-quit`）的服务进程为 `true`。纯前端浏览器模式（`just server` + `just web`）启动时不绑定，故为 `false`。
- `POST /api/app/quit`：纯前端模式直接返回 403（不再用 200 + `closing:false` 假装退出成功）。宿主模式先 `state.game.close_session().await`（先保存，成功后关闭；失败返回错误且不触发退出），响应 `{ closing: true }`，再 `tokio::spawn` 等待 60ms 调用 `signal.notify_one()` 通知宿主优雅停机。
- `aic-server --exit-on-quit` 的 `main` 在停机信号中等待 `Notify`（并附带 3 秒优雅停机超时兜底）；桌面父进程通过监控 `aic-server` 子进程退出调用 `app.exit(code)`。
- 前端启动时读取能力并存入 `canQuitApp`（未加载完视为不可用）。`can_quit=false` 时“结束游戏”按钮置灰禁用、不弹确认框，`quitApp` 动作本身也直接拒绝且不发请求；成功后只设置 `appExited=true` 并断开 WS，不再依赖浏览器 `window.close()`。

---

## 七、测试中的行为约定

- `aic-server` 的集成测试通过 `tower::ServiceExt::oneshot` 走完整路由，不经网络；真实 WS 测试使用 TCP 绑定 `127.0.0.1:0`。
- 源站校验和跨站测试：非本机 `Origin` 的变更/WS 请求 403。
- 蓝图列表/详情/隔离损坏、静态回退、健康检查、规划、存档/会话往返、WS 接管等均有测试覆盖。
- `build_router(state)`（无 web_dir）用于只测 API。
