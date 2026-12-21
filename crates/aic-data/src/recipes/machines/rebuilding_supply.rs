use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 重建供应端口的联合任务交付配方（每 10s 按 5 : 5 : 10 成套扣除共享缓存）。
///
/// 三种任务物品必须同时满足单周期数量才会一起扣除；缺少任意一种时本周期整体跳过，
/// 其余已达标的物品继续积压在共享缓存中，不进入地区共享总仓。
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::DeliverRebuildingSupply,
    name: "重建交付",
    kind: RecipeKind::Delivery,
    introduced_in: GameVersion::V1_7,
    buildings: RecipeBuildings::new(BuildingId::RebuildingSupplyPort, &[]),
    building_mode: Some(BuildingMode::Normal),
    duration_secs: 10.0,
    inputs: &[
        ItemAmount {
            item: ItemId::CupkgLuminariteComponent,
            amount: 5.0,
        },
        ItemAmount {
            item: ItemId::CupkgHeavyIc,
            amount: 5.0,
        },
        ItemAmount {
            item: ItemId::CupriumBrightCube,
            amount: 10.0,
        },
    ],
    outputs: &[],
    activation_inputs: &[],
    environment: None,
    formation: None,
}];
