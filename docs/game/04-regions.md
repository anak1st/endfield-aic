# 地区预设与默认配方优先级参考表（`aic-data`）

> 本文档与 `crates/aic-data/src/regions/` 及 `crates/aic-data/src/recipes/priorities.rs` 一同由**人工维护核对**（不依赖自动生成）。地区按**先四号谷地、后武陵**排列，工业基地按游戏内**任务解锁顺序**排列，资源配额按当前最新版本最高上限录入。

## 一、默认配方优先级链（严格无环前向主干，运行时可自由覆盖）

> 仅收录稳态产线树中的合法前向路径（自动隔离粉末回炼与逆向气/液/固倒车路径），默认图无环由单元测试强制校验。
> 拆解机回流（如溶液瓶 → 空瓶 + 溶液）同样不进入默认候选链，默认仍由正向配方制造空瓶与溶液。

| 目标物品 | 优先级顺序（高 → 低） |
| :--- | :--- |
| 清水（`water_clean`） | 1. 抽清水（`pump_clean_water`） |
| 沉积酸（`acid_precipitation`） | 1. 抽沉积酸（`pump_precipitation_acid`） |
| 息壤气（`xiragen`） | 1. 采集息壤气（`extract_xiragen`） |
| 晶体外壳（`origocrust`） | 1. 晶体外壳（源矿）（`refine_origocrust_from_ore`） |
| 晶体外壳粉末（`origocrust_powder`） | 1. 晶体外壳粉末（精炼）（`refine_origocrust_powder`） → 2. 晶体外壳粉末（粉碎）（`shred_origocrust_powder`） |
| 致密晶体粉末（`origocrust_powder_dense`） | 1. 致密晶体粉末（精炼）（`refine_dense_origocrust_powder`） → 2. 致密晶体粉末（研磨）（`grind_dense_origocrust_powder`） |
| 紫晶纤维（`amethyst_fiber`） | 1. 紫晶纤维（紫晶矿）（`refine_amethyst_fiber`） |
| 蓝铁块（`ferrium`） | 1. 蓝铁块（蓝铁矿）（`refine_ferrium`） |
| 赤铜块（`cuprium`） | 1. 赤铜块（`refine_cuprium`） |
| 碳块（`carbon`） | 1. 碳块（锦草）（`refine_carbon_from_jincao`） → 2. 碳块（砂叶）（`refine_carbon_from_sandleaf`） → 3. 碳块（荞花）（`refine_carbon_from_buckflower`） → 4. 碳块（柑实）（`refine_carbon_from_citrome`） → 5. 碳块（芽针）（`refine_carbon_from_yazhen`） |
| 碳粉末（`carbon_powder`） | 1. 碳粉末（`shred_carbon_powder`） → 2. 碳粉末（锦草粉末）（`refine_carbon_powder_from_jincao`） → 3. 碳粉末（砂叶粉末）（`refine_carbon_powder_from_sandleaf`） → 4. 碳粉末（荞花粉末）（`refine_carbon_powder_from_buckflower`） → 5. 碳粉末（柑实粉末）（`refine_carbon_powder_from_citrome`） → 6. 碳粉末（芽针粉末）（`refine_carbon_powder_from_yazhen`） |
| 致密碳粉末（`carbon_powder_dense`） | 1. 致密碳粉末（`grind_dense_carbon_powder`） → 2. 致密碳粉末（细磨荞花）（`refine_dense_carbon_from_buckflower`） → 3. 致密碳粉末（细磨柑实）（`refine_dense_carbon_from_citrome`） |
| 息壤（`xiranite`） | 1. 息壤（碳块·惰气）（`xiranite_from_carbon`） → 2. 息壤（稳定碳块）（`xiranite_from_stabilized_carbon`） → 3. 息壤（固气转化机）（`xiranite_from_xiragen`） |
| 液化息壤（`xiranite_liquid`） | 1. 液化息壤（`mix_liquid_xiranite`） → 2. 液化息壤（液气转化机）（`transmute_liquid_xiranite_from_xiragen`） |
| 壤晶废液（`xircon_effluent`） | 1. 壤晶废液（提纯机）（`purify_xircon_effluent`） → 2. 壤晶废液（`mix_xircon_effluent`） |
| 重息壤（`xiranite_heavy`） | 1. 重息壤（平衡炉）（`balance_heavy_xiranite`） → 2. 重息壤（天有洪炉）（`forge_heavy_xiranite`） → 3. 重息壤（固气转化机）（`heavy_xiranite_from_gas`） |
| 液化重息壤（`xiranite_heavy_liquid`） | 1. 液化重息壤（`mix_liquid_heavy_xiranite`） |
| 重息壤气（`xiragen_heavy`） | 1. 重息壤气（提纯机·惰气）（`purify_heavy_xiragen_inert`） → 2. 重息壤气（提纯机）（`purify_heavy_xiragen`） |
| 赤铜溶液（`cuprium_solution`） | 1. 赤铜溶液（`mix_cuprium_solution`） |
| 气态赤铜（`cuprium_gas`） | 1. 气态赤铜（固气转化机）（`gas_cuprium_from_solid`） → 2. 气态赤铜（液气转化机）（`transmute_gas_cuprium_from_solution`） |
| 赫铜溶液（`cuprium_red_solution`） | 1. 赫铜溶液（提纯机）（`purify_red_cuprium_solution`） |
| 赫铜块（`cuprium_red`） | 1. 赫铜块（平衡炉）（`balance_red_cuprium`） → 2. 赫铜块（反应池）（`mix_red_cuprium`） |
| 气态赫铜（`cuprium_red_gas`） | 1. 气态赫铜（固气转化机）（`gas_red_cuprium_from_solid`） → 2. 气态赫铜（提纯机·惰气）（`purify_gas_red_cuprium_inert`） → 3. 气态赫铜（提纯机）（`purify_gas_red_cuprium`） → 4. 气态赫铜（液气转化机）（`transmute_gas_red_cuprium_from_solution`） |
| 气态灼铜（`cuprium_scorched_gas`） | 1. 气态灼铜（酸气）（`react_gas_scorched_cuprium`） |
| 明状息壤（`luminarite`） | 1. 明状息壤（4阶阵列·明 100%）（`form_luminarite_t4`） → 2. 明状息壤（3阶阵列·明 60%）（`form_luminarite_t3`） → 3. 明状息壤（2阶阵列·明 40%）（`form_luminarite_t2`） → 4. 明状息壤（1阶阵列·明 20%）（`form_luminarite_t1`） |
| 晦状息壤（`turbidarite`） | 1. 晦状息壤（4阶阵列·晦 100%）（`form_turbidarite_t4`） → 2. 晦状息壤（3阶阵列·晦 60%）（`form_turbidarite_t3`） → 3. 晦状息壤（2阶阵列·晦 40%）（`form_turbidarite_t2`） → 4. 晦状息壤（1阶阵列·晦 20%）（`form_turbidarite_t1`） |
| 衡息壤（`equiranite`） | 1. 衡息壤（1阶阵列·衡 40%）（`form_equiranite_t1`） → 2. 衡息壤（2阶阵列·衡 80%）（`form_equiranite_t2`） |
| 明状赤铜（`cuprium_lumin`） | 1. 明状赤铜（4阶阵列·明 100%）（`form_cuprium_lumin_t4`） → 2. 明状赤铜（3阶阵列·明 60%）（`form_cuprium_lumin_t3`） → 3. 明状赤铜（2阶阵列·明 40%）（`form_cuprium_lumin_t2`） → 4. 明状赤铜（1阶阵列·明 20%）（`form_cuprium_lumin_t1`） |
| 晦状赤铜（`cuprium_turbid`） | 1. 晦状赤铜（4阶阵列·晦 100%）（`form_cuprium_turbid_t4`） → 2. 晦状赤铜（3阶阵列·晦 60%）（`form_cuprium_turbid_t3`） → 3. 晦状赤铜（2阶阵列·晦 40%）（`form_cuprium_turbid_t2`） → 4. 晦状赤铜（1阶阵列·晦 20%）（`form_cuprium_turbid_t1`） |
| 衡铜（`equprium`） | 1. 衡铜（1阶阵列·衡 40%）（`form_equprium_t1`） → 2. 衡铜（2阶阵列·衡 80%）（`form_equprium_t2`） |
| 清型辉铜气（`cuprium_bright_gas_clear`） | 1. 清型辉铜气（提纯机）（`purify_clear_bright_cuprium_gas`） → 2. 辉铜气（50% 清/浊期望）（`react_bright_cuprium_gas`） |
| 辉铜（`cuprium_bright`） | 1. 辉铜（固气转化机）（`bright_cuprium_from_gas`） → 2. 辉铜（平衡炉）（`balance_bright_cuprium`） |
| 蓝铁瓶（`ferrium_bottle`） | 1. 蓝铁瓶（`mould_ferrium_bottle`） |
| 赤铜瓶（`cuprium_bottle`） | 1. 赤铜瓶（`mould_cuprium_bottle`） |
| 锦草溶液（`jincao_solution`） | 1. 锦草溶液（`mix_jincao_solution`） |
| 芽针溶液（`yazhen_solution`） | 1. 芽针溶液（`mix_yazhen_solution`） |

