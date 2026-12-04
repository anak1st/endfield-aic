# 地区预设与默认配方优先级参考表（`aic-data`）

> 本文档与 `crates/aic-data/src/regions/` 及 `crates/aic-data/src/recipes/priorities.rs` 一同由**人工维护核对**（不依赖自动生成）。地区按**先四号谷地、后武陵**排列，工业基地按游戏内**任务解锁顺序**排列，资源配额按当前最新版本最高上限录入。

## 一、默认配方优先级链（运行时可自由覆盖，共 28 项）

| 目标物品 | 优先级顺序（高 → 低） |
| :--- | :--- |
| 清水（`clean_water`） | 1. 抽清水（`pump_clean_water`） → 2. 清水（液气转化机）（`transmute_water_from_steam`） |
| 沉积酸（`precipitation_acid`） | 1. 抽沉积酸（`pump_precipitation_acid`） → 2. 沉积酸（液气转化机）（`transmute_acid_from_acridgen`） |
| 息壤气（`xiragen`） | 1. 采集息壤气（`extract_xiragen`） → 2. 息壤气（固气转化机）（`xiragen_from_xiranite`） → 3. 息壤气（液气转化机）（`transmute_xiragen_from_liquid_xiranite`） |
| 晶体外壳（`origocrust`） | 1. 晶体外壳（源矿）（`refine_origocrust_from_ore`） → 2. 晶体外壳（晶体粉末）（`refine_origocrust_from_powder`） |
| 晶体外壳粉末（`origocrust_powder`） | 1. 晶体外壳粉末（精炼）（`refine_origocrust_powder`） → 2. 晶体外壳粉末（粉碎）（`shred_origocrust_powder`） |
| 致密晶体粉末（`dense_origocrust_powder`） | 1. 致密晶体粉末（精炼）（`refine_dense_origocrust_powder`） → 2. 致密晶体粉末（研磨）（`grind_dense_origocrust_powder`） |
| 紫晶纤维（`amethyst_fiber`） | 1. 紫晶纤维（紫晶矿）（`refine_amethyst_fiber`） → 2. 紫晶纤维（紫晶粉末）（`refine_amethyst_fiber_from_powder`） |
| 蓝铁块（`ferrium`） | 1. 蓝铁块（蓝铁矿）（`refine_ferrium`） → 2. 蓝铁块（蓝铁粉末）（`refine_ferrium_from_powder`） |
| 赤铜块（`cuprium`） | 1. 赤铜块（`refine_cuprium`） → 2. 赤铜块（固气转化机）（`cuprium_from_gas`） |
| 碳块（`carbon`） | 1. 碳块（锦草）（`refine_carbon_from_jincao`） → 2. 碳块（砂叶）（`refine_carbon_from_sandleaf`） → 3. 碳块（荞花）（`refine_carbon_from_buckflower`） → 4. 碳块（柑实）（`refine_carbon_from_citrome`） → 5. 碳块（芽针）（`refine_carbon_from_yazhen`） |
| 碳粉末（`carbon_powder`） | 1. 碳粉末（`shred_carbon_powder`） → 2. 碳粉末（锦草粉末）（`refine_carbon_powder_from_jincao`） → 3. 碳粉末（砂叶粉末）（`refine_carbon_powder_from_sandleaf`） → 4. 碳粉末（荞花粉末）（`refine_carbon_powder_from_buckflower`） → 5. 碳粉末（柑实粉末）（`refine_carbon_powder_from_citrome`） → 6. 碳粉末（芽针粉末）（`refine_carbon_powder_from_yazhen`） |
| 致密碳粉末（`dense_carbon_powder`） | 1. 致密碳粉末（`grind_dense_carbon_powder`） → 2. 致密碳粉末（细磨荞花）（`refine_dense_carbon_from_buckflower`） → 3. 致密碳粉末（细磨柑实）（`refine_dense_carbon_from_citrome`） |
| 息壤（`xiranite`） | 1. 息壤（碳块·惰气）（`xiranite_from_carbon`） → 2. 息壤（稳定碳块）（`xiranite_from_stabilized_carbon`） → 3. 息壤（固气转化机）（`xiranite_from_xiragen`） |
| 液化息壤（`liquid_xiranite`） | 1. 液化息壤（`mix_liquid_xiranite`） → 2. 液化息壤（液气转化机）（`transmute_liquid_xiranite_from_xiragen`） |
| 壤晶废液（`xircon_effluent`） | 1. 壤晶废液（提纯机）（`purify_xircon_effluent`） → 2. 壤晶废液（`mix_xircon_effluent`） |
| 重息壤（`heavy_xiranite`） | 1. 重息壤（平衡炉）（`balance_heavy_xiranite`） → 2. 重息壤（`forge_heavy_xiranite`） → 3. 重息壤（固气转化机）（`heavy_xiranite_from_gas`） |
| 液化重息壤（`liquid_heavy_xiranite`） | 1. 液化重息壤（`mix_liquid_heavy_xiranite`） → 2. 液化重息壤（液气转化机）（`transmute_liquid_heavy_xiranite_from_gas`） |
| 重息壤气（`heavy_xiragen`） | 1. 重息壤气（提纯机·惰气）（`purify_heavy_xiragen_inert`） → 2. 重息壤气（提纯机）（`purify_heavy_xiragen`） → 3. 重息壤气（固气转化机）（`heavy_xiragen_from_solid`） → 4. 重息壤气（液气转化机）（`transmute_heavy_xiragen_from_liquid`） |
| 赤铜溶液（`cuprium_solution`） | 1. 赤铜溶液（`mix_cuprium_solution`） → 2. 赤铜溶液（液气转化机）（`transmute_cuprium_solution_from_gas`） |
| 气态赤铜（`gas_cuprium`） | 1. 气态赤铜（固气转化机）（`gas_cuprium_from_solid`） → 2. 气态赤铜（液气转化机）（`transmute_gas_cuprium_from_solution`） |
| 赫铜溶液（`red_cuprium_solution`） | 1. 赫铜溶液（提纯机）（`purify_red_cuprium_solution`） → 2. 赫铜溶液（液气转化机）（`transmute_red_cuprium_solution_from_gas`） |
| 气态赫铜（`gas_red_cuprium`） | 1. 气态赫铜（提纯机·惰气）（`purify_gas_red_cuprium_inert`） → 2. 气态赫铜（提纯机）（`purify_gas_red_cuprium`） → 3. 气态赫铜（液气转化机）（`transmute_gas_red_cuprium_from_solution`） → 4. 气态赫铜（固气转化机）（`gas_red_cuprium_from_solid`） |
| 赫铜块（`red_cuprium`） | 1. 赫铜块（平衡炉）（`balance_red_cuprium`） → 2. 赫铜块（固气转化机）（`red_cuprium_from_gas`） → 3. 赫铜块（反应池）（`mix_red_cuprium`） |
| 气态灼铜（`gas_scorched_cuprium`） | 1. 气态灼铜（酸气）（`react_gas_scorched_cuprium`） → 2. 气态灼铜（固气转化机）（`gas_scorched_cuprium_from_solid`） |
| 衡息壤（`equiranite`） | 1. 衡息壤（2阶阵列·衡 80%）（`form_equiranite_t2`） → 2. 衡息壤（固气转化机）（`equiranite_from_gas`） |
| 衡铜（`equprium`） | 1. 衡铜（2阶阵列·衡 80%）（`form_equprium_t2`） → 2. 衡铜（固气转化机）（`equprium_from_gas`） |
| 清型辉铜气（`clear_bright_cuprium_gas`） | 1. 清型辉铜气（提纯机）（`purify_clear_bright_cuprium_gas`） → 2. 辉铜气（50% 清/浊期望）（`react_bright_cuprium_gas`） → 3. 清型辉铜气（固气转化机）（`clear_bright_cuprium_gas_from_solid`） |
| 辉铜（`bright_cuprium`） | 1. 辉铜（平衡炉）（`balance_bright_cuprium`） → 2. 辉铜（固气转化机）（`bright_cuprium_from_gas`） |

