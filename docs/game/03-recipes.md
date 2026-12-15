# 配方数据参考表（`aic-data`）

> 本文档与 `crates/aic-data/src/recipes/machines/` 一同由**人工维护核对**（不依赖自动生成），按**四号谷地低→高、再武陵 v1.0→v1.7 的具体执行设备顺序**分节整理，当前共收录 **199** 条（跳过不常用的杂项瓶子×液体灌装）。
> - **版本号仅作记录**：每条配方的引入版本按 `v1.0 → v1.7` 排列，不作为规划器默认优先级的隐式排序依据（优先级统一见 [04-regions.md](./04-regions.md)）。
> - **已按实机核对的关键口径**：`水驱矿机` 每 3s 需消耗 `清水 x1 (20/min)`；`息壤（碳块·惰气）` 需惰气环境而 `息壤（稳定碳块）` 无需环境气；`固气转化机` 含独立 `6/min` 息壤气激活消耗，`液气转化机` 含独立 `6/min` 液化息壤激活消耗（激活口具备 5 路并行通道，不限流最高空烧 `30/min`）；`1~4阶阵列·明/晦` 分别为 20% / 40% / 60% / 100% 转化（1~3 阶伴随 80% / 60% / 40% 返料），`1阶阵列·衡` 为 40% 成品 + 60% 返料，`2阶阵列·衡` 为 80% 成品 + 20% 返料。

## 二型电驱矿机（`mining_rig_electric_mk2`，3 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `extract_originium_ore` | 开采源矿 | `v1.0` | 基础 | 3s | - | 源矿 x1 (20/min) | - | - | 电驱矿机 |
| `extract_amethyst_ore` | 开采紫晶矿 | `v1.0` | 基础 | 3s | - | 紫晶矿 x1 (20/min) | - | - | 电驱矿机 |
| `extract_ferrium_ore` | 开采蓝铁矿 | `v1.0` | 基础 | 3s | - | 蓝铁矿 x1 (20/min) | - | - | - |

## 水驱矿机（`mining_rig_hydro`，1 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `extract_cuprium_ore` | 开采赤铜矿 | `v1.1` | 液体 | 3s | 清水 x1 (20/min) | 赤铜矿 x1 (20/min) | - | - | - |

## 水泵（`pump_fluid`，1 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `pump_clean_water` | 抽清水 | `v1.0` | 液体 | 1s | - | 清水 x1 (60/min) | - | - | - |

## 二型耐酸水泵（`pump_acid_mk2`，1 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `pump_precipitation_acid` | 抽沉积酸 | `v1.2` | 液体 | 1s | - | 沉积酸 x1 (60/min) | - | - | - |

## 气体收集泵（`pump_gas`，2 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `extract_xiragen` | 采集息壤气 | `v1.4` | 气体 | 3s | - | 息壤气 x1 (20/min) | - | - | - |
| `extract_inergen` | 采集惰气 | `v1.4` | 气体 | 3s | - | 惰气 x1 (20/min) | - | - | - |

## 净水节点（`water_purifier_node`，1 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `purify_sewage_at_node` | 壤晶废液（净水节点） | `v1.4` | 液体 | 5s | 污水 x30 (360/min) | 壤晶废液 x1 (12/min) | - | - | - |

## 精炼炉（`refining_unit`，25 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `refine_origocrust_from_ore` | 晶体外壳（源矿） | `v1.0` | 基础 | 2s | 源矿 x1 (30/min) | 晶体外壳 x1 (30/min) | - | - | - |
| `refine_origocrust_from_powder` | 晶体外壳（晶体粉末） | `v1.0` | 基础 | 2s | 晶体外壳粉末 x1 (30/min) | 晶体外壳 x1 (30/min) | - | - | - |
| `refine_origocrust_powder` | 晶体外壳粉末（精炼） | `v1.0` | 基础 | 2s | 源石粉末 x1 (30/min) | 晶体外壳粉末 x1 (30/min) | - | - | - |
| `refine_dense_origocrust_powder` | 致密晶体粉末（精炼） | `v1.0` | 基础 | 2s | 致密源石粉末 x1 (30/min) | 致密晶体粉末 x1 (30/min) | - | - | - |
| `refine_packed_origocrust` | 密制晶体 | `v1.0` | 基础 | 2s | 致密晶体粉末 x1 (30/min) | 密制晶体 x1 (30/min) | - | - | - |
| `refine_amethyst_fiber` | 紫晶纤维（紫晶矿） | `v1.0` | 基础 | 2s | 紫晶矿 x1 (30/min) | 紫晶纤维 x1 (30/min) | - | - | - |
| `refine_amethyst_fiber_from_powder` | 紫晶纤维（紫晶粉末） | `v1.0` | 基础 | 2s | 紫晶粉末 x1 (30/min) | 紫晶纤维 x1 (30/min) | - | - | - |
| `refine_cryston_fiber` | 高晶纤维 | `v1.0` | 基础 | 2s | 高晶粉末 x1 (30/min) | 高晶纤维 x1 (30/min) | - | - | - |
| `refine_ferrium` | 蓝铁块（蓝铁矿） | `v1.0` | 基础 | 2s | 蓝铁矿 x1 (30/min) | 蓝铁块 x1 (30/min) | - | - | - |
| `refine_ferrium_from_powder` | 蓝铁块（蓝铁粉末） | `v1.0` | 基础 | 2s | 蓝铁粉末 x1 (30/min) | 蓝铁块 x1 (30/min) | - | - | - |
| `refine_steel` | 钢块 | `v1.0` | 基础 | 2s | 致密蓝铁粉末 x1 (30/min) | 钢块 x1 (30/min) | - | - | - |
| `refine_carbon_from_sandleaf` | 碳块（砂叶） | `v1.0` | 基础 | 2s | 砂叶 x1 (30/min) | 碳块 x1 (30/min) | - | - | - |
| `refine_carbon_from_buckflower` | 碳块（荞花） | `v1.0` | 基础 | 2s | 荞花 x1 (30/min) | 碳块 x1 (30/min) | - | - | - |
| `refine_carbon_from_citrome` | 碳块（柑实） | `v1.0` | 基础 | 2s | 柑实 x1 (30/min) | 碳块 x1 (30/min) | - | - | - |
| `refine_carbon_from_jincao` | 碳块（锦草） | `v1.0` | 基础 | 2s | 锦草 x1 (30/min) | 碳块 x2 (60/min) | - | - | - |
| `refine_carbon_from_yazhen` | 碳块（芽针） | `v1.0` | 基础 | 2s | 芽针 x1 (30/min) | 碳块 x2 (60/min) | - | - | - |
| `refine_carbon_powder_from_buckflower` | 碳粉末（荞花粉末） | `v1.0` | 基础 | 2s | 荞花粉末 x1 (30/min) | 碳粉末 x1 (30/min) | - | - | - |
| `refine_carbon_powder_from_citrome` | 碳粉末（柑实粉末） | `v1.0` | 基础 | 2s | 柑实粉末 x1 (30/min) | 碳粉末 x1 (30/min) | - | - | - |
| `refine_carbon_powder_from_sandleaf` | 碳粉末（砂叶粉末） | `v1.0` | 基础 | 2s | 砂叶粉末 x3 (90/min) | 碳粉末 x2 (60/min) | - | - | - |
| `refine_carbon_powder_from_jincao` | 碳粉末（锦草粉末） | `v1.0` | 基础 | 2s | 锦草粉末 x1 (30/min) | 碳粉末 x2 (60/min) | - | - | - |
| `refine_carbon_powder_from_yazhen` | 碳粉末（芽针粉末） | `v1.0` | 基础 | 2s | 芽针粉末 x1 (30/min) | 碳粉末 x2 (60/min) | - | - | - |
| `refine_dense_carbon_from_buckflower` | 致密碳粉末（细磨荞花） | `v1.0` | 基础 | 2s | 细磨荞花粉末 x1 (30/min) | 致密碳粉末 x1 (30/min) | - | - | - |
| `refine_dense_carbon_from_citrome` | 致密碳粉末（细磨柑实） | `v1.0` | 基础 | 2s | 细磨柑实粉末 x1 (30/min) | 致密碳粉末 x1 (30/min) | - | - | - |
| `refine_stabilized_carbon` | 稳定碳块 | `v1.0` | 基础 | 2s | 致密碳粉末 x1 (30/min) | 稳定碳块 x1 (30/min) | - | - | - |
| `refine_cuprium` | 赤铜块 | `v1.1` | 液体 | 2s | 赤铜矿 x1 (30/min), 清水 x1 (30/min) | 赤铜块 x1 (30/min), 污水 x1 (30/min) | - | - | - |