> 注：重息壤与气态赫铜的首选路线按两份资源最优毕业方案确定，与游戏 Wiki 默认配方表不同；游戏默认分别偏向固气转化机和提纯机·惰气。本项目规划默认采用能使毕业目标在地区资源上限内收敛的路线，仍可通过 `recipe_overrides` 覆盖。

## 二、地区预设与基地规格

### 四号谷地（`valley_iv`）

- **单项共享仓库上限**：`80000`
- **管道物流与流体/气体支持**：不支持（无管道与息壤系设备）

#### 资源供应上限

| 资源 | 上限速率 |
| :--- | ---: |
| 源矿（`originium_ore`） | 560/min |
| 紫晶矿（`amethyst_ore`） | 240/min |
| 蓝铁矿（`ferrium_ore`） | 1080/min |
| 赤铜矿（`cuprium_ore`） | 0/min |

#### 下辖工业基地规格（按任务解锁顺序）

> 主基地与副基地的基础工业建造能力基本一致，“主/副”仅作层级标记；核心差异在于网格尺寸、仓库存取线规格、地区能力与设备数量上限。

| 区域标识 (`zone`) | 区域名 (`zone_name`) | 建设点 (`name`) | 层级标记 | 解锁版本 | 网格尺寸 | 外圈 | 仓库存取线 |
| :--- | :--- | :--- | :--- | :--- | ---: | ---: | :--- |
| `hub` | 枢纽区 | 协议核心区 | 主基地 | `v1.0` | `70×70` | 5 | 界外全覆盖（北、西） |
| `pass` | 谷地通道 | 难民暂居处 | 副基地 | `v1.0` | `40×40` | 5 | 界外全覆盖（北） |
| `originium_park` | 源石研究园 | 基建前站 | 副基地 | `v1.0` | `40×40` | 5 | 界外全覆盖（北） |
| `power_plateau` | 供能高地 | 重建指挥部 | 副基地 | `v1.0` | `40×40` | 5 | 界外全覆盖（北） |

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