## 二、地区预设与基地规格

### 四号谷地（`valley_iv`）

- **单项共享仓库上限**：`90000`
- **管道物流与流体/气体支持**：不支持（无管道与息壤系设备）

#### 资源供应上限

| 资源 | 上限速率 |
| :--- | ---: |
| 源矿（`originium_ore`） | 560/min |
| 紫晶矿（`amethyst_ore`） | 240/min |
| 蓝铁矿（`ferrium_ore`） | 1080/min |
| 赤铜矿（`cuprium_ore`） | 0/min |

#### 下辖工业基地规格（按任务解锁顺序）

> 主基地与副基地的基础工业建造能力基本一致，“主/副”仅作层级标记；核心差异在于网格尺寸、仓库存取线规格、地区能力、管道上限与设备数量上限。

| 基地 ID | 名称 | 层级标记 | 解锁版本 | 网格尺寸 | 外圈 | 仓库存取线 | 管道上限 | 单基地设备上限 |
| :--- | :--- | :--- | :--- | ---: | ---: | :--- | ---: | :--- |
| `valley_iv_protocol_core` | 协议核心区 | 主基地 | `v1.0` | `70×70` | 5 | 界外全覆盖（北、西） | - | - |
| `valley_iv_refugee_shelter` | 难民暂居处 | 副基地 | `v1.0` | `40×40` | 5 | 界外全覆盖（北） | - | - |
| `valley_iv_infra_outpost` | 基建前站 | 副基地 | `v1.0` | `40×40` | 5 | 界外全覆盖（北） | - | - |
| `valley_iv_rebuilt_command` | 重建指挥部 | 副基地 | `v1.0` | `40×40` | 5 | 界外全覆盖（北） | - | - |

