# aic-planner

确定性优先级静态产线规划与依赖图分析引擎，仅依赖 `aic-data`、`serde`、`thiserror`。

## 职责

- 接收 `PlanRequest`（地区、最终净目标、中间产物控产目标、自定义组合配方、配方优先级覆写与上限覆写），输出 `PlanResult`。
- 两层不动点收敛求解：处理优先级分配、地区建筑上限截断回退、副产物抵扣回收、单配方自返料、正增益种植闭环、固定激活消耗与环境发射设备维持消耗。
- 构建拓扑依赖图与统一多树结构（共享中间产物自动独立成树），汇总全量物品稳态速率、设备清单、明晦阵列过带与投影理论下限、源头资源占比、净副产、电网功耗与诊断告警。

## 目录结构

```text
src/
├── lib.rs          # 规划主入口：plan(&PlanRequest) -> Result<PlanResult, PlanError>
├── request.rs      # 规划请求模型与规则合并
├── resolver.rs     # 两层不动点收敛求解器
├── cycle.rs        # 循环依赖检测与路径诊断
├── environment.rs  # 固定激活与环境发射设备维持消耗核算
├── formation.rs    # 阵列直穿带与明晦衡投影的统一核算
├── graph.rs        # 依赖图构建与统一多树抽取
├── workload.rs     # 配方用量的统一表示、取整与可建造数量
├── report.rs       # 规划结果与各类汇总结构
└── error.rs        # 强类型中文规划错误
tests/              # 规划器集成测试
```

内置毕业产线 TOML 场景配置位于仓库 `data/plans/`（四号谷地 / 武陵）。

## 常用校验

```bash
cargo test -p aic-planner
```
