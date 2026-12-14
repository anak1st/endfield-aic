//! TOML 场景配置文件解析（支持英文 ID 与中文名混写，自动转为强类型 `PlanRequest`）。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use aic_data::{BuildingId, CATALOG, ItemId, RecipeId, RegionId};
use aic_planner::{CustomCompositeRecipe, PlanRequest, PlanTarget, ProcessId};
use anyhow::{Context, Result, anyhow};
use serde::Deserialize;

/// TOML 中的用户自定义组合配方条目。
#[derive(Debug, Deserialize)]
pub struct CompositeConfigEntry {
    /// 组合配方唯一标识（可在 `recipe_overrides` 与 `disabled_recipes` 中引用）。
    pub id: String,
    /// 组合配方中文展示名称（省略时默认与 `id` 相同）。
    #[serde(default)]
    pub name: Option<String>,
    /// 成员原子配方及单个组合单位的台数比例（`配方 -> 台数比例`）。
    pub members: BTreeMap<String, f64>,
}

/// TOML 场景文件顶层结构。
#[derive(Debug, Deserialize)]
pub struct PlanScenarioFile {
    /// 目标地区（支持英文 ID 或中文名）。
    pub region: String,
    /// 目标产物与每分钟净产出速率映射。
    #[serde(default)]
    pub targets: BTreeMap<String, f64>,
    /// 中间或共享产物的每分钟稳态总产速控制映射。
    #[serde(default)]
    pub productions: BTreeMap<String, f64>,
    /// 用户自定义组合配方定义列表。
    #[serde(default)]
    pub composites: Vec<CompositeConfigEntry>,
    /// 自定义配方优先级覆写（物品 -> 原子配方或组合配方列表）。
    #[serde(default)]
    pub recipe_overrides: BTreeMap<String, Vec<String>>,
    /// 禁用的原子配方或组合配方列表。
    #[serde(default)]
    pub disabled_recipes: Vec<String>,
    /// 外部直供物品列表。
    #[serde(default)]
    pub external_inputs: Vec<String>,
    /// 建筑数量上限覆写（值小于 0 表示取消限制）。
    #[serde(default)]
    pub building_limit_overrides: BTreeMap<String, i64>,
    /// 资源供应上限覆写（值小于 0 表示取消限制）。
    #[serde(default)]
    pub resource_limit_overrides: BTreeMap<String, f64>,
    /// 是否强制执行地区建筑数量上限（默认 `true`）。
    #[serde(default = "default_true")]
    pub enforce_building_limits: bool,
}

fn default_true() -> bool {
    true
}

/// 从本地 TOML 文件读取并解析为强类型 `PlanRequest`。
pub fn load_plan_scenario(path: &Path) -> Result<PlanRequest> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("读取场景配置文件失败：{}", path.display()))?;
    let file: PlanScenarioFile = toml::from_str(&raw)
        .with_context(|| format!("解析 TOML 场景配置失败：{}", path.display()))?;

    let region = resolve_region(&file.region)?;
    let mut targets = Vec::new();
    for (item_key, rate) in file.targets {
        let item = resolve_item(&item_key)?;
        targets.push(PlanTarget {
            item,
            rate_per_min: rate,
        });
    }

    let mut req = PlanRequest::new(region, targets);
    req.enforce_building_limits = file.enforce_building_limits;

    for (item_key, rate) in file.productions {
        let item = resolve_item(&item_key)?;
        req.production_targets.insert(item, rate);
    }

    for entry in file.composites {
        let mut members = Vec::with_capacity(entry.members.len());
        for (rk, ratio) in entry.members {
            members.push((resolve_atomic_recipe(&rk)?, ratio));
        }
        let name = entry.name.unwrap_or_else(|| entry.id.clone());
        req.custom_composites.push(CustomCompositeRecipe {
            id: entry.id,
            name,
            members,
        });
    }

    for (item_key, proc_keys) in file.recipe_overrides {
        let item = resolve_item(&item_key)?;
        let mut pids = Vec::with_capacity(proc_keys.len());
        for pk in proc_keys {
            pids.push(resolve_process(&pk, &req.custom_composites)?);
        }
        req.recipe_overrides.insert(item, pids);
    }

    for pk in file.disabled_recipes {
        req.disabled_recipes
            .insert(resolve_process(&pk, &req.custom_composites)?);
    }

    for ik in file.external_inputs {
        req.external_inputs.insert(resolve_item(&ik)?);
    }

    for (bk, lim) in file.building_limit_overrides {
        let b = resolve_building(&bk)?;
        if lim < 0 {
            req.building_limit_overrides.insert(b, None);
        } else {
            let cap = u32::try_from(lim)
                .with_context(|| format!("建筑「{bk}」上限超出有效范围：{lim}"))?;
            req.building_limit_overrides.insert(b, Some(cap));
        }
    }

    for (ik, lim) in file.resource_limit_overrides {
        let item = resolve_item(&ik)?;
        if lim < 0.0 {
            req.resource_limit_overrides.insert(item, None);
        } else {
            req.resource_limit_overrides.insert(item, Some(lim));
        }
    }

    Ok(req)
}

/// 解析地区英文 ID 或中文名。
fn resolve_region(input: &str) -> Result<RegionId> {
    CATALOG.find_region(input).map(|r| r.id).ok_or_else(|| {
        anyhow!("未找到地区「{input}」（可选：valley_iv / 四号谷地、wuling / 武陵）")
    })
}

/// 解析物品英文 ID 或中文名。
fn resolve_item(input: &str) -> Result<ItemId> {
    CATALOG
        .find_item(input)
        .map(|i| i.id)
        .ok_or_else(|| anyhow!("未找到物品「{input}」（可用 `aic data items` 查询）"))
}

/// 解析原子配方英文 ID 或中文名。
fn resolve_atomic_recipe(input: &str) -> Result<RecipeId> {
    CATALOG
        .find_recipe(input)
        .map(|r| r.id)
        .ok_or_else(|| anyhow!("未找到原子配方「{input}」（可用 `aic data recipes` 查询）"))
}

/// 解析工艺单元标识（优先匹配自定义组合，其次内置组合，再匹配原子配方）。
fn resolve_process(input: &str, custom: &[CustomCompositeRecipe]) -> Result<ProcessId> {
    let q = input.trim();
    if let Some(found) = custom
        .iter()
        .find(|c| c.id.eq_ignore_ascii_case(q) || c.name == q)
    {
        return Ok(ProcessId::Composite(found.id.clone()));
    }
    if let Some(comp) = CATALOG.find_composite_recipe(q) {
        return Ok(ProcessId::Composite(comp.id.to_string()));
    }
    CATALOG
        .find_recipe(q)
        .map(|r| ProcessId::Atomic(r.id))
        .ok_or_else(|| anyhow!("未找到配方或组合配方「{input}」（可用 `aic data recipes` 查询）"))
}

/// 解析建筑英文 ID 或中文名。
fn resolve_building(input: &str) -> Result<BuildingId> {
    CATALOG
        .find_building(input)
        .map(|b| b.id)
        .ok_or_else(|| anyhow!("未找到建筑「{input}」（可用 `aic data buildings` 查询）"))
}
