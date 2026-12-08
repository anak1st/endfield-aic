# aic-server

面向前端可视化沙盒的 HTTP / WebSocket 服务层（Phase 3 启用，当前为占位骨架）。

## 规划职责

- 薄封装 `aic-data`、`aic-planner` 与 `aic-sim`，不重复实现核心规划或仿真逻辑。
- 通过 REST 接口提供数据目录查询、静态产线规划、蓝图静态校验与批量仿真压测。
- 通过 WebSocket 推送实时离散仿真快照与交互操作同步，并支持本地存档持久化。
