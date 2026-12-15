//! 地区种子装配：从扁平蓝图目录或单文件按建议适用范围（`requirements.intended`）装配整区存档。
//!
//! 这一层仅处理“按地区装配测试/种子存档”的组织关系，蓝图文档本身不绑定具体目录结构。

use std::fs;
use std::path::{Path, PathBuf};

use aic_data::{BaseAreaDef, CATALOG, RegionId};
use aic_sim::{BaseFactory, RegionSave};

use crate::error::BlueprintError;
use crate::model::Blueprint;

/// 从单文件或蓝图目录加载的一组基地蓝图集合。
#[derive(Debug, Clone)]
pub struct LoadedRegionBlueprints {
    /// 所属地区标识。
    pub region: RegionId,
    /// 按内置基地顺序排列的 `(基地规格, 蓝图)` 列表。
    pub bases: Vec<(&'static BaseAreaDef, Blueprint)>,
}

impl LoadedRegionBlueprints {
    /// 将整组蓝图逐一原位落位，生成只含摆放本体的实体工厂列表。
    pub fn to_factories(&self) -> Result<Vec<(&'static BaseAreaDef, BaseFactory)>, BlueprintError> {
        self.bases
            .iter()
            .map(|(base, blueprint)| Ok((*base, blueprint.to_factory()?)))
            .collect()
    }

    /// 在摆放本体之上应用启动要求（含建议协议核心、箱内预装、外部接口与总仓库存），供 CLI 测试与种子存档使用。
    pub fn to_test_factories(
        &self,
    ) -> Result<Vec<(&'static BaseAreaDef, BaseFactory)>, BlueprintError> {
        self.bases
            .iter()
            .map(|(base, blueprint)| Ok((*base, blueprint.to_test_factory()?)))
            .collect()
    }

    /// 装配为一份初始地区存档（`runtime = None`）。
    ///
    /// 种子存档会应用蓝图声明的启动要求；游戏内单张放置则不会。
    pub fn to_save(&self) -> Result<RegionSave, BlueprintError> {
        let factories = self.to_test_factories()?;
        let pairs: Vec<_> = factories
            .iter()
            .map(|(base, factory)| (*base, factory))
            .collect();
        Ok(RegionSave::from_bases(self.region, &pairs))
    }
}

/// 从单个蓝图 JSON 文件或扁平蓝图目录加载指定地区的 `(BaseAreaDef, Blueprint)` 集合。
///
/// - 传入目录时：
///   - 若提供了 `region_override`，或目录名本身是有效地区标识，则扫描目录下全部 `.json` 文件，
///     按 `requirements.intended` 匹配目标地区与基地（若未声明 `intended`，退化为以文件名匹配基地）；
/// - 传入单文件时：
///   - 优先使用 `region_override` / `zone_override`，否则从 `blueprint.requirements.intended` 推断，
///     再退化为父目录名 / 文件名。
pub fn load_region_blueprints(
    path: &Path,
    region_override: Option<&str>,
    zone_override: Option<&str>,
) -> Result<LoadedRegionBlueprints, BlueprintError> {
    if path.is_dir() {
        let region_slug = region_override
            .map(str::to_string)
            .or_else(|| {
                path.file_name()
                    .and_then(|s| s.to_str())
                    .filter(|name| RegionId::from_slug(name).is_some())
                    .map(str::to_string)
            })
            .ok_or_else(|| BlueprintError::CannotInferRegion(path.to_path_buf()))?;
        let region = RegionId::from_slug(&region_slug)
            .ok_or_else(|| BlueprintError::UnknownRegion(region_slug.clone()))?;

        let mut files: Vec<PathBuf> = fs::read_dir(path)
            .map_err(|source| BlueprintError::Io {
                path: path.to_path_buf(),
                source,
            })?
            .filter_map(|entry| entry.ok().map(|item| item.path()))
            .filter(|file| file.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        files.sort();
        if files.is_empty() {
            return Err(BlueprintError::EmptyDirectory(path.to_path_buf()));
        }

        let mut bases = Vec::new();
        for file in files {
            let blueprint = Blueprint::from_file(&file)?;
            let matched_zone = if let Some(intended) = &blueprint.requirements.intended {
                if intended.region != region.as_str() {
                    continue;
                }
                intended.zone.clone()
            } else {
                // 兼容未写 intended 的纯文件：按文件名匹配（支持 `<region>_<zone>` 或 `<zone>`）
                let stem = file
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default();
                let prefix = format!("{}_", region.as_str());
                if let Some(rest) = stem.strip_prefix(&prefix) {
                    rest.to_string()
                } else if CATALOG.base(region, stem).is_some() {
                    stem.to_string()
                } else {
                    continue;
                }
            };

            let base = CATALOG
                .base(region, &matched_zone)
                .ok_or(BlueprintError::UnknownBase {
                    region,
                    zone: matched_zone,
                })?;
            bases.push((base, blueprint));
        }

        if bases.is_empty() {
            return Err(BlueprintError::EmptyDirectory(path.to_path_buf()));
        }

        let region_def = CATALOG.region(region);
        bases.sort_by_key(|(base, _)| {
            region_def
                .bases
                .iter()
                .position(|item| item.zone == base.zone)
                .unwrap_or(usize::MAX)
        });
        Ok(LoadedRegionBlueprints { region, bases })
    } else {
        let blueprint = Blueprint::from_file(path)?;
        let region_slug = region_override
            .map(str::to_string)
            .or_else(|| {
                blueprint
                    .requirements
                    .intended
                    .as_ref()
                    .map(|s| s.region.clone())
            })
            .or_else(|| {
                path.parent()
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .filter(|name| RegionId::from_slug(name).is_some())
                    .map(str::to_string)
            })
            .ok_or_else(|| BlueprintError::CannotInferRegion(path.to_path_buf()))?;
        let region = RegionId::from_slug(&region_slug)
            .ok_or_else(|| BlueprintError::UnknownRegion(region_slug.clone()))?;

        let zone = zone_override
            .map(str::to_string)
            .or_else(|| {
                blueprint
                    .requirements
                    .intended
                    .as_ref()
                    .map(|s| s.zone.clone())
            })
            .or_else(|| {
                let stem = path.file_stem()?.to_str()?;
                let prefix = format!("{}_", region.as_str());
                Some(stem.strip_prefix(&prefix).unwrap_or(stem).to_string())
            })
            .ok_or_else(|| BlueprintError::CannotInferZone(path.to_path_buf()))?;
        let base = CATALOG
            .base(region, &zone)
            .ok_or(BlueprintError::UnknownBase { region, zone })?;
        Ok(LoadedRegionBlueprints {
            region,
            bases: vec![(base, blueprint)],
        })
    }
}
