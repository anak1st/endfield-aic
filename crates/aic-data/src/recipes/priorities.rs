//! 多配方物品的显式默认配方优先级表。
//!
//! 优先级**完全在此处显式定义**，绝不依赖 `GameVersion` 或注册顺序进行隐式推断；
//! 运行时可通过 `aic-planner` 请求参数自由覆盖、重排或禁用任意配方。

use crate::items::ItemId;
use crate::recipes::{PriorityRule, RecipeId};

/// 内置默认配方优先级链（顺序由高到低）。
pub const DEFAULT_PRIORITIES: &[PriorityRule] = &[
    // 碳块：优先使用锦草路线（单株产 2 碳块），次选砂叶路线（单株产 1 碳块）。
    PriorityRule {
        item: ItemId::Carbon,
        recipes: &[
            RecipeId::RefineCarbonFromJincao,
            RecipeId::RefineCarbonFromSandleaf,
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
    // 重息壤：优先走平衡炉路线，次选天有洪炉直产。
    PriorityRule {
        item: ItemId::HeavyXiranite,
        recipes: &[
            RecipeId::BalanceHeavyXiranite,
            RecipeId::ForgeHeavyXiranite,
        ],
    },
    // 壤晶废液：优先用提纯机回收惰性壤晶废液副产物，不足部分再用反应池新鲜合成。
    PriorityRule {
        item: ItemId::XirconEffluent,
        recipes: &[
            RecipeId::PurifyXirconEffluent,
            RecipeId::MixXirconEffluent,
        ],
    },
];
