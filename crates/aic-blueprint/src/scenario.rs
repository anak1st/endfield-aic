//! 地区种子装配：从扁平蓝图目录或单文件按建议适用范围（`requirements.intended`）装配整区存档。
//!
//! 这一层仅处理“按地区装配测试/种子存档”的组织关系，蓝图文档本身不绑定具体目录结构。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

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
        let mut seen_zones: std::collections::BTreeMap<String, PathBuf> =
            std::collections::BTreeMap::new();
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
            if let Some(first) = seen_zones.insert(base.zone.to_string(), file.clone()) {
                return Err(BlueprintError::DuplicateZoneBlueprint {
                    region,
                    zone: base.zone.to_string(),
                    first,
                    second: file,
                });
            }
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

/// 从一个或多个路径、通配符选择器（如 `blueprints/builtin/wuling_*.json`）或目录加载同地区的一组蓝图。
///
/// - 单个目录且不含通配符时，沿用 [`load_region_blueprints`] 的目录扫描过滤逻辑；
/// - 多个文件或通配符选择器时：
///   - 在 Windows / 带引号环境下自动展开 `*` 与 `?` 通配符并按路径排序去重；
///   - 校验全部文件同属一个地区（跨区混选报错），同地区同基地重复报错；
///   - 最终按地区内置基地顺序排序返回，供校验、预览与仿真直接使用。
pub fn load_region_blueprints_from_specs(
    specs: &[String],
    region_override: Option<&str>,
    zone_override: Option<&str>,
) -> Result<LoadedRegionBlueprints, BlueprintError> {
    if specs.is_empty() {
        return Err(BlueprintError::NoMatchingBlueprints(String::new()));
    }

    // 单个明确存在的目录直接走目录过滤逻辑（支持 `blueprints/builtin --region wuling`）
    if specs.len() == 1 && !has_glob_meta(&specs[0]) {
        let single_path = Path::new(&specs[0]);
        if single_path.is_dir() {
            return load_region_blueprints(single_path, region_override, zone_override);
        }
    }

    let mut matched_files: BTreeSet<PathBuf> = BTreeSet::new();
    for spec in specs {
        if has_glob_meta(spec) {
            let expanded = expand_glob_pattern(spec)?;
            if expanded.is_empty() {
                return Err(BlueprintError::NoMatchingBlueprints(spec.clone()));
            }
            matched_files.extend(expanded);
        } else {
            let path = PathBuf::from(spec);
            if path.is_dir() {
                let entries = fs::read_dir(&path).map_err(|source| BlueprintError::Io {
                    path: path.clone(),
                    source,
                })?;
                let mut found_in_dir = false;
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("json") {
                        matched_files.insert(p);
                        found_in_dir = true;
                    }
                }
                if !found_in_dir {
                    return Err(BlueprintError::EmptyDirectory(path));
                }
            } else {
                matched_files.insert(path);
            }
        }
    }

    if matched_files.is_empty() {
        return Err(BlueprintError::NoMatchingBlueprints(specs.join(", ")));
    }
    if matched_files.len() == 1 {
        let only = matched_files.into_iter().next().unwrap();
        return load_region_blueprints(&only, region_override, zone_override);
    }
    if zone_override.is_some() {
        return Err(BlueprintError::ZoneOverrideOnMultipleFiles);
    }

    let forced_region = match region_override {
        Some(slug) => Some(
            RegionId::from_slug(slug)
                .ok_or_else(|| BlueprintError::UnknownRegion(slug.to_string()))?,
        ),
        None => None,
    };

    let mut target_region = forced_region;
    let mut bases = Vec::with_capacity(matched_files.len());
    let mut seen_zones: BTreeMap<String, PathBuf> = BTreeMap::new();

    for file in matched_files {
        let blueprint = Blueprint::from_file(&file)?;
        let file_region = infer_file_region(&file, &blueprint, target_region)?;
        match target_region {
            None => target_region = Some(file_region),
            Some(expected) if expected != file_region => {
                return Err(BlueprintError::MixedRegions {
                    expected,
                    found: file_region,
                    path: file,
                });
            }
            Some(_) => {}
        }

        let region = target_region.expect("目标地区已确定");
        let zone = infer_file_zone(&file, &blueprint, region)?;
        let base = CATALOG
            .base(region, &zone)
            .ok_or(BlueprintError::UnknownBase { region, zone })?;
        if let Some(first) = seen_zones.insert(base.zone.to_string(), file.clone()) {
            return Err(BlueprintError::DuplicateZoneBlueprint {
                region,
                zone: base.zone.to_string(),
                first,
                second: file,
            });
        }
        bases.push((base, blueprint));
    }

    let region = target_region.expect("至少包含一份蓝图文件");
    let region_def = CATALOG.region(region);
    bases.sort_by_key(|(base, _)| {
        region_def
            .bases
            .iter()
            .position(|item| item.zone == base.zone)
            .unwrap_or(usize::MAX)
    });
    Ok(LoadedRegionBlueprints { region, bases })
}