## 粉碎机（`shredding_unit`，12 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `shred_originium_powder` | 源石粉末 | `v1.0` | 基础 | 2s | 源矿 x1 (30/min) | 源石粉末 x1 (30/min) | - | - | - |
| `shred_origocrust_powder` | 晶体外壳粉末（粉碎） | `v1.0` | 基础 | 2s | 晶体外壳 x1 (30/min) | 晶体外壳粉末 x1 (30/min) | - | - | - |
| `shred_amethyst_powder` | 紫晶粉末 | `v1.0` | 基础 | 2s | 紫晶纤维 x1 (30/min) | 紫晶粉末 x1 (30/min) | - | - | - |
| `shred_ferrium_powder` | 蓝铁粉末 | `v1.0` | 基础 | 2s | 蓝铁块 x1 (30/min) | 蓝铁粉末 x1 (30/min) | - | - | - |
| `shred_carbon_powder` | 碳粉末 | `v1.0` | 基础 | 2s | 碳块 x1 (30/min) | 碳粉末 x2 (60/min) | - | - | - |
| `shred_sandleaf_powder` | 砂叶粉末 | `v1.0` | 基础 | 2s | 砂叶 x1 (30/min) | 砂叶粉末 x3 (90/min) | - | - | - |
| `shred_buckflower_powder` | 荞花粉末 | `v1.0` | 基础 | 2s | 荞花 x1 (30/min) | 荞花粉末 x2 (60/min) | - | - | - |
| `shred_citrome_powder` | 柑实粉末 | `v1.0` | 基础 | 2s | 柑实 x1 (30/min) | 柑实粉末 x2 (60/min) | - | - | - |
| `shred_aketine_powder` | 酮化灌木粉末 | `v1.0` | 基础 | 2s | 酮化灌木 x1 (30/min) | 酮化灌木粉末 x2 (60/min) | - | - | - |
| `shred_jincao_powder` | 锦草粉末 | `v1.0` | 基础 | 2s | 锦草 x1 (30/min) | 锦草粉末 x2 (60/min) | - | - | - |
| `shred_yazhen_powder` | 芽针粉末 | `v1.0` | 基础 | 2s | 芽针 x1 (30/min) | 芽针粉末 x2 (60/min) | - | - | - |
| `shred_cuprium_powder` | 赤铜粉末 | `v1.1` | 基础 | 2s | 赤铜块 x1 (30/min) | 赤铜粉末 x1 (30/min) | - | - | - |

