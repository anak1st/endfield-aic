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
- **落位**：`stamp` 只写摆放本体；`to_factory` 生成空白基地；`to_test_factory` 额外应用启动要求，供 CLI 测试与种子存档使用。
- **提取**：`capture` 框选、`from_factory` 整基地提取，建筑上的预装与对外接口会被剥离到 `requirements`。
- **种子装配（`scenario`）**：单文件 / 地区目录加载、按基地顺序排序、装配为 `RegionSave`；这一层处理基地身份，蓝图文档本身不关心自己会被放进哪个基地。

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
