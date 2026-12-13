//! 地区蓝图加载与静态校验只读接口。
//!
//! 仅返回原生领域对象（`RegionSave` 与 `ValidationReport`），不承载任何前端渲染视图或贴图资源。

use std::sync::Arc;

use aic_blueprint::load_region_blueprints;
use aic_data::{CATALOG, RegionId};
use aic_sim::{RegionSave, ValidationReport};
use axum::Json;
use axum::extract::{Path, State};
use serde::Serialize;

use crate::AppState;
use crate::error::ApiError;

/// 单个地区蓝图目录的摘要条目。
#[derive(Debug, Serialize)]
pub struct BlueprintRegionSummary {
    /// 地区唯一标识（如 `valley_iv`、`wuling`）。
    pub region: RegionId,
    /// 地区中文名。
    pub name: &'static str,
    /// 该地区是否支持管道物流。
    pub supports_pipes: bool,
    /// 已收录的基地蓝图列表。
    pub bases: Vec<BlueprintBaseSummary>,
    /// 全区是否存在静态校验错误。
    pub valid: bool,
    /// 全区静态错误总数。
    pub error_count: usize,
    /// 全区静态告警总数。
    pub warning_count: usize,
}

/// 地区摘要下的单座基地概览。
#[derive(Debug, Serialize)]
pub struct BlueprintBaseSummary {
    /// 区域标识（如 `hub`、`city`）。
    pub zone: String,
    /// 区域中文名。
    pub zone_name: String,
    /// 建设点中文名。
    pub base_name: String,
    /// 基地网格宽度。
    pub width: u16,
    /// 基地网格高度。
    pub height: u16,
    /// 建筑实例数。
    pub building_count: usize,
    /// 传送带折线段数。
    pub belt_segments: usize,
    /// 高架管道折线段数。
    pub pipe_segments: usize,
    /// 是否通过静态校验。
    pub valid: bool,
}

/// 单地区蓝图完整响应（原生地区存档 + 各基地静态校验报告）。
#[derive(Debug, Serialize)]
pub struct RegionBlueprintResponse {
    /// 地区中文名。
    pub name: &'static str,
    /// 按地区内置基地顺序排列的区域标识列表。
    pub ordered_zones: Vec<String>,
    /// 由蓝图目录装配而成的原生初始地区存档（`tick = 0`，`runtime = None`）。
    pub save: RegionSave,
    /// 与 `ordered_zones` 一一对应的静态校验报告列表。
    pub validations: Vec<ValidationReport>,
}

/// `GET /api/blueprints`：列出蓝图根目录下可用地区蓝图及基础状态摘要。
pub async fn list_blueprints(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<BlueprintRegionSummary>>, ApiError> {
    let mut regions = Vec::new();
    for region_def in CATALOG.regions() {
        let dir = state.blueprints_dir().join(region_def.id.as_str());
        if !dir.is_dir() {
            continue;
        }
        let loaded = load_region_blueprints(&dir, Some(region_def.id.as_str()), None)
            .map_err(|err| ApiError::Internal(format!("加载地区蓝图失败：{err}")))?;
        let save = loaded
            .to_save()
            .map_err(|err| ApiError::Internal(format!("装配地区存档失败：{err}")))?;
        let reports = save
            .validate()
            .map_err(|err| ApiError::Internal(format!("校验地区蓝图失败：{err}")))?;

        let mut error_count = 0usize;
        let mut warning_count = 0usize;
        let mut bases = Vec::with_capacity(reports.len());
        for report in reports {
            let factory = save.bases.get(&report.zone);
            error_count += report.errors.len();
            warning_count += report.warnings.len();
            bases.push(BlueprintBaseSummary {
                zone: report.zone.clone(),
                zone_name: report.zone_name.clone(),
                base_name: report.base_name.clone(),
                width: report.width,
                height: report.height,
                building_count: factory.map_or(0, |f| f.buildings.len()),
                belt_segments: factory.map_or(0, |f| f.belts.len()),
                pipe_segments: factory.map_or(0, |f| f.pipes.len()),
                valid: report.is_valid(),
            });
        }

        regions.push(BlueprintRegionSummary {
            region: region_def.id,
            name: region_def.name,
            supports_pipes: region_def.supports_pipes,
            bases,
            valid: error_count == 0,
            error_count,
            warning_count,
        });
    }
    Ok(Json(regions))
}

/// `GET /api/blueprints/{region}`：加载指定地区目录的蓝图并返回原生 `RegionSave` 与校验报告。
pub async fn get_region_blueprint(
    State(state): State<Arc<AppState>>,
    Path(region_slug): Path<String>,
) -> Result<Json<RegionBlueprintResponse>, ApiError> {
    let region = RegionId::from_slug(&region_slug)
        .ok_or_else(|| ApiError::BadRequest(format!("未知地区标识：{region_slug}")))?;
    let dir = state.blueprints_dir().join(region.as_str());
    if !dir.is_dir() {
        return Err(ApiError::NotFound(format!(
            "未找到地区 {} 的蓝图目录：{}",
            region,
            dir.display()
        )));
    }

    let loaded = load_region_blueprints(&dir, Some(region.as_str()), None)
        .map_err(|err| ApiError::Internal(format!("加载地区蓝图失败：{err}")))?;
    let save = loaded
        .to_save()
        .map_err(|err| ApiError::Internal(format!("装配地区存档失败：{err}")))?;
    let validations = save
        .validate()
        .map_err(|err| ApiError::Internal(format!("校验地区蓝图失败：{err}")))?;
    let ordered_zones = validations.iter().map(|r| r.zone.clone()).collect();
    let region_def = CATALOG.region(region);

    Ok(Json(RegionBlueprintResponse {
        name: region_def.name,
        ordered_zones,
        save,
        validations,
    }))
}
