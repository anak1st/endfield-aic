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

/// 最多在报错提示中列出的模糊候选条数。
const MAX_SUGGESTIONS: usize = 5;

/// 按唯一精确 ID（忽略大小写）或唯一精确中文名解析配置标识；未命中或存在歧义时报错并附候选提示。
fn resolve_exact<'a, T, I>(kind_label: &str, input: &str, entries: I, query_hint: &str) -> Result<T>
where
    I: IntoIterator<Item = (T, &'a str, &'a str)>,
{
    let q = input.trim();
    let lower = q.to_lowercase();
    let mut exact_matches: Vec<(T, String)> = Vec::new();
    let mut suggestions: Vec<String> = Vec::new();

    for (val, id, name) in entries {
        if id.eq_ignore_ascii_case(q) || name == q {
            exact_matches.push((val, format!("{name} ({id})")));
        } else if !q.is_empty()
            && suggestions.len() < MAX_SUGGESTIONS
            && (id.to_lowercase().contains(&lower) || name.contains(q))
        {
            suggestions.push(format!("{name} ({id})"));
        }
    }

    match exact_matches.len() {
        1 => Ok(exact_matches.pop().expect("已确认唯一命中").0),
        0 => {
            if suggestions.is_empty() {
                Err(anyhow!(
                    "未找到{kind_label}「{input}」（可用 `{query_hint}` 查询）"
                ))
            } else {
                Err(anyhow!(
                    "未精确匹配到{kind_label}「{input}」，候选：{}（请填写完整英文 ID 或精确中文名）",
                    suggestions.join("、")
                ))
            }
        }
        _ => {
            let labels: Vec<&str> = exact_matches
                .iter()
                .map(|(_, label)| label.as_str())
                .collect();
            Err(anyhow!(
                "{kind_label}「{input}」存在多个精确匹配：{}，请改用英文 ID 指定",
                labels.join("、")
            ))
        }
    }
}

/// 解析地区英文 ID 或精确中文名。
fn resolve_region(input: &str) -> Result<RegionId> {
    CATALOG.find_region(input).map(|r| r.id).ok_or_else(|| {
        let available: Vec<String> = CATALOG
            .regions()
            .iter()
            .map(|r| format!("{} / {}", r.id.as_str(), r.name))
            .collect();
        anyhow!("未找到地区「{input}」（可选：{}）", available.join("、"))
    })
}

/// 解析物品英文 ID 或精确中文名。
fn resolve_item(input: &str) -> Result<ItemId> {
    resolve_exact(
        "物品",
        input,
        CATALOG.items().map(|i| (i.id, i.id.as_str(), i.name)),
        "aic-cli data items",
    )
}

/// 解析原子配方英文 ID 或精确中文名。
fn resolve_atomic_recipe(input: &str) -> Result<RecipeId> {
    resolve_exact(
        "原子配方",
        input,
        CATALOG.recipes().map(|r| (r.id, r.id.as_str(), r.name)),
        "aic-cli data recipes",
    )
}

/// 解析工艺单元标识（仅接受自定义组合、内置组合或原子配方的唯一精确 ID / 精确中文名）。
fn resolve_process(input: &str, custom: &[CustomCompositeRecipe]) -> Result<ProcessId> {
    let custom_entries = custom.iter().map(|c| {
        (
            ProcessId::Composite(c.id.clone()),
            c.id.as_str(),
            c.name.as_str(),
        )
    });
    let builtin_composites = CATALOG
        .composite_recipes()
        .iter()
        .map(|c| (ProcessId::Composite(c.id.to_string()), c.id, c.name));
    let atomic_entries = CATALOG
        .recipes()
        .map(|r| (ProcessId::Atomic(r.id), r.id.as_str(), r.name));
    resolve_exact(
        "配方或组合配方",
        input,
        custom_entries
            .chain(builtin_composites)
            .chain(atomic_entries),
        "aic-cli data recipes",
    )
}

/// 解析建筑英文 ID 或精确中文名。
fn resolve_building(input: &str) -> Result<BuildingId> {
    resolve_exact(
        "建筑",
        input,
        CATALOG.buildings().map(|b| (b.id, b.id.as_str(), b.name)),
        "aic-cli data buildings",
    )
}

#[cfg(test)]
mod tests {
    use super::resolve_process;
    use aic_data::RecipeId;
    use aic_planner::ProcessId;

    /// 校验“壤晶废液”精确命中原子配方，而不会被内置组合“壤晶废液（提纯闭环）”子串劫持。
    #[test]
    fn resolve_process_matches_exact_atomic_recipe_without_composite_substring_hijack() {
        let resolved = resolve_process("壤晶废液", &[]).expect("精确原子配方名应解析成功");
        assert_eq!(
            resolved,
            ProcessId::Atomic(RecipeId::MixXirconEffluent),
            "“壤晶废液”应解析为原子配方而非组合工艺"
        );

        let err = resolve_process("壤晶废", &[]).expect_err("不完整子串不得静默模糊命中");
        assert!(
            err.to_string().contains("候选"),
            "未精确命中时应提示候选列表，实际：{err}"
        );
    }
}
