//! 单文件与整区蓝图目录的发现、加载与按基地顺序整理。

use std::fs;
use std::path::{Path, PathBuf};

use aic_data::{BaseAreaDef, CATALOG, RegionId};
use aic_sim::{BaseFactory, RegionSave};

use crate::error::BlueprintError;
use crate::schema::Blueprint;

/// 从单文件或整区蓝图目录加载的一组基地蓝图集合。
#[derive(Debug, Clone)]
pub struct LoadedRegionBlueprints {
    /// 所属地区标识。
    pub region: RegionId,
    /// 按内置基地顺序排列的 `(基地规格, 蓝图)` 列表。
    pub bases: Vec<(&'static BaseAreaDef, Blueprint)>,
}

impl LoadedRegionBlueprints {
    /// 将整组蓝图逐一原位落位到对应基地，生成可供校验、预览与仿真使用的实体工厂列表。
    pub fn to_factories(&self) -> Vec<(&'static BaseAreaDef, BaseFactory)> {
        self.bases
            .iter()
            .map(|(base, bp)| (*base, bp.to_factory()))
            .collect()
    }

    /// 将整组蓝图原位落位并装配为一份初始地区存档（`runtime = None`，自动合并冷启动仓库配置）。
    pub fn to_save(&self) -> RegionSave {
        let factories = self.to_factories();
        let pairs: Vec<_> = factories.iter().map(|(base, factory)| (*base, factory)).collect();
        RegionSave::from_bases(self.region, &pairs)
    }
}

/// 从单个蓝图 JSON 文件或地区蓝图目录加载一组 `(BaseAreaDef, Blueprint)`。
///
/// - 传入目录时：默认从目录名推断地区标识，读取目录下所有 `.json` 文件并按地区内置基地顺序排序；
/// - 传入单文件时：默认从父目录名推断地区标识、从文件名推断区域标识，并支持显式覆写。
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
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        files.sort();
        if files.is_empty() {
            return Err(BlueprintError::EmptyDirectory(path.to_path_buf()));
        }

        let mut bases = Vec::with_capacity(files.len());
        for file in files {
            let zone = file
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| BlueprintError::CannotInferZone(file.clone()))?;
            let base = CATALOG
                .base(region, zone)
                .ok_or_else(|| BlueprintError::UnknownBase {
                    region,
                    zone: zone.to_string(),
                })?;
            let blueprint = Blueprint::from_file(&file)?;
            bases.push((base, blueprint));
        }

        let region_def = CATALOG.region(region);
        bases.sort_by_key(|(b, _)| {
            region_def
                .bases
                .iter()
                .position(|x| x.zone == b.zone)
                .unwrap_or(usize::MAX)
        });
        Ok(LoadedRegionBlueprints { region, bases })
    } else {
        let region_slug = region_override
            .map(str::to_string)
            .or_else(|| {
                path.parent()
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .map(str::to_string)
            })
            .ok_or_else(|| BlueprintError::CannotInferRegion(path.to_path_buf()))?;
        let region = RegionId::from_slug(&region_slug)
            .ok_or_else(|| BlueprintError::UnknownRegion(region_slug.clone()))?;

        let zone = zone_override
            .map(str::to_string)
            .or_else(|| {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .map(str::to_string)
            })
            .ok_or_else(|| BlueprintError::CannotInferZone(path.to_path_buf()))?;
        let base = CATALOG
            .base(region, &zone)
            .ok_or(BlueprintError::UnknownBase { region, zone })?;
        let blueprint = Blueprint::from_file(path)?;
        Ok(LoadedRegionBlueprints {
            region,
            bases: vec![(base, blueprint)],
        })
    }
}
