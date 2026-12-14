//! 地区蓝图加载与静态校验只读接口。
//!
//! 磁盘扫描、解析与校验放在阻塞线程池执行，并按目录指纹缓存结果；
//! `/api/blueprints` 按地区分别加载，单个地区出错不影响其他地区返回。

use std::path::Path as FsPath;
use std::sync::Arc;

use aic_blueprint::BlueprintInfo;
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
    /// 全区是否存在静态校验错误或加载故障。
    pub valid: bool,
    /// 全区静态错误总数。
    pub error_count: usize,
    /// 全区静态告警总数。
    pub warning_count: usize,
    /// 当前地区目录的文件版本指纹。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout_rev: Option<String>,
    /// 单区加载损坏时的中文错误描述（不影响同接口中其他健康地区）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// 蓝图来源分类：区分随包提供且可由用户编辑的内置蓝图与用户自建蓝图。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BlueprintSource {
    /// 软件内置蓝图（本地可修改，也可从随包资源恢复）。
    Builtin,
    /// 用户自建或导入的蓝图。
    User,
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
    /// 蓝图来源（内置或用户自建）。
    pub source: BlueprintSource,
    /// 蓝图展示信息（自定义名称、物品/设备图标、描述、作者与标签）。
    #[serde(default, skip_serializing_if = "BlueprintInfo::is_empty")]
    pub info: BlueprintInfo,
}

/// 单地区蓝图完整响应（原生地区存档 + 各基地静态校验报告 + 目录版本戳）。
#[derive(Debug, Serialize)]
pub struct RegionBlueprintResponse {
    /// 当前地区目录的文件版本指纹。
    pub layout_rev: String,
    /// 地区中文名。
    pub name: &'static str,
    /// 按地区内置基地顺序排列的区域标识列表。
    pub ordered_zones: Vec<String>,
    /// 由蓝图目录装配而成的原生初始地区存档（`tick = 0`，`runtime = None`）。
    pub save: RegionSave,
    /// 与 `ordered_zones` 一一对应的静态校验报告列表。
    pub validations: Vec<ValidationReport>,
}

/// `GET /api/blueprints`：列出蓝图根目录下可用地区蓝图及状态摘要（单区错误隔离）。
pub async fn list_blueprints(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<BlueprintRegionSummary>>, ApiError> {
    let regions = tokio::task::spawn_blocking(move || {
        let mut out = Vec::new();
        for region_def in CATALOG.regions() {
            let dir = state.blueprints_dir().join(region_def.id.as_str());
            if !dir.is_dir() {
                continue;
            }
            match state.blueprint_cache.load_or_refresh(region_def.id, &dir) {
                Ok(cached) => {
                    let mut error_count = 0usize;
                    let mut warning_count = 0usize;
                    let mut bases = Vec::with_capacity(cached.validations.len());
                    for report in &cached.validations {
                        let factory = cached.save.bases.get(&report.zone);
                        error_count += report.errors.len();
                        warning_count += report.warnings.len();
                        let source = resolve_blueprint_source(
                            state.bundled_dir.as_deref(),
                            region_def.id.as_str(),
                            &report.zone,
                        );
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
                            source,
                            info: cached.infos.get(&report.zone).cloned().unwrap_or_default(),
                        });
                    }

                    out.push(BlueprintRegionSummary {
                        region: region_def.id,
                        name: region_def.name,
                        supports_pipes: region_def.supports_pipes,
                        bases,
                        valid: error_count == 0,
                        error_count,
                        warning_count,
                        layout_rev: Some(cached.layout_rev.clone()),
                        error: None,
                    });
                }
                Err(message) => {
                    tracing::warn!(
                        region = region_def.id.as_str(),
                        "地区蓝图加载降级：{message}"
                    );
                    out.push(BlueprintRegionSummary {
                        region: region_def.id,
                        name: region_def.name,
                        supports_pipes: region_def.supports_pipes,
                        bases: Vec::new(),
                        valid: false,
                        error_count: 1,
                        warning_count: 0,
                        layout_rev: None,
                        error: Some(message),
                    });
                }
            }
        }
        out
    })
    .await
    .map_err(|err| ApiError::Internal(format!("蓝图扫描任务异常中断：{err}")))?;

    Ok(Json(regions))
}

/// `GET /api/blueprints/{region}`：加载指定地区目录的蓝图并返回原生 `RegionSave` 与校验报告。
pub async fn get_region_blueprint(
    State(state): State<Arc<AppState>>,
    Path(region_slug): Path<String>,
) -> Result<Json<RegionBlueprintResponse>, ApiError> {
    let region = RegionId::from_slug(&region_slug)
        .ok_or_else(|| ApiError::BadRequest(format!("未知地区标识：{region_slug}")))?;

    let cached = tokio::task::spawn_blocking(move || {
        let dir = state.blueprints_dir().join(region.as_str());
        if !dir.is_dir() {
            return Err(ApiError::NotFound(format!(
                "未找到地区 {region} 的蓝图目录"
            )));
        }
        state
            .blueprint_cache
            .load_or_refresh(region, &dir)
            .map_err(ApiError::Internal)
    })
    .await
    .map_err(|err| ApiError::Internal(format!("蓝图加载任务异常中断：{err}")))??;

    Ok(Json(RegionBlueprintResponse {
        layout_rev: cached.layout_rev.clone(),
        name: cached.name,
        ordered_zones: cached.ordered_zones.clone(),
        save: cached.save.clone(),
        validations: cached.validations.clone(),
    }))
}

/// 判定蓝图属于随包内置（本地可编辑副本）还是用户自建。
fn resolve_blueprint_source(
    bundled_dir: Option<&FsPath>,
    region: &str,
    zone: &str,
) -> BlueprintSource {
    if let Some(root) = bundled_dir {
        let bundled_file = root
            .join("blueprints")
            .join(region)
            .join(format!("{zone}.json"));
        if bundled_file.is_file() {
            BlueprintSource::Builtin
        } else {
            BlueprintSource::User
        }
    } else {
        BlueprintSource::Builtin
    }
}
