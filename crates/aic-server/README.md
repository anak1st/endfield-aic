# aic-server

本地 HTTP 接口服务，负责把 `aic-blueprint`、`aic-sim` 与 `aic-planner` 的能力暴露给网页端和桌面端，并可选托管前端静态产物。

## 职责边界

- 直接序列化领域结果，不持有静态游戏目录（由前端构建期从 `aic-data` 导出），也不包含界面渲染逻辑。
- 围绕可读写数据目录 `--data-dir`（默认 `.`）工作；可选传入 `--bundled-dir` 指向随包只读资源目录，用于将内置默认数据覆盖恢复到本地。
- 传入 `--web-dir` 时同时托管前端构建产物并处理单页路由回退（不吞掉 `/api/*` 的 404 JSON 错误）。

## 当前接口

- `GET /api/health`：存活检查
- `GET /api/blueprints`：扫描 `<data-dir>/blueprints/builtin`（及预留 `blueprints/user`）返回地区与基地摘要（按目录指纹缓存，单区损坏不影响其他地区）
- `GET /api/blueprints/{region}`：返回指定地区的装配存档与校验报告
- `POST /api/plan`：按目标产速、配方覆写与已有库存求解产线规划
- `GET /api/data/status`：查询随包可恢复默认数据的状态
- `POST /api/data/restore`：用随包默认数据覆盖本地 `blueprints/builtin` 等内置目录（保留 `blueprints/user`），并清空蓝图缓存