/// 推导单份蓝图文件的所属地区（优先 `requirements.intended`，再看父目录名或文件名地区前缀，最后回退上下文地区）。
fn infer_file_region(
    file: &Path,
    blueprint: &Blueprint,
    fallback_region: Option<RegionId>,
) -> Result<RegionId, BlueprintError> {
    if let Some(intended) = &blueprint.requirements.intended {
        return RegionId::from_slug(&intended.region)
            .ok_or_else(|| BlueprintError::UnknownRegion(intended.region.clone()));
    }
    if let Some(parent_region) = file
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .and_then(RegionId::from_slug)
    {
        return Ok(parent_region);
    }
    if let Some(stem) = file.file_stem().and_then(|s| s.to_str()) {
        for region_def in CATALOG.regions() {
            let prefix = format!("{}_", region_def.id.as_str());
            if stem.starts_with(&prefix) {
                return Ok(region_def.id);
            }
        }
    }
    fallback_region.ok_or_else(|| BlueprintError::CannotInferRegion(file.to_path_buf()))
}

/// 推导单份蓝图文件的所属基地标识（优先 `requirements.intended.zone`，再按文件名去除 `<region>_` 前缀）。
fn infer_file_zone(
    file: &Path,
    blueprint: &Blueprint,
    region: RegionId,
) -> Result<String, BlueprintError> {
    if let Some(intended) = &blueprint.requirements.intended {
        return Ok(intended.zone.clone());
    }
    let stem = file
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| BlueprintError::CannotInferZone(file.to_path_buf()))?;
    let prefix = format!("{}_", region.as_str());
    Ok(stem.strip_prefix(&prefix).unwrap_or(stem).to_string())
}

/// 判断路径模式是否包含 `*` 或 `?` 通配符。
fn has_glob_meta(spec: &str) -> bool {
    spec.contains('*') || spec.contains('?')
}

/// 跨平台展开包含 `*` / `?` 通配符的路径模式，仅返回匹配的普通文件路径。
fn expand_glob_pattern(pattern: &str) -> Result<Vec<PathBuf>, BlueprintError> {
    let normalized = pattern.replace('\\', "/");
    let path = Path::new(&normalized);

    let mut base_dir = PathBuf::new();
    let mut segments: Vec<String> = Vec::new();
    let mut seen_glob = false;

    for comp in path.components() {
        match comp {
            Component::Prefix(p) => base_dir.push(p.as_os_str()),
            Component::RootDir => base_dir.push(comp.as_os_str()),
            Component::CurDir => {
                if !seen_glob && base_dir.as_os_str().is_empty() {
                    base_dir.push(".");
                }
            }
            Component::ParentDir => {
                if !seen_glob {
                    base_dir.push("..");
                } else {
                    segments.push("..".to_string());
                }
            }
            Component::Normal(seg) => {
                let text = seg.to_string_lossy().into_owned();
                if !seen_glob && !has_glob_meta(&text) {
                    base_dir.push(seg);
                } else {
                    seen_glob = true;
                    segments.push(text);
                }
            }
        }
    }

    if base_dir.as_os_str().is_empty() {
        base_dir.push(".");
    }
    if segments.is_empty() {
        return Ok(if base_dir.is_file() {
            vec![base_dir]
        } else {
            Vec::new()
        });
    }

    let mut candidates = vec![base_dir];
    for (idx, seg) in segments.iter().enumerate() {
        let is_last = idx + 1 == segments.len();
        let mut next = Vec::new();
        for dir in candidates {
            if !dir.is_dir() {
                continue;
            }
            if !has_glob_meta(seg) {
                let child = dir.join(seg);
                if (is_last && child.is_file()) || (!is_last && child.is_dir()) {
                    next.push(child);
                }
                continue;
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !wildcard_match(seg, &name) {
                    continue;
                }
                let child = entry.path();
                if (is_last && child.is_file()) || (!is_last && child.is_dir()) {
                    next.push(child);
                }
            }
        }
        next.sort();
        candidates = next;
        if candidates.is_empty() {
            break;
        }
    }

    Ok(candidates)
}

/// 单路径段通配符匹配（`*` 匹配任意长度字符，`?` 匹配任意单个字符）。
fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_pi: Option<usize> = None;
    let mut star_ti = 0usize;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_pi = Some(pi);
            pi += 1;
            star_ti = ti;
        } else if let Some(sp) = star_pi {
            pi = sp + 1;
            star_ti += 1;
            ti = star_ti;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}