## 配件机（`fitting_unit`，10 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `fit_amethyst_part` | 紫晶零件 | `v1.0` | 基础 | 2s | 紫晶纤维 x1 (30/min) | 紫晶零件 x1 (30/min) | - | - | - |
| `fit_cryston_part` | 高晶零件 | `v1.0` | 基础 | 2s | 高晶纤维 x1 (30/min) | 高晶零件 x1 (30/min) | - | - | - |
| `fit_ferrium_part` | 铁制零件 | `v1.0` | 基础 | 2s | 蓝铁块 x1 (30/min) | 铁制零件 x1 (30/min) | - | - | - |
| `fit_steel_part` | 钢制零件 | `v1.0` | 基础 | 2s | 钢块 x1 (30/min) | 钢制零件 x1 (30/min) | - | - | - |
| `fit_cuprium_part` | 赤铜零件 | `v1.1` | 基础 | 2s | 赤铜块 x1 (30/min) | 赤铜零件 x1 (30/min) | - | - | - |
| `fit_red_cuprium_part` | 赫铜零件 | `v1.2` | 基础 | 10s | 赫铜块 x5 (30/min) | 赫铜零件 x1 (6/min) | - | - | - |
| `fit_scorched_cuprium_part` | 灼铜零件 | `v1.4` | 基础 | 10s | 灼铜块 x5 (30/min) | 灼铜零件 x1 (6/min) | - | - | - |
| `fit_lumin_cuprium_part` | 明状赤铜零件 | `v1.7` | 基础 | 2s | 明状赤铜 x1 (30/min) | 明状赤铜零件 x1 (30/min) | - | - | - |
| `fit_turbid_cuprium_part` | 晦状赤铜零件 | `v1.7` | 基础 | 2s | 晦状赤铜 x1 (30/min) | 晦状赤铜零件 x1 (30/min) | - | - | - |
| `fit_bright_cuprium_part` | 辉铜零件 | `v1.7` | 基础 | 2s | 辉铜 x1 (30/min) | 辉铜零件 x1 (30/min) | - | - | - |

## 塑形机（`moulding_unit`，7 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `mould_amethyst_bottle` | 紫晶质瓶 | `v1.0` | 基础 | 2s | 紫晶纤维 x2 (60/min) | 紫晶质瓶 x1 (30/min) | - | - | - |
| `mould_cryston_bottle` | 高晶质瓶 | `v1.0` | 基础 | 2s | 高晶纤维 x2 (60/min) | 高晶质瓶 x1 (30/min) | - | - | - |
| `mould_ferrium_bottle` | 蓝铁瓶 | `v1.0` | 基础 | 2s | 蓝铁块 x2 (60/min) | 蓝铁瓶 x1 (30/min) | - | - | - |
| `mould_steel_bottle` | 钢质瓶 | `v1.0` | 基础 | 2s | 钢块 x2 (60/min) | 钢质瓶 x1 (30/min) | - | - | - |
| `mould_cuprium_bottle` | 赤铜瓶 | `v1.1` | 基础 | 2s | 赤铜块 x2 (60/min) | 赤铜瓶 x1 (30/min) | - | - | - |
| `mould_red_cuprium_bottle` | 赫铜瓶 | `v1.2` | 基础 | 2s | 赫铜块 x2 (60/min) | 赫铜瓶 x1 (30/min) | - | - | - |
| `mould_cuprium_jar` | 赤铜耐压罐 | `v1.4` | 气体 | 2s | 赤铜块 x2 (60/min), 惰气 x1 (30/min) | 赤铜耐压罐 x1 (30/min) | - | - | - |

## 采种机（`seed_picking_unit`，6 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `pick_sandleaf_seed` | 采种砂叶 | `v1.0` | 基础 | 2s | 砂叶 x1 (30/min) | 砂叶种子 x2 (60/min) | - | - | - |
| `pick_buckflower_seed` | 采种荞花 | `v1.0` | 基础 | 2s | 荞花 x1 (30/min) | 荞花种子 x2 (60/min) | - | - | - |
| `pick_citrome_seed` | 采种柑实 | `v1.0` | 基础 | 2s | 柑实 x1 (30/min) | 柑实种子 x2 (60/min) | - | - | - |
| `pick_aketine_seed` | 采种酮化灌木 | `v1.0` | 基础 | 2s | 酮化灌木 x1 (30/min) | 酮化树种 x2 (60/min) | - | - | - |
| `pick_jincao_seed` | 采种锦草 | `v1.0` | 基础 | 2s | 锦草 x1 (30/min) | 锦草种子 x1 (30/min) | - | - | - |
| `pick_yazhen_seed` | 采种芽针 | `v1.0` | 基础 | 2s | 芽针 x1 (30/min) | 芽针种子 x1 (30/min) | - | - | - |

## 种植机（`planting_unit`，6 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `plant_sandleaf` | 种植砂叶 | `v1.0` | 基础 | 2s | 砂叶种子 x1 (30/min) | 砂叶 x1 (30/min) | - | - | - |
| `plant_buckflower` | 种植荞花 | `v1.0` | 基础 | 2s | 荞花种子 x1 (30/min) | 荞花 x1 (30/min) | - | - | - |
| `plant_citrome` | 种植柑实 | `v1.0` | 基础 | 2s | 柑实种子 x1 (30/min) | 柑实 x1 (30/min) | - | - | - |
| `plant_aketine` | 种植酮化灌木 | `v1.0` | 基础 | 2s | 酮化树种 x1 (30/min) | 酮化灌木 x1 (30/min) | - | - | - |
| `plant_jincao` | 种植锦草 | `v1.0` | 液体 | 2s | 锦草种子 x1 (30/min), 清水 x1 (30/min) | 锦草 x2 (60/min) | - | - | - |
| `plant_yazhen` | 种植芽针 | `v1.0` | 液体 | 2s | 芽针种子 x1 (30/min), 清水 x1 (30/min) | 芽针 x2 (60/min) | - | - | - |

## 废料处理机（`waste_treatment_unit`，4 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `treat_sewage` | 废料处理（污水） | `v1.1` | 液体 | 2s | 污水 x1 (30/min) | - | - | - | - |
| `treat_xircon_effluent` | 废料处理（壤晶废液） | `v1.1` | 液体 | 2s | 壤晶废液 x1 (30/min) | - | - | - | - |
| `treat_inert_xircon_effluent` | 废料处理（惰性壤晶废液） | `v1.1` | 液体 | 2s | 惰性壤晶废液 x1 (30/min) | - | - | - | - |
| `treat_turbid_bright_cuprium_gas` | 废料处理（浊型辉铜气） | `v1.7` | 气体 | 2s | 浊型辉铜气 x1 (30/min) | - | - | - | - |

