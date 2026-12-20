use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 重建供应端口的任务物品交付配方（共 3 条，每条只消耗一种物品）。
///
/// 三个任务物品各用独立缓存、独立进度结算；没有物品产出，交付结果由仿真
/// 记录到重建交付统计，不进入共享总仓。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::DeliverCupkgLuminariteComponent,
        name: "重建交付（铜封明壤元件）",
        kind: RecipeKind::Delivery,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::RebuildingSupplyPort, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::CupkgLuminariteComponent,
            amount: 5.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::DeliverCupkgHeavyIc,
        name: "重建交付（铜封重装组件）",
        kind: RecipeKind::Delivery,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::RebuildingSupplyPort, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::CupkgHeavyIc,
            amount: 5.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::DeliverCupriumBrightCube,
        name: "重建交付（辉铜能量块）",
        kind: RecipeKind::Delivery,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::RebuildingSupplyPort, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumBrightCube,
            amount: 10.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
