# aic-server

面向 Web 端可视化与后续实时仿真沙盒的极薄 HTTP 服务层。

## 职责边界

- 直接序列化并暴露 `aic-blueprint` 与 `aic-sim` 的原生领域结构，不持有静态目录、前端图片贴图，也不构建与视图强耦合的渲染快照。
- 统一以单一可读写数据根目录 `data_dir` 工作（命令行 `--data-dir`，默认 `.`，蓝图位于 `<data-dir>/blueprints/<region>/`），并可通过 `--web-dir` 可选托管前端静态产物。
- 当前只读接口：
  - `GET /api/health`：存活检查；
  - `GET /api/blueprints`：扫描 `<data-dir>/blueprints` 返回可用地区与基地概要；
  - `GET /api/blueprints/{region}`：加载指定地区目录并装配为原生 `RegionSave` 与 `ValidationReport`。
- 静态游戏目录不再走接口：由 `aic data export` 生成前端构建期产物 `web/src/generated/`（items / buildings / recipes / regions），随静态资源托管。
- 后续将增量扩展 `WS /ws/session`，推送紧凑的 2Hz 离散运行态帧供前端 2D / 3D 视图驱动动画。
