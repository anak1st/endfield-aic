# aic-blueprint

独立于基地实体与仿真核心的蓝图插件库，负责可复用相对坐标蓝图模板的变换、编解码及与基地实景（`BaseFactory`）之间的落位与提取。

## 定位与职责

- **插件式解耦**：基地实景（`aic_sim::BaseFactory`）、静态校验与 2Hz 离散仿真不依赖本 crate；本 crate 在其之上提供批量选取、复制粘贴、保存与分享能力。
- **相对坐标模板（`Blueprint`）**：支持包围盒计算（`bounds`）、左上角归零归一化（`normalize`）、顺时针 0/90/180/270° 整体旋转（`rotate_cw`）与建筑材料清单统计（`bom`）。
- **基地桥接操作**：
  - `stamp`：将蓝图旋转并平移后粘贴落位到目标 `BaseFactory`（支持多张局部蓝图拼装）；
  - `capture` / `from_factory`：从 `BaseFactory` 框选矩形区域或整座基地提取为相对坐标 `Blueprint`。
- **目录加载与存档落位（`io`）**：提供单文件与整区蓝图目录的自动发现、地区/基地推断、排序，以及一步落位装配为初始地区存档（`LoadedRegionBlueprints::to_save -> aic_sim::RegionSave`）。

## 目录结构

```text
src/
├── lib.rs      # Crate 入口与顶层公开导出
├── error.rs    # 蓝图加载、编解码与几何变换错误类型
├── schema.rs   # Blueprint 结构、包围盒、归一化、整体旋转与 BOM 汇总
├── ops.rs      # 与 BaseFactory 的 stamp 落位 / capture 框选提取操作及单测
└── io.rs       # 单文件与地区蓝图目录加载器
```

## 常用校验

```bash
cargo test -p aic-blueprint
```
