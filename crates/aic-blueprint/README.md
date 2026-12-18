# aic-blueprint

独立于基地实体与仿真核心的蓝图文档库：定义可复用模板、落位粘贴、反向提取，以及地区种子装配。

## 三段结构

蓝图分三层，职责互不重叠：

| 段 | 内容 | 用途 |
| :--- | :--- | :--- |
| `placement` | 建筑（带稳定 `id`）、传送带、管道、暗管配对 | 落位、碰撞与端口校验只读这一段 |
| `info` | 名称、图标、描述、作者、标签 | 只影响列表与详情展示 |
| `requirements` | 适用基地、启动库存、箱内预装、对外接口、注意事项 | 说明“启动前要准备什么”，不自动生效 |

建筑 id 是蓝图内唯一的稳定标识，requirements 与暗管配对都通过它引用；落位成 `BaseFactory` 时再解析为坐标。

## 职责

- **几何**：包围盒（`bounds`）、左上角归一化（`normalize`）、0/90/180/270° 旋转（`rotate_cw`）、BOM 汇总（`bom`）。
- **落位**：`stamp` 只写摆放本体；`stamp_with_mode` 在提交前原子完成坐标与引用校验，可按 `StampMode` 应用启动要求；`to_factory` 生成空白基地；`to_test_factory` 额外应用启动要求，供 CLI 测试与种子存档使用。
- **提取**：`capture` 框选、`from_factory` 整基地提取，建筑上的预装与对外接口会被剥离到 `requirements`（同一选区出现多个协议核心时显式报错）。
- **种子装配（`scenario`）**：支持单文件、多文件、跨平台通配符选择器（如 `data/blueprints/builtin/wuling_*.json`）与目录加载，严格按文件内 `requirements.intended` 自动分地区排序并校验无重复基地后装配为 `RegionSave`（不从文件名或目录名猜测目标地区/基地）。`to_save` 只产出已加载蓝图覆盖的基地；`to_complete_save` 供游戏蓝图开局，固定包含地区全部工业基地，缺蓝图基地保留默认核心，声明了 `requirements.core` 的蓝图则用建议替换地图常驻核心的类型、位置、朝向与出货口。

## 目录结构

```text
src/
├── lib.rs          # 入口与公开导出
├── error.rs        # 解析、几何与引用错误
├── model/
│   ├── mod.rs      # Blueprint / Placement / Info / Requirements 类型
│   ├── geometry.rs # 包围盒、归一化、旋转、BOM
│   ├── validate.rs # id 唯一、引用完整、图标存在
│   └── document.rs # JSON 与文件读写
├── ops/
│   ├── mod.rs      # stamp 与启动要求装配
│   └── capture.rs  # 框选与整基地提取
└── scenario.rs     # 地区目录加载与种子存档装配
```

## 常用校验

```bash
cargo test -p aic-blueprint
```