### 武陵（`wuling`）

- **单项共享仓库上限**：`90000`
- **管道物流与流体/气体支持**：支持
- **全区设备数量上限**：天有洪炉 ≤ 16 台

#### 资源供应上限

| 资源 | 上限速率 |
| :--- | ---: |
| 源矿（`originium_ore`） | 600/min |
| 赤铜矿（`cuprium_ore`） | 600/min |
| 蓝铁矿（`ferrium_ore`） | 120/min |
| 紫晶矿（`amethyst_ore`） | 0/min |
| 息壤气（`xiragen`） | 340/min |
| 惰气（`inergen`） | 540/min |

#### 下辖工业基地规格（按任务解锁顺序）

> 主基地与副基地的基础工业建造能力基本一致，“主/副”仅作层级标记；核心差异在于网格尺寸、仓库存取线规格、地区能力、管道上限与设备数量上限。

| 基地 ID | 名称 | 层级标记 | 解锁版本 | 网格尺寸 | 外圈 | 仓库存取线 | 管道上限 | 单基地设备上限 |
| :--- | :--- | :--- | :--- | ---: | ---: | :--- | ---: | :--- |
| `wuling_protocol_core` | 协议核心区 | 主基地 | `v1.0` | `80×80` | 10 | 自建源桩(≤2) + 基段(≤25) | 128 | - |
| `wuling_tianwangping_aid` | 天王坪援建点 | 副基地 | `v1.0` | `50×50` | 10 | 自建源桩(≤2) + 基段(≤12) | 64 | - |
| `wuling_heart_repair_station` | 心脏修缮站 | 副基地 | `v1.1` | `50×50` | 10 | 自建源桩(≤2) + 基段(≤12) | 64 | - |
| `wuling_yingtiantai_station` | 盈天台建设站 | 副基地 | `v1.4` | `50×50` | 10 | 自建源桩(≤2) + 基段(≤12) | 64 | - |
| `wuling_old_dam_site` | 旧水坝建设点 | 副基地 | `v1.7` | `65×65` | 10 | 自建源桩(≤3) + 基段(≤35) | 96 | - |

> 注：v1.6 解锁的「武陵农用地」与「缘缘庄」仅限建造农田设施、无法建造传统工业设备，故不纳入工业基地列表；「旧水坝建设点」的源桩/基段上限（`3 / 35`）与管道上限（`96`）按实测核定值如实记录。