## 装备原件机（`gear_assembly_unit`，7 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `assemble_amethyst_component` | 紫晶装备原件 | `v1.0` | 基础 | 10s | 晶体外壳 x5 (30/min), 紫晶纤维 x5 (30/min) | 紫晶装备原件 x1 (6/min) | - | - | - |
| `assemble_ferrium_component` | 蓝铁装备原件 | `v1.0` | 基础 | 10s | 晶体外壳 x10 (60/min), 蓝铁块 x10 (60/min) | 蓝铁装备原件 x1 (6/min) | - | - | - |
| `assemble_cryston_component` | 高晶装备原件 | `v1.0` | 基础 | 10s | 密制晶体 x10 (60/min), 高晶纤维 x10 (60/min) | 高晶装备原件 x1 (6/min) | - | - | - |
| `assemble_xiranite_component` | 息壤装备原件 | `v1.0` | 基础 | 10s | 密制晶体 x10 (60/min), 息壤 x10 (60/min) | 息壤装备原件 x1 (6/min) | - | - | - |
| `assemble_cuprium_component` | 赤铜装备原件 | `v1.1` | 基础 | 10s | 赤铜零件 x10 (60/min), 息壤 x10 (60/min) | 赤铜装备原件 x1 (6/min) | - | - | - |
| `assemble_red_cuprium_component` | 赫铜装备原件 | `v1.2` | 基础 | 10s | 赫铜零件 x2 (12/min), 重息壤 x2 (12/min) | 赫铜装备原件 x1 (6/min) | - | - | - |
| `assemble_scorched_cuprium_component` | 灼铜装备原件 | `v1.4` | 基础 | 10s | 灼铜零件 x1 (6/min), 重息壤 x2 (12/min) | 灼铜装备原件 x1 (6/min) | - | - | - |

## 灌装机（`filling_unit`，10 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `fill_buck_capsule` | 荞愈胶囊 | `v1.0` | 基础 | 10s | 紫晶质瓶 x5 (30/min), 荞花粉末 x5 (30/min) | 荞愈胶囊 x1 (6/min) | - | - | - |
| `fill_buck_capsule_b` | 优质荞愈胶囊 | `v1.0` | 基础 | 10s | 蓝铁瓶 x10 (60/min), 荞花粉末 x10 (60/min) | 优质荞愈胶囊 x1 (6/min) | - | - | - |
| `fill_buck_capsule_a` | 精选荞愈胶囊 | `v1.0` | 基础 | 10s | 钢质瓶 x10 (60/min), 细磨荞花粉末 x10 (60/min) | 精选荞愈胶囊 x1 (6/min) | - | - | - |
| `fill_canned_citrome` | 柑实罐头 | `v1.0` | 基础 | 10s | 紫晶质瓶 x5 (30/min), 柑实粉末 x5 (30/min) | 柑实罐头 x1 (6/min) | - | - | - |
| `fill_canned_citrome_b` | 优质柑实罐头 | `v1.0` | 基础 | 10s | 蓝铁瓶 x10 (60/min), 柑实粉末 x10 (60/min) | 优质柑实罐头 x1 (6/min) | - | - | - |
| `fill_canned_citrome_a` | 精选柑实罐头 | `v1.0` | 基础 | 10s | 钢质瓶 x10 (60/min), 细磨柑实粉末 x10 (60/min) | 精选柑实罐头 x1 (6/min) | - | - | - |
| `fill_ferrium_bottle_jincao` | 蓝铁瓶(锦草溶液) | `v1.0` | 液体 | 2s | 蓝铁瓶 x1 (30/min), 锦草溶液 x1 (30/min) | 蓝铁瓶(锦草溶液) x1 (30/min) | - | - | - |
| `fill_ferrium_bottle_yazhen` | 蓝铁瓶(芽针溶液) | `v1.0` | 液体 | 2s | 蓝铁瓶 x1 (30/min), 芽针溶液 x1 (30/min) | 蓝铁瓶(芽针溶液) x1 (30/min) | - | - | - |
| `fill_cuprium_bottle_jincao` | 赤铜瓶(锦草溶液) | `v1.1` | 液体 | 2s | 赤铜瓶 x1 (30/min), 锦草溶液 x1 (30/min) | 赤铜瓶(锦草溶液) x1 (30/min) | - | - | - |
| `fill_cuprium_bottle_yazhen` | 赤铜瓶(芽针溶液) | `v1.1` | 液体 | 2s | 赤铜瓶 x1 (30/min), 芽针溶液 x1 (30/min) | 赤铜瓶(芽针溶液) x1 (30/min) | - | - | - |

