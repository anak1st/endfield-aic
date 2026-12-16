//! 物品静态表的编译期辅助构造器。

use crate::items::{FuelSpec, ItemCategory, ItemDef, ItemId, ItemMatter};

/// 各类可燃烧物品的唯一燃料参数表；热能池配方也直接引用这些常量。
pub(crate) const FUEL_ORIGINIUM_ORE: FuelSpec = FuelSpec {
    power_w: 50,
    burn_secs: 8,
};
pub(crate) const FUEL_BATTERY_VALLEY_LC: FuelSpec = FuelSpec {
    power_w: 220,
    burn_secs: 40,
};
pub(crate) const FUEL_BATTERY_VALLEY_SC: FuelSpec = FuelSpec {
    power_w: 420,
    burn_secs: 40,
};
pub(crate) const FUEL_BATTERY_VALLEY_HC: FuelSpec = FuelSpec {
    power_w: 1100,
    burn_secs: 40,
};
pub(crate) const FUEL_BATTERY_WULING_LC: FuelSpec = FuelSpec {
    power_w: 1600,
    burn_secs: 40,
};
pub(crate) const FUEL_BATTERY_WULING_SC: FuelSpec = FuelSpec {
    power_w: 3200,
    burn_secs: 40,
};
pub(crate) const FUEL_BATTERY_WULING_HC: FuelSpec = FuelSpec {
    power_w: 6400,
    burn_secs: 40,
};

/// 构造固态物品定义。
pub(crate) const fn solid(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Solid,
        category,
        fuel: None,
    }
}

/// 构造可燃烧固态燃料物品定义。
pub(crate) const fn solid_fuel(
    id: ItemId,
    name: &'static str,
    category: ItemCategory,
    fuel: FuelSpec,
) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Solid,
        category,
        fuel: Some(fuel),
    }
}

/// 构造液态物品定义。
pub(crate) const fn liquid(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Liquid,
        category,
        fuel: None,
    }
}

/// 构造气态物品定义。
pub(crate) const fn gas(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Gas,
        category,
        fuel: None,
    }
}
