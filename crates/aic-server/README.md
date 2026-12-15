# aic-server

单人本地 HTTP + WebSocket 接口服务，负责把 `aic-blueprint`、`aic-sim`、`aic-planner`、本地多存档与实时 2Hz 游戏会话暴露给网页端和桌面端，并可选托管前端静态产物。

## 职责边界

- 直接序列化领域结果，不持有静态游戏目录（由前端构建期从 `aic-data` 导出），也不包含界面渲染逻辑。
- 采用单人单会话模型（同一时刻至多 1 个活跃会话、1 条活跃 WS 连接，新连接自动接管旧连接），所有多存档写入共用进程内写锁串行化。
- 围绕可读写数据目录 `--data-dir`（默认 `.`）工作；可选传入 `--bundled-dir` 指向随包只读资源目录，用于将内置默认数据覆盖恢复到本地。
- 传入 `--web-dir` 时同时托管前端构建产物并处理单页路由回退（不吞掉 `/api/*` 的 404 JSON 错误），并对非本机 `Origin` 的跨站写请求与 WS 握手返回 403。

## 当前接口

- 局外资源与规划：
  - `GET /api/health`、`POST /api/plan`、`GET /api/data/status`、`POST /api/data/restore`、`POST /api/app/quit`
  - `GET /api/blueprints`、`GET /api/blueprints/{source}/{id}`、`POST /api/blueprints/user`、`DELETE /api/blueprints/user/{id}`
- 本地三层多存档：
  - `GET /api/saves`、`POST /api/saves`、`GET /api/saves/{id}`、`PATCH /api/saves/{id}`、`DELETE /api/saves/{id}`、`DELETE /api/saves/{id}/snapshots/{snapshot_id}`
- 实时游戏会话（HTTP 生命周期 + WS 局内实时通道）：
  - `POST /api/session/load`、`POST /api/session/save`、`POST /api/session/close`
  - `GET /api/session/ws`（下发 `idle` / `snapshot` / `frame` / `ack` / `auto_saved` / `pong`，携带权威 `state_rev` / `saved_rev` / `dirty`）