## 封装机（`packaging_unit`，15 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `package_lc_valley_battery` | 低容谷地电池 | `v1.0` | 基础 | 10s | 紫晶零件 x5 (30/min), 源石粉末 x10 (60/min) | 低容谷地电池 x1 (6/min) | - | - | - |
| `package_sc_valley_battery` | 中容谷地电池 | `v1.0` | 基础 | 10s | 铁制零件 x10 (60/min), 源石粉末 x15 (90/min) | 中容谷地电池 x1 (6/min) | - | - | - |
| `package_hc_valley_battery` | 高容谷地电池 | `v1.0` | 基础 | 10s | 钢制零件 x10 (60/min), 致密源石粉末 x15 (90/min) | 高容谷地电池 x1 (6/min) | - | - | - |
| `package_industrial_explosive` | 工业爆炸物 | `v1.0` | 基础 | 10s | 紫晶零件 x5 (30/min), 酮化灌木粉末 x1 (6/min) | 工业爆炸物 x1 (6/min) | - | - | - |
| `package_lc_wuling_battery` | 低容武陵电池 | `v1.0` | 基础 | 10s | 息壤 x5 (30/min), 致密源石粉末 x15 (90/min) | 低容武陵电池 x1 (6/min) | - | - | - |
| `package_jincao_drink` | 锦草软饮 | `v1.0` | 基础 | 10s | 铁制零件 x10 (60/min), 蓝铁瓶(锦草溶液) x5 (30/min) | 锦草软饮 x1 (6/min) | - | - | - |
| `package_yazhen_syringe` | 芽针针剂 | `v1.0` | 基础 | 10s | 铁制零件 x10 (60/min), 蓝铁瓶(芽针溶液) x5 (30/min) | 芽针针剂 x1 (6/min) | - | - | - |
| `package_sc_wuling_battery` | 中容武陵电池 | `v1.1` | 基础 | 10s | 壤晶 x5 (30/min), 致密源石粉末 x20 (120/min) | 中容武陵电池 x1 (6/min) | - | - | - |
| `package_jincao_tea` | 优质锦草软饮 | `v1.1` | 基础 | 10s | 赤铜零件 x10 (60/min), 赤铜瓶(锦草溶液) x5 (30/min) | 优质锦草软饮 x1 (6/min) | - | - | - |
| `package_yazhen_syringe_a` | 优质芽针针剂 | `v1.1` | 基础 | 10s | 赤铜零件 x10 (60/min), 赤铜瓶(芽针溶液) x5 (30/min) | 优质芽针针剂 x1 (6/min) | - | - | - |
| `package_filter_core` | 分离芯 | `v1.4` | 基础 | 2s | 赤铜耐压罐 x1 (30/min), 息壤 x1 (30/min) | 分离芯 x2 (60/min) | - | - | - |
| `package_hc_wuling_battery` | 高容武陵电池 | `v1.7` | 基础 | 10s | 衡息壤 x5 (30/min), 致密源石粉末 x20 (120/min) | 高容武陵电池 x1 (6/min) | - | - | - |
| `package_cupkg_luminarite_component` | 铜封明壤元件 | `v1.7` | 基础 | 10s | 明状赤铜零件 x10 (60/min), 明状息壤 x5 (30/min) | 铜封明壤元件 x5 (30/min) | - | - | - |
| `package_cupkg_heavy_ic` | 铜封重装组件 | `v1.7` | 基础 | 10s | 晦状赤铜零件 x15 (90/min), 重息壤 x2 (12/min) | 铜封重装组件 x5 (30/min) | - | - | - |
| `package_bright_cuprium_cube` | 辉铜能量块 | `v1.7` | 基础 | 10s | 辉铜零件 x5 (30/min), 致密源石粉末 x5 (30/min) | 辉铜能量块 x5 (30/min) | - | - | - |

## 研磨机（`grinding_unit`，7 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `grind_dense_originium_powder` | 致密源石粉末 | `v1.0` | 基础 | 2s | 源石粉末 x2 (60/min), 砂叶粉末 x1 (30/min) | 致密源石粉末 x1 (30/min) | - | - | - |
| `grind_dense_origocrust_powder` | 致密晶体粉末（研磨） | `v1.0` | 基础 | 2s | 晶体外壳粉末 x2 (60/min), 砂叶粉末 x1 (30/min) | 致密晶体粉末 x1 (30/min) | - | - | - |
| `grind_dense_carbon_powder` | 致密碳粉末 | `v1.0` | 基础 | 2s | 碳粉末 x2 (60/min), 砂叶粉末 x1 (30/min) | 致密碳粉末 x1 (30/min) | - | - | - |
| `grind_cryston_powder` | 高晶粉末 | `v1.0` | 基础 | 2s | 紫晶粉末 x2 (60/min), 砂叶粉末 x1 (30/min) | 高晶粉末 x1 (30/min) | - | - | - |
| `grind_dense_ferrium_powder` | 致密蓝铁粉末 | `v1.0` | 基础 | 2s | 蓝铁粉末 x2 (60/min), 砂叶粉末 x1 (30/min) | 致密蓝铁粉末 x1 (30/min) | - | - | - |
| `grind_ground_buckflower_powder` | 细磨荞花粉末 | `v1.0` | 基础 | 2s | 荞花粉末 x2 (60/min), 砂叶粉末 x1 (30/min) | 细磨荞花粉末 x1 (30/min) | - | - | - |
| `grind_ground_citrome_powder` | 细磨柑实粉末 | `v1.0` | 基础 | 2s | 柑实粉末 x2 (60/min), 砂叶粉末 x1 (30/min) | 细磨柑实粉末 x1 (30/min) | - | - | - |

## 反应池（`reactor_crucible`，8 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `mix_liquid_xiranite` | 液化息壤 | `v1.0` | 液体 | 2s | 息壤 x1 (30/min), 清水 x1 (30/min) | 液化息壤 x1 (30/min) | - | - | 扩容反应池 |
| `mix_jincao_solution` | 锦草溶液 | `v1.0` | 液体 | 2s | 锦草粉末 x1 (30/min), 清水 x1 (30/min) | 锦草溶液 x1 (30/min) | - | - | 扩容反应池 |
| `mix_yazhen_solution` | 芽针溶液 | `v1.0` | 液体 | 2s | 芽针粉末 x1 (30/min), 清水 x1 (30/min) | 芽针溶液 x1 (30/min) | - | - | 扩容反应池 |
| `mix_xircon_effluent` | 壤晶废液 | `v1.1` | 液体 | 2s | 液化息壤 x1 (30/min), 污水 x1 (30/min) | 壤晶废液 x1 (30/min), 惰性壤晶废液 x1 (30/min) | - | - | 扩容反应池 |
| `mix_xircon` | 壤晶 | `v1.1` | 液体 | 2s | 壤晶废液 x2 (60/min), 蓝铁粉末 x1 (30/min) | 壤晶 x1 (30/min), 污水 x1 (30/min) | - | - | 扩容反应池 |
| `mix_liquid_heavy_xiranite` | 液化重息壤 | `v1.2` | 液体 | 2s | 重息壤 x1 (30/min), 沉积酸 x1 (30/min) | 液化重息壤 x1 (30/min) | - | - | 扩容反应池 |
| `mix_cuprium_solution` | 赤铜溶液 | `v1.2` | 液体 | 2s | 赤铜粉末 x1 (30/min), 沉积酸 x1 (30/min) | 赤铜溶液 x1 (30/min) | - | - | 扩容反应池 |
| `mix_red_cuprium` | 赫铜块（反应池） | `v1.2` | 液体 | 2s | 赫铜溶液 x2 (60/min), 蓝铁粉末 x1 (30/min) | 赫铜块 x1 (30/min), 污水 x1 (30/min) | - | - | 扩容反应池 |

