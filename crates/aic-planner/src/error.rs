//! 产线规划器强类型中文错误定义。

use aic_data::{ItemId, RecipeId, RegionId};
use thiserror::Error;

/// 静态产线规划过程中可能返回的错误。
#[derive(Debug, Error)]
pub enum PlanError {
    /// 未提供任何有效规划目标。
    #[error("规划请求中未指定任何目标产物")]
    EmptyTargets,

    /// 目标产物的需求速率非法（非正数或非有限值）。
    #[error("目标产物「{item}」的需求速率非法（必须为正有限数，当前为 {rate}）")]
    InvalidTargetRate { item: &'static str, rate: f64 },

    /// 用户覆写的配方并不能净产出指定目标物品。
    #[error("配方「{recipe}」无法净产出物品「{item}」，不能作为该物品的优先配方")]
    InvalidRecipeOverride { item: &'static str, recipe: String },

    /// 用户自定义组合配方参数非法。
    #[error("自定义组合配方「{name}」配置非法：{reason}")]
    InvalidCompositeRecipe { name: String, reason: String },

    /// 配方覆写引用了未定义的组合配方标识。
    #[error("未找到组合配方「{id}」")]
    UnknownCompositeRecipe { id: String },

    /// 用户指定的物品在当前地区与规则下没有任何可用生产路线。
    #[error("地区「{region}」中物品「{item}」没有可用生产配方（请检查地区管道限制或禁用配方设置）")]
    NoAvailableRecipe {
        region: &'static str,
        item: &'static str,
    },

    /// 检测到不可收敛的循环依赖环路。
    #[error("检测到无法收敛的循环依赖：{cycle}")]
    CycleNotConverged { cycle: String },

    /// 内部或用户指定的非法上限参数。
    #[error("物品「{item}」的资源上限覆写值非法（必须为非负有限数，当前为 {limit}）")]
    InvalidResourceLimit { item: &'static str, limit: f64 },

    /// 规划器内部无法解析的标识符提示（通常由外层构造请求时触发）。
    #[error("无效的地区标识：{0:?}")]
    UnknownRegion(RegionId),

    /// 未被使用但为外部调用预留的配方/物品冲突变体。
    #[error("目标物品「{item:?}」与配方「{recipe:?}」规则冲突：{reason}")]
    RuleConflict {
        item: ItemId,
        recipe: RecipeId,
        reason: String,
    },
}
