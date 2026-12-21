//! 地区蓝图场景加载与初始存档装配。
//!
//! 蓝图文档本身不强绑定基地身份；当需要把内置或全基地蓝图装配为可仿真 `RegionSave` 时，
//! 一律以蓝图文件内部显式声明的 `requirements.intended`（`region` + `zone`）作为唯一权威依据，
//! 不从文件名或目录名猜测地区与基地。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use aic_data::{BaseAreaDef, CATALOG, RegionId};
use aic_sim::{BaseFactory, RegionSave};

use crate::error::BlueprintError;
use crate::model::{Blueprint, is_protocol_core};

/// 已按地区内置基地顺序加载完毕的单地区蓝图集合。
#[derive(Debug, Clone)]
pub struct LoadedRegionBlueprints {
    /// 所属地区标识。
    pub region: RegionId,
    /// 按地区定义顺序排列的 `(基地规格, 蓝图文档)` 列表。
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

    /// 在摆放本体之上应用启动要求（含建议协议核心、箱内预装、外部接口与总仓库存），供测试与种子存档使用。
    pub fn to_factories_with_requirements(
        &self,
    ) -> Result<Vec<(&'static BaseAreaDef, BaseFactory)>, BlueprintError> {
        self.bases
            .iter()
            .map(|(base, blueprint)| Ok((*base, blueprint.to_factory_with_requirements()?)))
            .collect()
    }

    /// 装配为一份初始地区存档（`runtime = None`）。
    ///
    /// 种子存档会应用蓝图声明的启动要求；游戏内单张放置则不会。
    pub fn to_save(&self) -> Result<RegionSave, BlueprintError> {
        let factories = self.to_factories_with_requirements()?;
        let pairs: Vec<_> = factories
            .iter()
            .map(|(base, factory)| (*base, factory))
            .collect();
        Ok(RegionSave::from_bases(self.region, &pairs))
    }

    /// 装配该地区的完整初始存档（游戏蓝图开局）。
    ///
    /// 地区内全部工业基地都会进入存档；没有蓝图覆盖的基地保留默认居中核心。
    /// 蓝图声明了协议核心建议时，先把蓝图铺在默认基地上，再用建议替换地图常驻核心的
    /// 类型、位置、朝向与出货口配置，保证每座基地最终恰好保留一台协议核心。
    pub fn to_complete_save(&self) -> Result<RegionSave, BlueprintError> {
        let mut region_save = RegionSave::new_blank_region(self.region);
        for (base, blueprint) in &self.bases {
            let factory = region_save
                .bases
                .get_mut(base.zone)
                .expect("完整地区空白存档应包含全部内置基地");
            if blueprint.requirements.core.is_some() {
                factory
                    .buildings
                    .retain(|building| !is_protocol_core(building.kind));
            }
            blueprint.stamp_with_mode(factory, [0, 0], 0, crate::StampMode::WithRequirements)?;
        }

        let pairs: Vec<_> = CATALOG
            .region(self.region)
            .bases
            .iter()
            .map(|base| {
                let factory = region_save
                    .bases
                    .get(base.zone)
                    .expect("完整地区空白存档应包含全部内置基地");
                (base, factory)
            })
            .collect();
        Ok(RegionSave::from_bases(self.region, &pairs))
    }
}