## 天有洪炉（`forge_of_the_sky`，3 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `xiranite_from_stabilized_carbon` | 息壤（稳定碳块） | `v1.0` | 液体 | 2s | 稳定碳块 x2 (60/min), 清水 x1 (30/min) | 息壤 x1 (30/min) | - | - | - |
| `forge_heavy_xiranite` | 重息壤 | `v1.2` | 液体 | 10s | 息壤 x10 (60/min), 壤晶废液 x5 (30/min) | 重息壤 x1 (6/min) | - | - | - |
| `xiranite_from_carbon` | 息壤（碳块·惰气） | `v1.4` | 液体 | 2s | 碳块 x1 (30/min), 清水 x1 (30/min) | 息壤 x1 (30/min) | - | 惰气环境 ×1（气体散布机） | - |

## 提纯机（`purification_unit`，7 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `purify_xircon_effluent` | 壤晶废液（提纯机） | `v1.2` | 液体 | 2s | 惰性壤晶废液 x4 (120/min) | 壤晶废液 x1 (30/min), 清水 x1 (30/min) | - | - | - |
| `purify_red_cuprium_solution` | 赫铜溶液（提纯机） | `v1.2` | 液体 | 2s | 赤铜溶液 x4 (120/min) | 赫铜溶液 x1 (30/min), 沉积酸 x1 (30/min) | - | - | - |
| `purify_gas_red_cuprium` | 气态赫铜（提纯机） | `v1.4` | 气体 | 2s | 气态赤铜 x2 (60/min), 分离芯 x2 (60/min) | 气态赫铜 x2 (60/min) | - | - | - |
| `purify_gas_red_cuprium_inert` | 气态赫铜（提纯机·惰气） | `v1.4` | 气体 | 2s | 气态赤铜 x2 (60/min), 分离芯 x1 (30/min) | 气态赫铜 x2 (60/min) | - | 惰气环境 ×1（气体散布机） | - |
| `purify_heavy_xiragen` | 重息壤气（提纯机） | `v1.4` | 气体 | 2s | 息壤气 x2 (60/min), 分离芯 x2 (60/min) | 重息壤气 x1 (30/min) | - | - | - |
| `purify_heavy_xiragen_inert` | 重息壤气（提纯机·惰气） | `v1.4` | 气体 | 2s | 息壤气 x2 (60/min), 分离芯 x1 (30/min) | 重息壤气 x1 (30/min) | - | 惰气环境 ×1（气体散布机） | - |
| `purify_clear_bright_cuprium_gas` | 清型辉铜气（提纯机） | `v1.7` | 气体 | 2s | 浊型辉铜气 x2 (60/min), 分离芯 x2 (60/min) | 清型辉铜气 x2 (60/min) | - | - | - |

## 固气转化机（`transmuting_unit_solid_gas`，16 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `xiranite_from_xiragen` | 息壤（固气转化机） | `v1.4` | 固体 | 2s | 息壤气 x1 (30/min) | 息壤 x1 (30/min) | 息壤气 6/min | - | - |
| `xiragen_from_xiranite` | 息壤气（固气转化机） | `v1.4` | 气体 | 2s | 息壤 x1 (30/min) | 息壤气 x1 (30/min) | 息壤气 6/min | - | - |
| `heavy_xiranite_from_gas` | 重息壤（固气转化机） | `v1.4` | 固体 | 10s | 重息壤气 x5 (30/min) | 重息壤 x2 (12/min) | 息壤气 6/min | - | - |
| `heavy_xiragen_from_solid` | 重息壤气（固气转化机） | `v1.4` | 气体 | 10s | 重息壤 x2 (12/min) | 重息壤气 x5 (30/min) | 息壤气 6/min | - | - |
| `cuprium_from_gas` | 赤铜块（固气转化机） | `v1.4` | 固体 | 2s | 气态赤铜 x1 (30/min) | 赤铜块 x2 (60/min) | 息壤气 6/min | - | - |
| `gas_cuprium_from_solid` | 气态赤铜（固气转化机） | `v1.4` | 气体 | 2s | 赤铜块 x2 (60/min) | 气态赤铜 x1 (30/min) | 息壤气 6/min | - | - |
| `red_cuprium_from_gas` | 赫铜块（固气转化机） | `v1.4` | 固体 | 2s | 气态赫铜 x2 (60/min) | 赫铜块 x1 (30/min) | 息壤气 6/min | - | - |
| `gas_red_cuprium_from_solid` | 气态赫铜（固气转化机） | `v1.4` | 气体 | 2s | 赫铜块 x1 (30/min) | 气态赫铜 x2 (60/min) | 息壤气 6/min | - | - |
| `scorched_cuprium_from_gas` | 灼铜块（固气转化机） | `v1.4` | 固体 | 2s | 气态灼铜 x1 (30/min) | 灼铜块 x1 (30/min) | 息壤气 6/min | - | - |
| `gas_scorched_cuprium_from_solid` | 气态灼铜（固气转化机） | `v1.4` | 气体 | 2s | 灼铜块 x1 (30/min) | 气态灼铜 x1 (30/min) | 息壤气 6/min | - | - |
| `equiranite_from_gas` | 衡息壤（固气转化机） | `v1.7` | 固体 | 2s | 气态衡息壤 x1 (30/min) | 衡息壤 x2 (60/min) | 息壤气 6/min | - | - |
| `gas_equiranite_from_solid` | 气态衡息壤（固气转化机） | `v1.7` | 气体 | 2s | 衡息壤 x2 (60/min) | 气态衡息壤 x1 (30/min) | 息壤气 6/min | - | - |
| `equprium_from_gas` | 衡铜（固气转化机） | `v1.7` | 固体 | 2s | 气态衡铜 x1 (30/min) | 衡铜 x2 (60/min) | 息壤气 6/min | - | - |
| `gas_equprium_from_solid` | 气态衡铜（固气转化机） | `v1.7` | 气体 | 2s | 衡铜 x2 (60/min) | 气态衡铜 x1 (30/min) | 息壤气 6/min | - | - |
| `bright_cuprium_from_gas` | 辉铜（固气转化机） | `v1.7` | 固体 | 2s | 清型辉铜气 x2 (60/min) | 辉铜 x2 (60/min) | 息壤气 6/min | - | - |
| `clear_bright_cuprium_gas_from_solid` | 清型辉铜气（固气转化机） | `v1.7` | 气体 | 2s | 辉铜 x2 (60/min) | 清型辉铜气 x2 (60/min) | 息壤气 6/min | - | - |

