# aic-sim

真实 2D 网格摆放校验与固定步长（`2Hz`）离散仿真内核（Phase 2 开发中）。

## 职责

- 解析纯设备组合与拓扑关系的基地布局 JSON（按 `layouts/<region>/<zone>.json` 组织，地区尺寸与上限统一从 `aic-data` 读取）。
- 执行空间碰撞、越界、存取线连通、存取口贴合、港口对接与供电覆盖校验。
- 将 2D 网格拓扑编译为紧凑数组并推进固定步长离散仿真，核验背压、限流、爆仓与稳态吞吐，支持与 `aic-planner` 理论解对照。

## 目录结构

```text
src/
└── lib.rs          # 内核入口（待随 Phase 2 展开 layout / compiler / world / tick / metrics）
layouts/            # 按 <region>/<zone>.json 组织的纯设备拓扑布局文件
└── wuling/
    ├── city.json         # 武陵 · 武陵城
    ├── yinglongguan.json # 武陵 · 应龙关
    └── old_dam.json      # 武陵 · 旧水坝
```

## 常用校验

```bash
cargo test -p aic-sim
```
