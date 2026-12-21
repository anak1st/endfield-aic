//! 多配方物品的显式默认配方优先级表。
//!
//! 仅收录默认前向候选路径，排除纯逆向倒车路径，保持默认候选图无环。

use crate::items::ItemId;
use crate::recipes::{PriorityRule, RecipeId};

/// 内置默认配方优先级链（顺序由高到低；默认图不允许无效的逆向循环，由单元测试校验）。
pub const DEFAULT_PRIORITIES: &[PriorityRule] = &[
    // ==================== 源头流体/气体：仅直采，不自动走逆向相态倒车 ====================
    PriorityRule {
        item: ItemId::WaterClean,
        recipes: &[RecipeId::PumpCleanWater],
    },
    PriorityRule {
        item: ItemId::AcidPrecipitation,
        recipes: &[RecipeId::PumpPrecipitationAcid],
    },
    PriorityRule {
        item: ItemId::Xiragen,
        recipes: &[RecipeId::ExtractXiragen],
    },
    // ==================== 基础矿物：原矿直炼，排除粉末回炼/气转固倒车 ====================
    PriorityRule {
        item: ItemId::Origocrust,
        recipes: &[RecipeId::RefineOrigocrustFromOre],
    },
    PriorityRule {
        item: ItemId::OrigocrustPowder,
        recipes: &[
            RecipeId::RefineOrigocrustPowder,
            RecipeId::ShredOrigocrustPowder,
        ],
    },
    PriorityRule {
        item: ItemId::OrigocrustPowderDense,
        recipes: &[
            RecipeId::RefineDenseOrigocrustPowder,
            RecipeId::GrindDenseOrigocrustPowder,
        ],
    },
    PriorityRule {
        item: ItemId::AmethystFiber,
        recipes: &[RecipeId::RefineAmethystFiber],
    },
    PriorityRule {
        item: ItemId::Ferrium,
        recipes: &[RecipeId::RefineFerrium],
    },
    PriorityRule {
        item: ItemId::Cuprium,
        recipes: &[RecipeId::RefineCuprium],
    },
    // ==================== 碳链：武陵优先水培锦草，四号谷地自动落至砂叶 ====================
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
        item: ItemId::CarbonPowderDense,
        recipes: &[
            RecipeId::GrindDenseCarbonPowder,
            RecipeId::RefineDenseCarbonFromBuckflower,
            RecipeId::RefineDenseCarbonFromCitrome,
        ],
    },
    // ==================== 武陵息壤与反应链（枢纽 A 锁定：气 → 固/液） ====================
    PriorityRule {
        item: ItemId::Xiranite,
        recipes: &[
            RecipeId::XiraniteFromCarbon,
            RecipeId::XiraniteFromStabilizedCarbon,
            RecipeId::XiraniteFromXiragen,
        ],
    },
    PriorityRule {
        item: ItemId::XiraniteLiquid,
        recipes: &[
            RecipeId::MixLiquidXiranite,
            RecipeId::TransmuteLiquidXiraniteFromXiragen,
        ],
    },
    PriorityRule {
        item: ItemId::XirconEffluent,
        recipes: &[RecipeId::PurifyXirconEffluent, RecipeId::MixXirconEffluent],
    },
    // 重息壤：按资源最优毕业方案优先走平衡炉，固气转化机与天有洪炉路线作为后备。
    PriorityRule {
        item: ItemId::XiraniteHeavy,
        recipes: &[
            RecipeId::BalanceHeavyXiranite,
            RecipeId::ForgeHeavyXiranite,
            RecipeId::HeavyXiraniteFromGas,
        ],
    },
    PriorityRule {
        item: ItemId::XiraniteHeavyLiquid,
        recipes: &[RecipeId::MixLiquidHeavyXiranite],
    },
    PriorityRule {
        item: ItemId::XiragenHeavy,
        recipes: &[
            RecipeId::PurifyHeavyXiragenInert,
            RecipeId::PurifyHeavyXiragen,
        ],
    },
    // ==================== 武陵赤铜/赫铜/灼铜/明晦/辉铜链 ====================
    PriorityRule {
        item: ItemId::CupriumSolution,
        recipes: &[RecipeId::MixCupriumSolution],
    },
    PriorityRule {
        item: ItemId::CupriumGas,
        recipes: &[
            RecipeId::GasCupriumFromSolid,
            RecipeId::TransmuteGasCupriumFromSolution,
        ],
    },
    PriorityRule {
        item: ItemId::CupriumRedSolution,
        recipes: &[RecipeId::PurifyRedCupriumSolution],
    },
    // 赫铜块：v1.7 默认走平衡炉，次选反应池液态线（不从气态赫铜反推，彻底断环）。
    PriorityRule {
        item: ItemId::CupriumRed,
        recipes: &[RecipeId::BalanceRedCuprium, RecipeId::MixRedCuprium],
    },
    // 气态赫铜：按资源最优毕业方案优先由平衡炉赫铜块固气转化，其次提纯与液气线。
    PriorityRule {
        item: ItemId::CupriumRedGas,
        recipes: &[
            RecipeId::GasRedCupriumFromSolid,
            RecipeId::PurifyGasRedCupriumInert,
            RecipeId::PurifyGasRedCuprium,
            RecipeId::TransmuteGasRedCupriumFromSolution,
        ],
    },
    PriorityRule {
        item: ItemId::CupriumScorchedGas,
        recipes: &[RecipeId::ReactGasScorchedCuprium],
    },
    // 明/晦阵列默认优先使用 4 阶（100% 转化无返料），衡阵默认优先使用 2 阶（80% 转化），需要节省来源设备或利用边角阵列区时可手动降阶。
    PriorityRule {
        item: ItemId::Luminarite,
        recipes: &[
            RecipeId::FormLuminariteT4,
            RecipeId::FormLuminariteT3,
            RecipeId::FormLuminariteT2,
            RecipeId::FormLuminariteT1,
        ],
    },
    PriorityRule {
        item: ItemId::Turbidarite,
        recipes: &[
            RecipeId::FormTurbidariteT4,
            RecipeId::FormTurbidariteT3,
            RecipeId::FormTurbidariteT2,
            RecipeId::FormTurbidariteT1,
        ],
    },
    PriorityRule {
        item: ItemId::Equiranite,
        recipes: &[RecipeId::FormEquiraniteT2, RecipeId::FormEquiraniteT1],
    },
    PriorityRule {
        item: ItemId::CupriumLumin,
        recipes: &[
            RecipeId::FormCupriumLuminT4,
            RecipeId::FormCupriumLuminT3,
            RecipeId::FormCupriumLuminT2,
            RecipeId::FormCupriumLuminT1,
        ],
    },
    PriorityRule {
        item: ItemId::CupriumTurbid,
        recipes: &[
            RecipeId::FormCupriumTurbidT4,
            RecipeId::FormCupriumTurbidT3,
            RecipeId::FormCupriumTurbidT2,
            RecipeId::FormCupriumTurbidT1,
        ],
    },
    PriorityRule {
        item: ItemId::Equprium,
        recipes: &[RecipeId::FormEqupriumT2, RecipeId::FormEqupriumT1],
    },
    PriorityRule {
        item: ItemId::CupriumBrightGasClear,
        recipes: &[
            RecipeId::PurifyClearBrightCupriumGas,
            RecipeId::ReactBrightCupriumGas,
        ],
    },
    PriorityRule {
        item: ItemId::CupriumBright,
        recipes: &[
            RecipeId::BrightCupriumFromGas,
            RecipeId::BalanceBrightCuprium,
        ],
    },
    // ==================== 拆解机回流：默认仍由正向配方制造空瓶与溶液 ====================
    PriorityRule {
        item: ItemId::FerriumBottle,
        recipes: &[RecipeId::MouldFerriumBottle],
    },
    PriorityRule {
        item: ItemId::CupriumBottle,
        recipes: &[RecipeId::MouldCupriumBottle],
    },
    PriorityRule {
        item: ItemId::JincaoSolution,
        recipes: &[RecipeId::MixJincaoSolution],
    },
    PriorityRule {
        item: ItemId::YazhenSolution,
        recipes: &[RecipeId::MixYazhenSolution],
    },
];