## 气体反应炉（`gas_reactor`，2 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `react_gas_scorched_cuprium` | 气态灼铜（酸气） | `v1.4` | 气体 | 2s | 气态赫铜 x2 (60/min), 息壤气 x1 (30/min) | 气态灼铜 x1 (30/min) | - | 酸气环境 ×1（气体散布机） | - |
| `react_bright_cuprium_gas` | 辉铜气（50% 清/浊期望） | `v1.7` | 气体 | 2s | 气态衡铜 x1 (30/min), 气态衡息壤 x1 (30/min) | 清型辉铜气 x1 (30/min), 浊型辉铜气 x1 (30/min) | - | - | - |

## 液气转化机（`transmuting_unit_fluid_gas`，12 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `transmute_water_from_steam` | 清水（液气转化机） | `v1.4` | 液体 | 2s | 水蒸气 x1 (30/min) | 清水 x1 (30/min) | 液化息壤 6/min | - | - |
| `transmute_steam_from_water` | 水蒸气（液气转化机） | `v1.4` | 气体 | 2s | 清水 x1 (30/min) | 水蒸气 x1 (30/min) | 液化息壤 6/min | - | - |
| `transmute_acid_from_acridgen` | 沉积酸（液气转化机） | `v1.4` | 液体 | 2s | 酸气 x1 (30/min) | 沉积酸 x1 (30/min) | 液化息壤 6/min | - | - |
| `transmute_acridgen_from_acid` | 酸气（液气转化机） | `v1.4` | 气体 | 2s | 沉积酸 x1 (30/min) | 酸气 x1 (30/min) | 液化息壤 6/min | - | - |
| `transmute_liquid_xiranite_from_xiragen` | 液化息壤（液气转化机） | `v1.4` | 液体 | 2s | 息壤气 x1 (30/min) | 液化息壤 x1 (30/min) | 液化息壤 6/min | - | - |
| `transmute_xiragen_from_liquid_xiranite` | 息壤气（液气转化机） | `v1.4` | 气体 | 2s | 液化息壤 x1 (30/min) | 息壤气 x1 (30/min) | 液化息壤 6/min | - | - |
| `transmute_liquid_heavy_xiranite_from_gas` | 液化重息壤（液气转化机） | `v1.4` | 液体 | 10s | 重息壤气 x5 (30/min) | 液化重息壤 x2 (12/min) | 液化息壤 6/min | - | - |
| `transmute_heavy_xiragen_from_liquid` | 重息壤气（液气转化机） | `v1.4` | 气体 | 10s | 液化重息壤 x2 (12/min) | 重息壤气 x5 (30/min) | 液化息壤 6/min | - | - |
| `transmute_cuprium_solution_from_gas` | 赤铜溶液（液气转化机） | `v1.4` | 液体 | 2s | 气态赤铜 x1 (30/min) | 赤铜溶液 x2 (60/min) | 液化息壤 6/min | - | - |
| `transmute_gas_cuprium_from_solution` | 气态赤铜（液气转化机） | `v1.4` | 气体 | 2s | 赤铜溶液 x2 (60/min) | 气态赤铜 x1 (30/min) | 液化息壤 6/min | - | - |
| `transmute_red_cuprium_solution_from_gas` | 赫铜溶液（液气转化机） | `v1.4` | 液体 | 2s | 气态赫铜 x1 (30/min) | 赫铜溶液 x1 (30/min) | 液化息壤 6/min | - | - |
| `transmute_gas_red_cuprium_from_solution` | 气态赫铜（液气转化机） | `v1.4` | 气体 | 2s | 赫铜溶液 x1 (30/min) | 气态赫铜 x1 (30/min) | 液化息壤 6/min | - | - |

## 平衡炉（`forge_of_equilibrium`，3 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `balance_red_cuprium` | 赫铜块（平衡炉） | `v1.7` | 基础 | 10s | 明状赤铜 x10 (60/min), 晦状赤铜 x10 (60/min) | 赫铜块 x5 (30/min) | - | - | - |
| `balance_heavy_xiranite` | 重息壤（平衡炉） | `v1.7` | 基础 | 10s | 明状息壤 x5 (30/min), 晦状息壤 x5 (30/min) | 重息壤 x2 (12/min) | - | - | - |
| `balance_bright_cuprium` | 辉铜（平衡炉） | `v1.7` | 基础 | 10s | 衡息壤 x10 (60/min), 衡铜 x10 (60/min) | 辉铜 x5 (30/min) | - | - | - |

## 热能池（`thermal_bank`，7 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `burn_originium_ore` | 发电（源矿） | `v1.0` | 基础 | 8s | 源矿 x1 (7.5/min) | - | - | - | - |
| `burn_lc_valley_battery` | 发电（低容谷地电池） | `v1.0` | 基础 | 40s | 低容谷地电池 x1 (1.5/min) | - | - | - | - |
| `burn_sc_valley_battery` | 发电（中容谷地电池） | `v1.0` | 基础 | 40s | 中容谷地电池 x1 (1.5/min) | - | - | - | - |
| `burn_hc_valley_battery` | 发电（高容谷地电池） | `v1.0` | 基础 | 40s | 高容谷地电池 x1 (1.5/min) | - | - | - | - |
| `burn_lc_wuling_battery` | 发电（低容武陵电池） | `v1.0` | 基础 | 40s | 低容武陵电池 x1 (1.5/min) | - | - | - | - |
| `burn_sc_wuling_battery` | 发电（中容武陵电池） | `v1.1` | 基础 | 40s | 中容武陵电池 x1 (1.5/min) | - | - | - | - |
| `burn_hc_wuling_battery` | 发电（高容武陵电池） | `v1.7` | 基础 | 40s | 高容武陵电池 x1 (1.5/min) | - | - | - | - |

