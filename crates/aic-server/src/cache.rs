//! 按目录文件修改指纹（mtime + 大小）缓存已装配与校验的地区蓝图。

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, RwLock};
use std::time::UNIX_EPOCH;

use aic_blueprint::{BlueprintInfo, load_region_blueprints};
use aic_data::{CATALOG, RegionId};
use aic_sim::{RegionSave, ValidationReport};

/// 缓存的单地区蓝图装配与静态校验结果。
#[derive(Debug, Clone)]
pub struct CachedRegionBlueprint {
    /// 目录指纹版本戳（文件内容/修改时间变更时变化）。
    pub layout_rev: String,
    /// 地区中文名。
    pub name: &'static str,
    /// 按地区内置基地顺序排列的区域标识列表。
    pub ordered_zones: Vec<String>,
    /// 各基地蓝图的展示元数据（名称、图标、描述、作者、标签），按 `zone` 索引。
    pub infos: HashMap<String, BlueprintInfo>,
    /// 装配好的初始地区存档。
    pub save: RegionSave,
    /// 与 `ordered_zones` 一一对应的静态校验报告。
    pub validations: Vec<ValidationReport>,
}

/// 进程内蓝图缓存（读写锁保护，命中时零磁盘解析与零重复校验）。
#[derive(Debug, Default)]
pub struct BlueprintCache {
    entries: RwLock<HashMap<RegionId, Arc<CachedRegionBlueprint>>>,
}

impl BlueprintCache {
    /// 读取指定地区蓝图；若目录指纹未变化则直接命中缓存，否则重新加载装配并回写缓存。
    pub fn load_or_refresh(
        &self,
        region: RegionId,
        dir: &Path,
    ) -> Result<Arc<CachedRegionBlueprint>, String> {
        let rev = compute_dir_rev(dir)?;
        if let Ok(guard) = self.entries.read()
            && let Some(hit) = guard.get(&region)
            && hit.layout_rev == rev
        {
            return Ok(Arc::clone(hit));
        }

        let loaded = load_region_blueprints(dir, Some(region.as_str()), None)
            .map_err(|err| format!("加载地区蓝图失败：{err}"))?;
        let infos: HashMap<String, BlueprintInfo> = loaded
            .bases
            .iter()
            .map(|(base, bp)| (base.zone.to_string(), bp.info.clone()))
            .collect();
        let save = loaded
            .to_save()
            .map_err(|err| format!("装配地区存档失败：{err}"))?;
        let validations = save
            .validate()
            .map_err(|err| format!("校验地区蓝图失败：{err}"))?;
        let ordered_zones = validations.iter().map(|r| r.zone.clone()).collect();
        let entry = Arc::new(CachedRegionBlueprint {
            layout_rev: rev,
            name: CATALOG.region(region).name,
            ordered_zones,
            infos,
            save,
            validations,
        });

        if let Ok(mut guard) = self.entries.write() {
            guard.insert(region, Arc::clone(&entry));
        }
        Ok(entry)
    }

    /// 清空进程内蓝图缓存（用于覆盖恢复内置数据后立即失效旧缓存）。
    pub fn clear(&self) {
        if let Ok(mut guard) = self.entries.write() {
            guard.clear();
        }
    }
}

/// 按目录下全部 `.json` 文件的名称、字节数与修改时间戳计算稳定版本指纹（FNV-1a 64 位）。
fn compute_dir_rev(dir: &Path) -> Result<String, String> {
    let entries = fs::read_dir(dir).map_err(|err| format!("读取蓝图目录失败：{err}"))?;
    let mut files: Vec<(String, u64, u128)> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| format!("扫描蓝图目录项失败：{err}"))?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = entry
            .metadata()
            .map_err(|err| format!("读取蓝图文件元数据失败：{err}"))?;
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos());
        files.push((name, meta.len(), modified));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut hash: u64 = 0xcbf29ce484222325;
    for (name, len, modified) in files {
        for byte in name.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        for byte in len.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        for byte in modified.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    Ok(format!("{hash:016x}"))
}
