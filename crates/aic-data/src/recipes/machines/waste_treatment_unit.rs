use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 废料处理机配方（共 4 条，按版本 v1.1 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::TreatSewage,
        name: "废料处理（污水）",
        kind: RecipeKind::Disposal,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::WasteTreatmentUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Sewage,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::TreatXirconEffluent,
        name: "废料处理（壤晶废液）",
        kind: RecipeKind::Disposal,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::WasteTreatmentUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::XirconEffluent,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::TreatInertXirconEffluent,
        name: "废料处理（惰性壤晶废液）",
        kind: RecipeKind::Disposal,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::WasteTreatmentUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::XirconEffluentInert,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::TreatTurbidBrightCupriumGas,
        name: "废料处理（浊型辉铜气）",
        kind: RecipeKind::Disposal,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::WasteTreatmentUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumBrightGasTurbid,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
];