> 主基地与副基地的基础工业建造能力基本一致，“主/副”仅作层级标记；核心差异在于网格尺寸、仓库存取线规格、地区能力与设备数量上限。

| 区域标识 (`zone`) | 区域名 (`zone_name`) | 建设点 (`name`) | 层级标记 | 解锁版本 | 网格尺寸 | 外圈 | 仓库存取线 |
| :--- | :--- | :--- | :--- | :--- | ---: | ---: | :--- |
| `city` | 武陵城 | 协议核心区 | 主基地 | `v1.0` | `80×80` | 10 | 自建源桩(≤2) + 基段(≤25) |
| `jingyu_valley` | 景玉谷 | 天王坪援建点 | 副基地 | `v1.0` | `50×50` | 10 | 自建源桩(≤2) + 基段(≤12) |
| `shoudun` | 首墩 | 心脏修缮站 | 副基地 | `v1.1` | `50×50` | 10 | 自建源桩(≤2) + 基段(≤12) |
| `yinglongguan` | 应龙关 | 盈天台建设站 | 副基地 | `v1.4` | `50×50` | 10 | 自建源桩(≤2) + 基段(≤12) |
| `old_dam` | 旧水坝 | 旧水坝建设点 | 副基地 | `v1.7` | `65×65` | 10 | 自建源桩(≤3) + 基段(≤35) |

> 注：代码与布局文件统一使用 `(region, zone)` 定位（如 `wuling` + `yinglongguan`），同时保留 `zone_name`（区域名）与 `name`（建设点名）；v1.6 解锁的「武陵农用地」与「缘缘庄」仅限建造农田设施、无法建造传统工业设备，故不纳入工业基地列表。
>
> **仅文档记录的实机上限**：除武陵全区天有洪炉 `≤16` 台外，单基地设备总数/负载上限、地区设备白名单、武陵各基地的仓库存取线源桩/基段上限（见上表）以及管道物流功能件上限（实测参考：武陵城 `128`、景玉谷/首墩/应龙关 `64`、旧水坝 `96`）均不在引擎中作强制校验。当前只保留数值备忘，用于以后查阅。
