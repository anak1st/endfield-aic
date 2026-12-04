# 地区预设与默认配方优先级审查表（`aic-data`）

> 本文档由 `cargo run -p aic-cli -- data export-docs` 直接从 `crates/aic-data/src/regions/` 与 `crates/aic-data/src/recipes/priorities.rs` 导出（资源上限按当前最新版本最高配额录入）。

## 一、默认配方优先级链（运行时可自由覆盖）

| 目标物品 | 优先级顺序（高 → 低） |
| :--- | :--- |
| 碳块（`carbon`） | 1. 碳块（锦草）（`refine_carbon_from_jincao`） → 2. 碳块（砂叶）（`refine_carbon_from_sandleaf`） |
| 息壤（`xiranite`） | 1. 息壤（碳块·惰气）（`xiranite_from_carbon`） → 2. 息壤（稳定碳块）（`xiranite_from_stabilized_carbon`） → 3. 息壤（固气转化机）（`xiranite_from_xiragen`） |
| 重息壤（`heavy_xiranite`） | 1. 重息壤（平衡炉）（`balance_heavy_xiranite`） → 2. 重息壤（`forge_heavy_xiranite`） |
| 壤晶废液（`xircon_effluent`） | 1. 壤晶废液（提纯机）（`purify_xircon_effluent`） → 2. 壤晶废液（`mix_xircon_effluent`） |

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

