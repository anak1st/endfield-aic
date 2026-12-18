# aic-server

单人本地 HTTP + WebSocket 传输服务壳，将 `aic-game`、`aic-blueprint`、`aic-sim` 与 `aic-planner` 暴露给网页端和桌面端，并可选托管前端静态产物。

## 职责边界

- 只负责路由映射、参数反序列化、本机 `Origin` 安全防护、随包默认资源同步与可选前端静态托管；实时游戏会话、本地多存档读写、三档历史桶与蓝图目录缓存全部下沉在 `aic-game`。
- 不持有静态游戏目录（由前端构建期从 `aic-data` 导出），也不包含界面渲染逻辑。
- 采用单人单连接模型：新 WebSocket 连接接入时，服务端向旧连接发送关闭码 `4001 (superseded)` 并结束旧连接；连接只转发消息，当前连接身份与订阅视角归 `aic-game` 的单一状态所有者。HTTP、WebSocket 与 2Hz/自动存档共享同一命令队列；被接管旧连接及其迟到命令不再生效。
- 围绕可读写数据目录 `--data-dir`（默认 `data`）工作；应用级设置保存在 `<data-dir>/config.json`；可选传入 `--bundled-dir` 指向随包只读资源目录，传入 `--web-dir` 时同时托管前端构建产物并处理单页路由回退（不吞掉 `/api/*` 的 404 JSON 错误）。

## 当前接口

- 局外资源与规划：
  - `GET /api/health`、`GET/PUT /api/config`、`POST /api/plan`、`GET /api/data/status`、`POST /api/data/restore`、`POST /api/app/quit`
  - `GET /api/blueprints`、`GET /api/blueprints/{source}/{id}`、`POST /api/blueprints/user`、`DELETE /api/blueprints/user/{id}`
- 本地多存档：
  - `GET /api/saves`、`POST /api/saves`、`GET /api/saves/{id}`、`PATCH /api/saves/{id}`、`DELETE /api/saves/{id}`、`DELETE /api/saves/{id}/snapshots/{snapshot_id}`
- 实时游戏会话（HTTP 生命周期 + WS 局内实时通道）：
  - `POST /api/session/load`、`POST /api/session/save`、`POST /api/session/close`
  - `GET /api/session/ws`（下发 `idle` / `snapshot` / `frame` / `ack` / `auto_saved` / `pong`）
