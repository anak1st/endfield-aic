//! 物品静态表的编译期辅助构造器。

use crate::items::{FuelSpec, ItemCategory, ItemDef, ItemForm, ItemId};

/// 构造固态物品定义（默认单格堆叠上限 50）。
pub(crate) const fn solid(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        form: ItemForm::Solid { stack: 50 },
        category,
        fuel: None,
    }
}

/// 构造可燃烧固态燃料物品定义（默认单格堆叠上限 50）。
pub(crate) const fn solid_fuel(
    id: ItemId,
    name: &'static str,
    category: ItemCategory,
    power_w: u32,
    burn_secs: u32,
) -> ItemDef {
    ItemDef {
        id,
        name,
        form: ItemForm::Solid { stack: 50 },
        category,
        fuel: Some(FuelSpec { power_w, burn_secs }),
    }
}

/// 构造液态物品定义（走管道，无堆叠上限）。
pub(crate) const fn liquid(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        form: ItemForm::Liquid,
        category,
        fuel: None,
    }
}

/// 构造气态物品定义（走管道，无堆叠上限）。
pub(crate) const fn gas(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        form: ItemForm::Gas,
        category,
        fuel: None,
    }
}
