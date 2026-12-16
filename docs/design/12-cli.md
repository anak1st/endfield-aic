# 命令行入口（`aic-cli`）

`aic-cli` 是薄壳：`main.rs` 只初始化日志、解析 Clap 参数并分发；全部计算来自库 crate。命令行错误以非零进程状态退出，成功时把文本输出到 stdout 或 `--out` 文件。

常用调用统一通过 `just cli …` / `just cli-release …`（等价于 `cargo run -p aic-cli -- …`）；Release 版用于长时仿真和批量检查。

---

## 一、子命令总览

| 子命令 | 作用 |
| :--- | :--- |
| `aic data` | 查询内置静态目录，导出前端静态 JSON |
| `aic plan` | 读取 TOML 规划场景，输出依赖树与稳态报表 |
| `aic blueprint`（别名 `bp`） | 蓝图静态校验、终端预览、导出初始存档、蓝图仿真 |
| `aic sim` | 直接围绕 `RegionSave`：仿真、校验、终端预览、当前概览 |

---

## 二、`aic data`

- `data items [query]`：列出物品；`query` 按 ID 或中文名模糊过滤。
- `data buildings [query]`：列出建筑（尺寸、耗电、端口概要等），可按 ID/中文名过滤。
- `data recipes [query]`：列出配方，可按 ID、名称或产物名过滤。
- `data regions`：列出地区预设（资源上限、建筑上限、基地规格）。
- `data export --out <dir> [--check]`：按固定顺序导出六个文件：`items.json`、`buildings.json`、`recipes.json`、`priorities.json`、`regions.json`、`transport.json`。`--check` 仅比对现有目录，发现缺失或内容不一致返回非零错误，不写文件。输出确定性：同一进程两次渲染一致，`\r\n` 视同 `\n` 比较。

`just catalog` 调用 `data export --out web/src/generated`，并在导出前构建 Release 的 `aic-cli` / `aic-server`。数据导出的规则来源见 [02-data.md](./02-data.md)。

---

## 三、`aic plan <config.toml>`

从 TOML 读取 `PlanScenarioFile` 并转为 `PlanRequest`；字段可用英文 ID 或中文名（解析规则：地区、物品、原子配方、建筑分别通过 `CATALOG.find_*`；组合配方先匹配自定义 `id`/`name`，再匹配内置组合，最后匹配原子配方）。

| TOML 字段 | 对应请求 |
| :--- | :--- |
| `region` | `PlanRequest.region`（`valley_iv`/四号谷地、`wuling`/武陵） |
| `targets` | `Vec<PlanTarget { item, rate_per_min }>`：每分钟净产出目标 |
| `productions` | `production_targets`：中间或共享物品的稳态总产速锁定 |
| `composites` | 自定义组合配方：`id`、可选 `name`、`members`（原子配方 → 台数比例） |
| `recipe_overrides` | 物品 → 工艺顺序列表 |
| `disabled_recipes` | 禁用的原子/组合工艺 |
| `external_inputs` | 视作外部直供的物品 |
| `building_limit_overrides` | 建筑 → 上限（负值表示取消上限） |
| `resource_limit_overrides` | 资源 → 每分钟上限（负值表示无上限） |
| `enforce_building_limits` | 默认 `true` |

求解后由 `render/tree.rs` 输出多列依赖树、配方/物品流量、BOM、阵列与环境明细、资源占比、电力与告警；`--ascii` 用纯 ASCII 线框，`--out <file>` 写文件（stdout 默认带色）。规划算法见 [03-planner.md](./03-planner.md)。

---

## 四、`aic blueprint`（`aic bp`）

蓝图目标参数 `paths`（可重复）：文件路径、目录、含 `*`/`?`/`[]` 的通配符；先按路径展开、去重，再按每张蓝图内部的 `requirements.intended` 分地区和基地装配。**不按文件名猜测归属**。多个地区的兼容限制：

| 子命令 | 行为 |
| :--- | :--- |
| `bp check <paths> [--out <file>]` | 装配为地区存档并静态校验；多地区 + `--out` 报错；存在阻塞错误时非零退出 |
| `bp preview <paths> [--layer auto|ground|pipe|power] [--crop x,y,w,h] [--ascii] [--out <file>]` | 终端逐基地图形预览；多地区 + `--out` 报错；写文件或非交互输出自动降级 ASCII |
| `bp to-save <paths> --out <file>` | 要求恰好一个地区；导出 `tick=0` 的 `RegionSave`（应用蓝图启动要求） |
| `bp sim <paths> [仿真参数]` | 对每个地区分别仿真；多地区时不允许单一 `--save-out`/`--out`；输出报告与可选新存档 |

`load_blueprints_by_region` 的规则：所有匹配文件都必须带 `requirements.intended`；同一 `(region, zone)` 重复即报错；地区内未覆盖的基地仍保留默认核心（`to_save`/`to_complete_save` 的装配规则见 [04-blueprint.md](./04-blueprint.md)）。

---

## 五、`aic sim <save.json> …`

直接对一份地区存档（`RegionSave` JSON）操作，不需要蓝图：

| 子命令 | 行为 |
| :--- | :--- |
| `sim run <save> [仿真参数]` | 载入 `RegionSave` → 推进 2Hz 仿真 → 输出报告，可选 `--save-out` 写推进后存档 |
| `sim check <save> [--out <file>]` | 对全部基地静态校验；有阻塞错误时非零退出 |
| `sim preview <save> [--layer …] [--crop …] [--ascii] [--out <file>]` | 终端逐基地预览，运行态缺省时显示冷启动布局 |
| `sim info <save> [--out <file>]` | 显示当前时刻、基地概览与共享总仓库存 |

### 仿真参数（`SimRunCommonArgs`）

- `--duration 24h`：总推进时长，支持 `24h` / `60m` / `3600s` / 纯秒数，默认 24 小时。
- `--warmup <dur>`：只影响报告统计窗口，不影响物理推进与导出存档。未给出时：冷启动存档看 `save.runtime.is_none()` 且总时长 > 1 小时则默认 1 小时，否则 0；续跑存档默认 0。必须小于 `duration`。
- `--policy out-before-in|converge|strict`：满仓边界策略，默认 `out-before-in`。
- `--power-mode strict|infinite`：严格电网或无限电力，默认严格。
- `--save-out <file>`：把本次推进后的完整 `RegionSave`（带 `WorldSnapshot`）写入文件。
- `--out <file>`：把报告写到文件；未提供则打印终端文本（`emit_text`，报告标题文字）。

`sim run` 与 `bp sim` 共用 `commands/sim/run.rs::run_on_save`；`check`/`preview` 同样共用实现。仿真报告包含实际推进时长、预热与统计窗口、各基地摘要、额定/平均发电与断电时长、物品流量表、设备利用率与告警，字段与生成逻辑见 [05-simulation.md](./05-simulation.md) 与 `aic-sim/src/metrics.rs`。

---

## 六、输出与错误

- `aic-cli/src/output.rs` 的 `emit_text` 统一处理“写文件”与“打印终端”，文件输出使用纯文本模式；终端预览在 stdout 非终端（管道/重定向）时自动使用 ASCII。
- 数据/规划/蓝图/仿真错误以中文消息经 `anyhow` 返回；`main` 返回 `Err` 时进程以非零状态退出。规划与静态校验不会修改任何输入文件。
- `just` 任务只是在上述命令外加分组/Release 选择，不包含隐藏的业务逻辑；具体见 [11-desktop-build.md](./11-desktop-build.md)。