/// 从指定蓝图目录按 `requirements.intended` 筛选加载单个地区的蓝图集合（供新游戏蓝图开局使用）。
///
/// 仅选取显式声明了 `requirements.intended.region == region` 的蓝图；不猜测文件名或目录名。
pub fn load_region_from_dir(
    dir: &Path,
    region: RegionId,
) -> Result<LoadedRegionBlueprints, BlueprintError> {
    let files = collect_json_files_in_dir(dir)?;
    let mut bases = Vec::new();
    let mut seen_zones: BTreeMap<String, PathBuf> = BTreeMap::new();

    for file in files {
        let blueprint = Blueprint::from_file(&file)?;
        let Some(intended) = &blueprint.requirements.intended else {
            continue;
        };
        let file_region = RegionId::from_slug(&intended.region)
            .ok_or_else(|| BlueprintError::UnknownRegion(intended.region.clone()))?;
        if file_region != region {
            continue;
        }
        let base = CATALOG
            .base(region, &intended.zone)
            .ok_or(BlueprintError::UnknownBase {
                region,
                zone: intended.zone.clone(),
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
        return Err(BlueprintError::EmptyDirectory(dir.to_path_buf()));
    }

    sort_bases_by_region(region, &mut bases);
    Ok(LoadedRegionBlueprints { region, bases })
}

/// 从一个或多个文件路径、通配符选择器（如 `blueprints/builtin/*.json`）或目录加载蓝图，
/// 并严格按各文件自身声明的 `requirements.intended` 分组为多地区集合（按 `CATALOG.regions()` 排序）。
///
/// - 任何被选中的蓝图若未声明 `requirements.intended`，直接返回 `MissingIntendedScope`；
/// - 同一地区同一基地重复声明时返回 `DuplicateZoneBlueprint`；
/// - 不从文件名或目录名猜测目标地区与基地。
pub fn load_blueprints_by_region(
    specs: &[String],
) -> Result<Vec<LoadedRegionBlueprints>, BlueprintError> {
    if specs.is_empty() {
        return Err(BlueprintError::NoMatchingBlueprints(String::new()));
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
                matched_files.extend(collect_json_files_in_dir(&path)?);
            } else {
                matched_files.insert(path);
            }
        }
    }

    if matched_files.is_empty() {
        return Err(BlueprintError::NoMatchingBlueprints(specs.join(", ")));
    }

    let mut by_region: BTreeMap<RegionId, Vec<(&'static BaseAreaDef, Blueprint)>> = BTreeMap::new();
    let mut seen_zones: BTreeMap<(RegionId, String), PathBuf> = BTreeMap::new();

    for file in matched_files {
        let blueprint = Blueprint::from_file(&file)?;
        let intended = blueprint
            .requirements
            .intended
            .as_ref()
            .ok_or_else(|| BlueprintError::MissingIntendedScope(file.clone()))?;
        let region = RegionId::from_slug(&intended.region)
            .ok_or_else(|| BlueprintError::UnknownRegion(intended.region.clone()))?;
        let base = CATALOG
            .base(region, &intended.zone)
            .ok_or(BlueprintError::UnknownBase {
                region,
                zone: intended.zone.clone(),
            })?;

        let key = (region, base.zone.to_string());
        if let Some(first) = seen_zones.insert(key, file.clone()) {
            return Err(BlueprintError::DuplicateZoneBlueprint {
                region,
                zone: base.zone.to_string(),
                first,
                second: file,
            });
        }
        by_region.entry(region).or_default().push((base, blueprint));
    }

    let mut out = Vec::with_capacity(by_region.len());
    for region_def in CATALOG.regions() {
        if let Some(mut bases) = by_region.remove(&region_def.id) {
            sort_bases_by_region(region_def.id, &mut bases);
            out.push(LoadedRegionBlueprints {
                region: region_def.id,
                bases,
            });
        }
    }
    Ok(out)
}

/// 扫描目录下的全部 `.json` 文件并按路径排序；目录为空时返回 `EmptyDirectory`。
fn collect_json_files_in_dir(dir: &Path) -> Result<Vec<PathBuf>, BlueprintError> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|source| BlueprintError::Io {
            path: dir.to_path_buf(),
            source,
        })?
        .filter_map(|entry| entry.ok().map(|item| item.path()))
        .filter(|file| file.is_file() && file.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    files.sort();
    if files.is_empty() {
        return Err(BlueprintError::EmptyDirectory(dir.to_path_buf()));
    }
    Ok(files)
}

/// 按地区内置基地定义顺序排序基地蓝图列表。
fn sort_bases_by_region(region: RegionId, bases: &mut [(&'static BaseAreaDef, Blueprint)]) {
    let region_def = CATALOG.region(region);
    bases.sort_by_key(|(base, _)| {
        region_def
            .bases
            .iter()
            .position(|item| item.zone == base.zone)
            .unwrap_or(usize::MAX)
    });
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
