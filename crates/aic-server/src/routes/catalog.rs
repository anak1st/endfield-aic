//! 静态游戏数据目录只读接口（直接序列化 `aic-data::CATALOG` 原生定义）。

use aic_data::{BuildingDef, CATALOG, ItemDef, RecipeDef, RegionDef};
use axum::Json;
use serde::Serialize;

/// 全量静态游戏目录响应（不含任何前端渲染与贴图元数据）。
#[derive(Debug, Serialize)]
pub struct CatalogResponse {
    /// 全量物品静态定义列表。
    pub items: Vec<&'static ItemDef>,
    /// 全量建筑静态定义列表（含尺寸、运行模式、物理端口与空间覆盖范围）。
    pub buildings: Vec<&'static BuildingDef>,
    /// 全量配方静态定义列表（含设备、周期、输入输出、激活消耗与环境依赖）。
    pub recipes: Vec<&'static RecipeDef>,
    /// 全量地区与下辖基地规格预设。
    pub regions: &'static [RegionDef],
}

/// `GET /api/catalog`：返回内置物品、建筑、配方与地区全量静态定义。
pub async fn get_catalog() -> Json<CatalogResponse> {
    Json(CatalogResponse {
        items: CATALOG.items().collect(),
        buildings: CATALOG.buildings().collect(),
        recipes: CATALOG.recipes().collect(),
        regions: CATALOG.regions(),
    })
}