## 气体散布机（`gas_dispersing_unit`，2 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `disperse_inergen` | 气体散布（惰气） | `v1.4` | 气体 | 10s | 惰气 x1 (6/min) | - | - | - | - |
| `disperse_acridgen` | 气体散布（酸气） | `v1.4` | 气体 | 10s | 酸气 x1 (6/min) | - | - | - | - |

## 明晦炉 / 分影明晦炉（`forge_of_luminance_bipolar`，1 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `run_forge_of_luminance` | 分影明晦炉投影维持 | `v1.7` | 气体 | 10s | 息壤气 x1 (6/min) | - | - | - | 明晦炉 |

## 1~4阶阵列·明（`array_light_t1` ~ `array_light_t4`，8 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `form_luminarite_t1` | 明状息壤（1阶阵列·明 20%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 明状息壤 x0.2 (1.2/min), 息壤 x0.8 (4.8/min) | - | 明投影 ×1（分影明晦炉） | - |
| `form_luminarite_t2` | 明状息壤（2阶阵列·明 40%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 明状息壤 x0.4 (2.4/min), 息壤 x0.6 (3.6/min) | - | 明投影 ×2（分影明晦炉） | - |
| `form_luminarite_t3` | 明状息壤（3阶阵列·明 60%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 明状息壤 x0.6 (3.6/min), 息壤 x0.4 (2.4/min) | - | 明投影 ×3（分影明晦炉） | - |
| `form_luminarite_t4` | 明状息壤（4阶阵列·明 100%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 明状息壤 x1 (6/min) | - | 明投影 ×4（分影明晦炉） | - |
| `form_cuprium_lumin_t1` | 明状赤铜（1阶阵列·明 20%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 明状赤铜 x0.2 (1.2/min), 赤铜块 x0.8 (4.8/min) | - | 明投影 ×1（分影明晦炉） | - |
| `form_cuprium_lumin_t2` | 明状赤铜（2阶阵列·明 40%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 明状赤铜 x0.4 (2.4/min), 赤铜块 x0.6 (3.6/min) | - | 明投影 ×2（分影明晦炉） | - |
| `form_cuprium_lumin_t3` | 明状赤铜（3阶阵列·明 60%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 明状赤铜 x0.6 (3.6/min), 赤铜块 x0.4 (2.4/min) | - | 明投影 ×3（分影明晦炉） | - |
| `form_cuprium_lumin_t4` | 明状赤铜（4阶阵列·明 100%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 明状赤铜 x1 (6/min) | - | 明投影 ×4（分影明晦炉） | - |

## 1~4阶阵列·晦（`array_dark_t1` ~ `array_dark_t4`，8 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `form_turbidarite_t1` | 晦状息壤（1阶阵列·晦 20%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 晦状息壤 x0.2 (1.2/min), 息壤 x0.8 (4.8/min) | - | 晦投影 ×1（分影明晦炉） | - |
| `form_turbidarite_t2` | 晦状息壤（2阶阵列·晦 40%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 晦状息壤 x0.4 (2.4/min), 息壤 x0.6 (3.6/min) | - | 晦投影 ×2（分影明晦炉） | - |
| `form_turbidarite_t3` | 晦状息壤（3阶阵列·晦 60%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 晦状息壤 x0.6 (3.6/min), 息壤 x0.4 (2.4/min) | - | 晦投影 ×3（分影明晦炉） | - |
| `form_turbidarite_t4` | 晦状息壤（4阶阵列·晦 100%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 晦状息壤 x1 (6/min) | - | 晦投影 ×4（分影明晦炉） | - |
| `form_cuprium_turbid_t1` | 晦状赤铜（1阶阵列·晦 20%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 晦状赤铜 x0.2 (1.2/min), 赤铜块 x0.8 (4.8/min) | - | 晦投影 ×1（分影明晦炉） | - |
| `form_cuprium_turbid_t2` | 晦状赤铜（2阶阵列·晦 40%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 晦状赤铜 x0.4 (2.4/min), 赤铜块 x0.6 (3.6/min) | - | 晦投影 ×2（分影明晦炉） | - |
| `form_cuprium_turbid_t3` | 晦状赤铜（3阶阵列·晦 60%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 晦状赤铜 x0.6 (3.6/min), 赤铜块 x0.4 (2.4/min) | - | 晦投影 ×3（分影明晦炉） | - |
| `form_cuprium_turbid_t4` | 晦状赤铜（4阶阵列·晦 100%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 晦状赤铜 x1 (6/min) | - | 晦投影 ×4（分影明晦炉） | - |

## 1阶阵列·衡（`array_equilibrium_t1`，2 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `form_equiranite_t1` | 衡息壤（1阶阵列·衡 40%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 衡息壤 x0.4 (2.4/min), 息壤 x0.6 (3.6/min) | - | 明+晦双投影 ×2（分影明晦炉） | - |
| `form_equprium_t1` | 衡铜（1阶阵列·衡 40%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 衡铜 x0.4 (2.4/min), 赤铜块 x0.6 (3.6/min) | - | 明+晦双投影 ×2（分影明晦炉） | - |

## 2阶阵列·衡（`array_equilibrium_t2`，2 条）

| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |
| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |
| `form_equiranite_t2` | 衡息壤（2阶阵列·衡 80%） | `v1.7` | 基础 | 10s | 息壤 x1 (6/min) | 衡息壤 x0.8 (4.8/min), 息壤 x0.2 (1.2/min) | - | 明+晦双投影 ×4（分影明晦炉） | - |
| `form_equprium_t2` | 衡铜（2阶阵列·衡 80%） | `v1.7` | 基础 | 10s | 赤铜块 x1 (6/min) | 衡铜 x0.8 (4.8/min), 赤铜块 x0.2 (1.2/min) | - | 明+晦双投影 ×4（分影明晦炉） | - |
