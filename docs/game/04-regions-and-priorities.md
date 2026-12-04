# 地区预设与默认配方优先级审查表（`aic-data`）

> 本文档由 `cargo run -p aic-cli -- data export-docs` 直接从 `regions.rs` 与 `priorities.rs` 导出（资源上限按当前最新版本最高配额录入）。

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

#### 资源供应上限

| 资源 | 上限速率 |
| :--- | ---: |
| 源矿（`originium_ore`） | 560/min |
| 紫晶矿（`amethyst_ore`） | 240/min |
| 蓝铁矿（`ferrium_ore`） | 1080/min |
| 赤铜矿（`cuprium_ore`） | 0/min |

#### 下辖基地边界

| 基地 ID | 名称 | 网格尺寸 | 外圈宽度 | 管道物流上限 |
| :--- | :--- | ---: | ---: | ---: |
| `valley_iv_protocol_core` | 四号谷地协议核心区 | `72×72` | 8 | - |

### 武陵（`wuling`）

- **单项共享仓库上限**：`90000`
- **设备数量上限**：天有洪炉 ≤ 16 台

#### 资源供应上限

| 资源 | 上限速率 |
| :--- | ---: |
| 源矿（`originium_ore`） | 600/min |
| 赤铜矿（`cuprium_ore`） | 600/min |
| 蓝铁矿（`ferrium_ore`） | 120/min |
| 紫晶矿（`amethyst_ore`） | 0/min |
| 息壤气（`xiragen`） | 340/min |
| 惰气（`inergen`） | 540/min |

#### 下辖基地边界

| 基地 ID | 名称 | 网格尺寸 | 外圈宽度 | 管道物流上限 |
| :--- | :--- | ---: | ---: | ---: |
| `wuling_protocol_core` | 协议核心区 | `80×80` | 10 | 128 |
| `wuling_tianwangping_aid` | 天王坪援建点 | `50×50` | 10 | 64 |
| `wuling_heart_repair_station` | 心脏修缮站 | `50×50` | 10 | 64 |
| `wuling_yingtiantai_station` | 盈天台建设站 | `50×50` | 10 | 64 |
| `wuling_old_dam_site` | 旧水坝建设点 | `65×65` | 10 | 64 |
| `wuling_agricultural_land` | 武陵农用地 | `44×44` | 20 | - |
| `wuling_yuanyuan_zhuang` | 缘缘庄 | `38×38` | 20 | - |

