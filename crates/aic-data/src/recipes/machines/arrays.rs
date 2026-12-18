use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{
    FormationPhase, FormationRequirement, RecipeBuildings, RecipeDef, RecipeId, RecipeKind,
    formation_rule,
};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 明/晦/衡阵列直穿转化配方。
///
/// 周期、各阶产出与返料比例、投影单位均从 `FORMATION_RULES` 计算，
/// 本表只保留配方身份、阵列等级、执行建筑与转化前后物品。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::FormLuminariteT1,
        name: "明状息壤（1阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayLightT1, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Light).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 20,
                outputs: &[RecipeOutput {
                    item: ItemId::Luminarite,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 80,
                outputs: &[RecipeOutput {
                    item: ItemId::Xiranite,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Light,
            units: formation_rule(FormationPhase::Light).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormLuminariteT2,
        name: "明状息壤（2阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayLightT2, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Light).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::Luminarite,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::Xiranite,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Light,
            units: 2 * formation_rule(FormationPhase::Light).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormLuminariteT3,
        name: "明状息壤（3阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayLightT3, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Light).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::Luminarite,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::Xiranite,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Light,
            units: 3 * formation_rule(FormationPhase::Light).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormLuminariteT4,
        name: "明状息壤（4阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayLightT4, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Light).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 100,
            outputs: &[RecipeOutput {
                item: ItemId::Luminarite,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Light,
            units: 4 * formation_rule(FormationPhase::Light).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormTurbidariteT1,
        name: "晦状息壤（1阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayDarkT1, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Dark).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 20,
                outputs: &[RecipeOutput {
                    item: ItemId::Turbidarite,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 80,
                outputs: &[RecipeOutput {
                    item: ItemId::Xiranite,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Dark,
            units: formation_rule(FormationPhase::Dark).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormTurbidariteT2,
        name: "晦状息壤（2阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayDarkT2, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Dark).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::Turbidarite,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::Xiranite,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Dark,
            units: 2 * formation_rule(FormationPhase::Dark).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormTurbidariteT3,
        name: "晦状息壤（3阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayDarkT3, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Dark).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::Turbidarite,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::Xiranite,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Dark,
            units: 3 * formation_rule(FormationPhase::Dark).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormTurbidariteT4,
        name: "晦状息壤（4阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayDarkT4, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Dark).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 100,
            outputs: &[RecipeOutput {
                item: ItemId::Turbidarite,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Dark,
            units: 4 * formation_rule(FormationPhase::Dark).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEquiraniteT1,
        name: "衡息壤（1阶阵列·衡）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Equilibrium,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayEquilibriumT1, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Equilibrium).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::Equiranite,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::Xiranite,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Equilibrium,
            units: formation_rule(FormationPhase::Equilibrium).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEquiraniteT2,
        name: "衡息壤（2阶阵列·衡）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Equilibrium,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayEquilibriumT2, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Equilibrium).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 80,
                outputs: &[RecipeOutput {
                    item: ItemId::Equiranite,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 20,
                outputs: &[RecipeOutput {
                    item: ItemId::Xiranite,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Equilibrium,
            units: 2 * formation_rule(FormationPhase::Equilibrium).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumLuminT1,
        name: "明状赤铜（1阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayLightT1, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Light).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 20,
                outputs: &[RecipeOutput {
                    item: ItemId::CupriumLumin,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 80,
                outputs: &[RecipeOutput {
                    item: ItemId::Cuprium,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Light,
            units: formation_rule(FormationPhase::Light).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumLuminT2,
        name: "明状赤铜（2阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayLightT2, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Light).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::CupriumLumin,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::Cuprium,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Light,
            units: 2 * formation_rule(FormationPhase::Light).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumLuminT3,
        name: "明状赤铜（3阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayLightT3, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Light).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::CupriumLumin,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::Cuprium,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Light,
            units: 3 * formation_rule(FormationPhase::Light).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumLuminT4,
        name: "明状赤铜（4阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayLightT4, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Light).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 100,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumLumin,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Light,
            units: 4 * formation_rule(FormationPhase::Light).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumTurbidT1,
        name: "晦状赤铜（1阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayDarkT1, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Dark).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 20,
                outputs: &[RecipeOutput {
                    item: ItemId::CupriumTurbid,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 80,
                outputs: &[RecipeOutput {
                    item: ItemId::Cuprium,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Dark,
            units: formation_rule(FormationPhase::Dark).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumTurbidT2,
        name: "晦状赤铜（2阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayDarkT2, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Dark).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::CupriumTurbid,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::Cuprium,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Dark,
            units: 2 * formation_rule(FormationPhase::Dark).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumTurbidT3,
        name: "晦状赤铜（3阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayDarkT3, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Dark).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::CupriumTurbid,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::Cuprium,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Dark,
            units: 3 * formation_rule(FormationPhase::Dark).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumTurbidT4,
        name: "晦状赤铜（4阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayDarkT4, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Dark).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 100,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumTurbid,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Dark,
            units: 4 * formation_rule(FormationPhase::Dark).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEqupriumT1,
        name: "衡铜（1阶阵列·衡）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Equilibrium,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayEquilibriumT1, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Equilibrium).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 40,
                outputs: &[RecipeOutput {
                    item: ItemId::Equprium,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 60,
                outputs: &[RecipeOutput {
                    item: ItemId::Cuprium,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Equilibrium,
            units: formation_rule(FormationPhase::Equilibrium).formation_units_per_layer,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEqupriumT2,
        name: "衡铜（2阶阵列·衡）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Equilibrium,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ArrayEquilibriumT2, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: formation_rule(FormationPhase::Equilibrium).period_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            RecipeOutcome {
                weight: 80,
                outputs: &[RecipeOutput {
                    item: ItemId::Equprium,
                    amount: 1.0,
                    primary: true,
                }],
            },
            RecipeOutcome {
                weight: 20,
                outputs: &[RecipeOutput {
                    item: ItemId::Cuprium,
                    amount: 1.0,
                    primary: false,
                }],
            },
        ],
        activation_inputs: &[],
        environment: None,
        formation: Some(FormationRequirement {
            phase: FormationPhase::Equilibrium,
            units: 2 * formation_rule(FormationPhase::Equilibrium).formation_units_per_layer,
        }),
    },
];
