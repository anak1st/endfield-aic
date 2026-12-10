# aic-server

面向 Web 端可视化与后续实时仿真沙盒的极薄 HTTP 服务层。

## 职责边界

- 直接序列化并暴露 `aic-data`、`aic-blueprint` 与 `aic-sim` 的原生领域结构，不持有前端图片贴图，也不构建与视图强耦合的渲染快照。
- 当前只读接口：
  - `GET /api/health`：存活检查；
  - `GET /api/catalog`：全量物品、建筑（含尺寸/模式/物理端口/覆盖范围）与地区基地预设；
  - `GET /api/blueprints`：扫描蓝图目录返回可用地区与基地概要；
  - `GET /api/blueprints/{region}`：加载指定地区目录并装配为原生 `RegionSave` 与 `ValidationReport`。
- 后续将增量扩展 `WS /ws/sim`，推送紧凑的 2Hz 离散运行态帧供前端 2D / 3D 视图驱动动画。
