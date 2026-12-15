# aic-game

单人实时游戏运行态、三层本地多存档、三档生产历史与蓝图目录索引库（不依赖任何 HTTP / WebSocket 框架）。

## 职责

- **`history`**：按地区维护 60 分钟（60 点）/ 24 小时（24 点）/ 7 天（14 点）三档产耗环形时间桶与未满 1 分钟的采样相位累计。
- **`saves`**：`<data_dir>/saves/` 三层多存档读写，内置进程内写锁、临时目录原子提交、同会话按 `state_rev` 防最新指针回退，以及整档 fail-closed 完整性校验。
- **`session`**：单人单会话多地区 2Hz 同步推演（各地区 `SimWorld` 保持自身物理时钟，会话维护统一 `unified_tick`）、唯一活跃连接接管、2Hz 动态帧与单机详情投影、10 分钟后台自动存档。
- **`library`**：`blueprints/builtin/` 与 `blueprints/user/` 扁平目录指纹缓存、单图损坏隔离与地区蓝图开局装配；蓝图开局覆盖地区全部工业基地，每座基地恰好保留一台地图常驻协议核心。
- **`runtime`**：`GameRuntime` 生命周期门面，通过统一 `lifecycle_lock` 串行化建档加载、读档、删档、删快照与关闭会话，消除删档/读档 TOCTOU 竞态。

## 常用校验

```bash
cargo test -p aic-game
```
