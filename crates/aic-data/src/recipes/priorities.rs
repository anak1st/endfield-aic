//! 多配方物品的显式默认配方优先级表。
//!
//! 优先级**完全在此处显式定义**，绝不依赖 `GameVersion` 或注册顺序进行隐式推断；
//! 运行时可通过 `aic-planner` 请求参数自由覆盖、重排或禁用任意配方。

use crate::items::ItemId;
use crate::recipes::{PriorityRule, RecipeId};

/// 内置默认配方优先级链（顺序由高到低）。
pub const DEFAULT_PRIORITIES: &[PriorityRule] = &[
    // 源头流体/气体：优先使用泵/收集泵直采，次选相态转化。
    PriorityRule {
        item: ItemId::CleanWater,
        recipes: &[RecipeId::PumpCleanWater, RecipeId::TransmuteWaterFromSteam],
    },
    PriorityRule {
        item: ItemId::PrecipitationAcid,
        recipes: &[
            RecipeId::PumpPrecipitationAcid,
            RecipeId::TransmuteAcidFromAcridgen,
        ],
    },
    PriorityRule {
        item: ItemId::Xiragen,
        recipes: &[
            RecipeId::ExtractXiragen,
            RecipeId::XiragenFromXiranite,
            RecipeId::TransmuteXiragenFromLiquidXiranite,
        ],
    },
    // 基础矿物冶炼：优先从原矿直炼，避免反向走粉末回炼或气固回流死循环。
    PriorityRule {
        item: ItemId::Origocrust,
        recipes: &[
            RecipeId::RefineOrigocrustFromOre,
            RecipeId::RefineOrigocrustFromPowder,
        ],
    },
    PriorityRule {
        item: ItemId::OrigocrustPowder,
        recipes: &[
            RecipeId::RefineOrigocrustPowder,
            RecipeId::ShredOrigocrustPowder,
        ],
    },
    PriorityRule {
        item: ItemId::DenseOrigocrustPowder,
        recipes: &[
            RecipeId::RefineDenseOrigocrustPowder,
            RecipeId::GrindDenseOrigocrustPowder,
        ],
    },
    PriorityRule {
        item: ItemId::AmethystFiber,
        recipes: &[
            RecipeId::RefineAmethystFiber,
            RecipeId::RefineAmethystFiberFromPowder,
        ],
    },
    PriorityRule {
        item: ItemId::Ferrium,
        recipes: &[RecipeId::RefineFerrium, RecipeId::RefineFerriumFromPowder],
    },
    PriorityRule {
        item: ItemId::Cuprium,
        recipes: &[RecipeId::RefineCuprium, RecipeId::CupriumFromGas],
    },
    // 碳块/碳粉末/致密碳粉末：武陵优先水培锦草（高产率），四号谷地自动剪枝水培路线后落到砂叶。
    PriorityRule {
        item: ItemId::Carbon,
        recipes: &[
            RecipeId::RefineCarbonFromJincao,
            RecipeId::RefineCarbonFromSandleaf,
            RecipeId::RefineCarbonFromBuckflower,
            RecipeId::RefineCarbonFromCitrome,
            RecipeId::RefineCarbonFromYazhen,
        ],
    },
    PriorityRule {
        item: ItemId::CarbonPowder,
        recipes: &[
            RecipeId::ShredCarbonPowder,
            RecipeId::RefineCarbonPowderFromJincao,
            RecipeId::RefineCarbonPowderFromSandleaf,
            RecipeId::RefineCarbonPowderFromBuckflower,
            RecipeId::RefineCarbonPowderFromCitrome,
            RecipeId::RefineCarbonPowderFromYazhen,
        ],
    },
    PriorityRule {
        item: ItemId::DenseCarbonPowder,
        recipes: &[
            RecipeId::GrindDenseCarbonPowder,
            RecipeId::RefineDenseCarbonFromBuckflower,
            RecipeId::RefineDenseCarbonFromCitrome,
        ],
    },
    // 息壤：优先拉满天有洪炉（优先碳块+惰气环境，次选稳定碳块），
    // 触发地区天有洪炉台数上限后的剩余缺口再由固气转化机补足。
    PriorityRule {
        item: ItemId::Xiranite,
        recipes: &[
            RecipeId::XiraniteFromCarbon,
            RecipeId::XiraniteFromStabilizedCarbon,
            RecipeId::XiraniteFromXiragen,
        ],
    },
    PriorityRule {
        item: ItemId::LiquidXiranite,
        recipes: &[
            RecipeId::MixLiquidXiranite,
            RecipeId::TransmuteLiquidXiraniteFromXiragen,
        ],
    },
    // 壤晶废液：优先用提纯机回收惰性壤晶废液副产物，不足部分再用反应池新鲜合成。
    PriorityRule {
        item: ItemId::XirconEffluent,
        recipes: &[RecipeId::PurifyXirconEffluent, RecipeId::MixXirconEffluent],
    },
    // 重息壤：优先走平衡炉路线，次选天有洪炉直产，末选固气转化机。
    PriorityRule {
        item: ItemId::HeavyXiranite,
        recipes: &[
            RecipeId::BalanceHeavyXiranite,
            RecipeId::ForgeHeavyXiranite,
            RecipeId::HeavyXiraniteFromGas,
        ],
    },
    PriorityRule {
        item: ItemId::LiquidHeavyXiranite,
        recipes: &[
            RecipeId::MixLiquidHeavyXiranite,
            RecipeId::TransmuteLiquidHeavyXiraniteFromGas,
        ],
    },
    PriorityRule {
        item: ItemId::HeavyXiragen,
        recipes: &[
            RecipeId::PurifyHeavyXiragenInert,
            RecipeId::PurifyHeavyXiragen,
            RecipeId::HeavyXiragenFromSolid,
            RecipeId::TransmuteHeavyXiragenFromLiquid,
        ],
    },
    // 赤铜、赫铜、灼铜、明晦与辉铜相态路线
    PriorityRule {
        item: ItemId::CupriumSolution,
        recipes: &[
            RecipeId::MixCupriumSolution,
            RecipeId::TransmuteCupriumSolutionFromGas,
        ],
    },
    PriorityRule {
        item: ItemId::GasCuprium,
        recipes: &[
            RecipeId::GasCupriumFromSolid,
            RecipeId::TransmuteGasCupriumFromSolution,
        ],
    },
    PriorityRule {
        item: ItemId::RedCupriumSolution,
        recipes: &[
            RecipeId::PurifyRedCupriumSolution,
            RecipeId::TransmuteRedCupriumSolutionFromGas,
        ],
    },
    PriorityRule {
        item: ItemId::GasRedCuprium,
        recipes: &[
            RecipeId::PurifyGasRedCupriumInert,
            RecipeId::PurifyGasRedCuprium,
            RecipeId::TransmuteGasRedCupriumFromSolution,
            RecipeId::GasRedCupriumFromSolid,
        ],
    },
    PriorityRule {
        item: ItemId::RedCuprium,
        recipes: &[
            RecipeId::BalanceRedCuprium,
            RecipeId::RedCupriumFromGas,
            RecipeId::MixRedCuprium,
        ],
    },
    PriorityRule {
        item: ItemId::GasScorchedCuprium,
        recipes: &[
            RecipeId::ReactGasScorchedCuprium,
            RecipeId::GasScorchedCupriumFromSolid,
        ],
    },
    PriorityRule {
        item: ItemId::Equiranite,
        recipes: &[RecipeId::FormEquiraniteT2, RecipeId::EquiraniteFromGas],
    },
    PriorityRule {
        item: ItemId::Equprium,
        recipes: &[RecipeId::FormEqupriumT2, RecipeId::EqupriumFromGas],
    },
    // 清型辉铜气：优先用提纯机回收副产的浊型辉铜气，不足再由气体反应炉新鲜合成。
    PriorityRule {
        item: ItemId::ClearBrightCupriumGas,
        recipes: &[
            RecipeId::PurifyClearBrightCupriumGas,
            RecipeId::ReactBrightCupriumGas,
            RecipeId::ClearBrightCupriumGasFromSolid,
        ],
    },
    PriorityRule {
        item: ItemId::BrightCuprium,
        recipes: &[RecipeId::BalanceBrightCuprium, RecipeId::BrightCupriumFromGas],
    },
];
