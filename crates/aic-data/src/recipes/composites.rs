//! 内置标准组合配方表。
//!
//! 组合配方由若干条原子配方按固定台数比例线性组合而成，
//! 其净输入、净产出与设备构成均由原子配方自动推导，不重复维护数值。

use crate::items::ItemId;
use crate::recipes::RecipeId;

/// 组合配方中的单条原子配方配比项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompositeMember {
    /// 成员原子配方标识。
    pub recipe: RecipeId,
    /// 单个组合单位包含的该原子配方理论台数。
    pub machines: f64,
}

/// 内置组合配方静态定义。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompositeRecipeDef {
    /// 组合配方唯一英文标识（`snake_case`）。
    pub id: &'static str,
    /// 组合配方中文展示名。
    pub name: &'static str,
    /// 该组合配方作为默认候选时对应的主产出物品。
    pub primary_output: ItemId,
    /// 成员原子配方及台数比例列表。
    pub members: &'static [CompositeMember],
}

/// 内置默认组合配方列表（按先四号谷地、后武陵顺序排列）。
pub const COMPOSITE_RECIPES: &[CompositeRecipeDef] = &[
    // ==================== 四号谷地：旱地作物自循环（种植机 x2 + 采种机 x1 → 净产 30/min） ====================
    CompositeRecipeDef {
        id: "sandleaf_loop",
        name: "砂叶自循环",
        primary_output: ItemId::Sandleaf,
        members: &[
            CompositeMember {
                recipe: RecipeId::PlantSandleaf,
                machines: 2.0,
            },
            CompositeMember {
                recipe: RecipeId::PickSandleafSeed,
                machines: 1.0,
            },
        ],
    },
    CompositeRecipeDef {
        id: "buckflower_loop",
        name: "荞花自循环",
        primary_output: ItemId::Buckflower,
        members: &[
            CompositeMember {
                recipe: RecipeId::PlantBuckflower,
                machines: 2.0,
            },
            CompositeMember {
                recipe: RecipeId::PickBuckflowerSeed,
                machines: 1.0,
            },
        ],
    },
    CompositeRecipeDef {
        id: "citrome_loop",
        name: "柑实自循环",
        primary_output: ItemId::Citrome,
        members: &[
            CompositeMember {
                recipe: RecipeId::PlantCitrome,
                machines: 2.0,
            },
            CompositeMember {
                recipe: RecipeId::PickCitromeSeed,
                machines: 1.0,
            },
        ],
    },
    CompositeRecipeDef {
        id: "aketine_loop",
        name: "酮化灌木自循环",
        primary_output: ItemId::Aketine,
        members: &[
            CompositeMember {
                recipe: RecipeId::PlantAketine,
                machines: 2.0,
            },
            CompositeMember {
                recipe: RecipeId::PickAketineSeed,
                machines: 1.0,
            },
        ],
    },
    // ==================== 武陵：水培作物自循环（种植机 x1 + 采种机 x1 + 30 清水 → 净产 30/min） ====================
    CompositeRecipeDef {
        id: "jincao_loop",
        name: "锦草自循环",
        primary_output: ItemId::Jincao,
        members: &[
            CompositeMember {
                recipe: RecipeId::PlantJincao,
                machines: 1.0,
            },
            CompositeMember {
                recipe: RecipeId::PickJincaoSeed,
                machines: 1.0,
            },
        ],
    },
    CompositeRecipeDef {
        id: "yazhen_loop",
        name: "芽针自循环",
        primary_output: ItemId::Yazhen,
        members: &[
            CompositeMember {
                recipe: RecipeId::PlantYazhen,
                machines: 1.0,
            },
            CompositeMember {
                recipe: RecipeId::PickYazhenSeed,
                machines: 1.0,
            },
        ],
    },
    // ==================== 武陵：主产 + 副产提纯闭环 ====================
    CompositeRecipeDef {
        id: "xircon_effluent_loop",
        name: "壤晶废液（提纯闭环）",
        primary_output: ItemId::XirconEffluent,
        members: &[
            CompositeMember {
                recipe: RecipeId::MixXirconEffluent,
                machines: 4.0,
            },
            CompositeMember {
                recipe: RecipeId::PurifyXirconEffluent,
                machines: 1.0,
            },
        ],
    },
    CompositeRecipeDef {
        id: "clear_bright_cuprium_gas_loop",
        name: "清型辉铜气（气反+提纯）",
        primary_output: ItemId::ClearBrightCupriumGas,
        members: &[
            CompositeMember {
                recipe: RecipeId::ReactBrightCupriumGas,
                machines: 2.0,
            },
            CompositeMember {
                recipe: RecipeId::PurifyClearBrightCupriumGas,
                machines: 1.0,
            },
        ],
    },
];
