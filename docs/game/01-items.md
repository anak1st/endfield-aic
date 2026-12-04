# 物品数据参考表（`aic-data`）

> 本文档与 `crates/aic-data/src/items/` 一同由**人工维护核对**（不依赖自动生成），按游戏内官方 4 大物品分类整理，当前共收录 **45** 项。调整物品数据时请同步更新对应 Rust 静态表与本文档。

## 自然资源（10 项）

| ID | 中文名 | 形态 | 堆叠上限 |
| :--- | :--- | :--- | ---: |
| `originium_ore` | 源矿 | 固态 | 50 |
| `ferrium_ore` | 蓝铁矿 | 固态 | 50 |
| `cuprium_ore` | 赤铜矿 | 固态 | 50 |
| `amethyst_ore` | 紫晶矿 | 固态 | 50 |
| `clean_water` | 清水 | 液态 | - |
| `precipitation_acid` | 沉积酸 | 液态 | - |
| `xiragen` | 息壤气 | 气态 | - |
| `inergen` | 惰气 | 气态 | - |
| `sandleaf` | 砂叶 | 固态 | 50 |
| `jincao` | 锦草 | 固态 | 50 |

## 工业产物（32 项）

| ID | 中文名 | 形态 | 堆叠上限 |
| :--- | :--- | :--- | ---: |
| `sewage` | 污水 | 液态 | - |
| `acridgen` | 酸气 | 气态 | - |
| `sandleaf_seed` | 砂叶种子 | 固态 | 50 |
| `sandleaf_powder` | 砂叶粉末 | 固态 | 50 |
| `jincao_seed` | 锦草种子 | 固态 | 50 |
| `originium_powder` | 源石粉末 | 固态 | 50 |
| `dense_originium_powder` | 致密源石粉末 | 固态 | 50 |
| `ferrium` | 蓝铁块 | 固态 | 50 |
| `ferrium_powder` | 蓝铁粉末 | 固态 | 50 |
| `cuprium` | 赤铜块 | 固态 | 50 |
| `cuprium_powder` | 赤铜粉末 | 固态 | 50 |
| `carbon` | 碳块 | 固态 | 50 |
| `carbon_powder` | 碳粉末 | 固态 | 50 |
| `dense_carbon_powder` | 致密碳粉末 | 固态 | 50 |
| `stabilized_carbon` | 稳定碳块 | 固态 | 50 |
| `xiranite` | 息壤 | 固态 | 50 |
| `liquid_xiranite` | 液化息壤 | 液态 | - |
| `heavy_xiranite` | 重息壤 | 固态 | 50 |
| `liquid_heavy_xiranite` | 液化重息壤 | 液态 | - |
| `xircon_effluent` | 壤晶废液 | 液态 | - |
| `inert_xircon_effluent` | 惰性壤晶废液 | 液态 | - |
| `xircon` | 壤晶 | 固态 | 50 |
| `luminarite` | 明状息壤 | 固态 | 50 |
| `turbidarite` | 晦状息壤 | 固态 | 50 |
| `equiranite` | 衡息壤 | 固态 | 50 |
| `lumin_cuprium` | 明状赤铜 | 固态 | 50 |
| `turbid_cuprium` | 晦状赤铜 | 固态 | 50 |
| `equprium` | 衡铜 | 固态 | 50 |
| `lumin_cuprium_part` | 明状赤铜零件 | 固态 | 50 |
| `turbid_cuprium_part` | 晦状赤铜零件 | 固态 | 50 |
| `cupkg_luminarite_component` | 铜封明壤元件 | 固态 | 50 |
| `cupkg_heavy_ic` | 铜封重装组件 | 固态 | 50 |

## 可用道具（3 项）

| ID | 中文名 | 形态 | 堆叠上限 |
| :--- | :--- | :--- | ---: |
| `lc_wuling_battery` | 低容武陵电池 | 固态 | 50 |
| `sc_wuling_battery` | 中容武陵电池 | 固态 | 50 |
| `hc_wuling_battery` | 高容武陵电池 | 固态 | 50 |

## 功能道具（0 项，预留）

> 对应 `crates/aic-data/src/items/functional_item.rs`，预留用于各地区调度券等功能性道具扩展。

