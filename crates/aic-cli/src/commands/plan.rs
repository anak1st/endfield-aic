//! `aic plan` 产线规划子命令实现。

use std::fs;

use aic_planner::{PlanRequest, PlanTarget, plan};
use anyhow::{Context, Result, anyhow};

use crate::cli::{PlanArgs, PlanFormat};
use crate::config::{load_plan_scenario, resolve_item, resolve_recipe, resolve_region};
use crate::render::{export, tree};

/// 执行 `aic plan` 子命令。
pub fn run(args: PlanArgs) -> Result<()> {
    // 1. 优先从配置文件加载基础请求，或根据命令行参数新建请求。
    let mut request = if let Some(ref cfg_path) = args.config {
        load_plan_scenario(cfg_path)?
    } else {
        let region_str = args
            .region
            .as_deref()
            .unwrap_or("wuling");
        let region = resolve_region(region_str)?;
        PlanRequest::new(region, Vec::new())
    };

    // 2. 应用命令行覆写参数（地区、目标、配方优先级、禁用、外部直供、上限开关）。
    if let Some(ref r) = args.region {
        request.region = resolve_region(r)?;
    }

    if !args.target.is_empty() {
        let mut parsed_targets = Vec::new();
        for raw in &args.target {
            for part in raw.split([',', '，']) {
                let piece = part.trim();
                if piece.is_empty() {
                    continue;
                }
                let (item_str, rate_str) = piece
                    .split_once([':', '：', '='])
                    .ok_or_else(|| {
                        anyhow!(
                            "目标参数格式错误：「{piece}」，请使用 `物品名:每分钟速率`（如 `高容武陵电池:6`）"
                        )
                    })?;
                let item = resolve_item(item_str)?;
                let rate_per_min: f64 = rate_str
                    .trim()
                    .parse()
                    .with_context(|| format!("目标「{item_str}」的速率「{rate_str}」不是有效数字"))?;
                parsed_targets.push(PlanTarget { item, rate_per_min });
            }
        }
        request.targets = parsed_targets;
    }

    for raw in &args.produce {
        for part in raw.split([',', '，']) {
            let piece = part.trim();
            if piece.is_empty() {
                continue;
            }
            let (item_str, rate_str) = piece.split_once([':', '：', '=']).ok_or_else(|| {
                anyhow!("控产参数格式错误：「{piece}」，请使用 `物品名:每分钟总产速` 格式")
            })?;
            let item = resolve_item(item_str)?;
            let rate_per_min: f64 = rate_str
                .trim()
                .parse()
                .with_context(|| format!("控产物料「{item_str}」的速率「{rate_str}」不是有效数字"))?;
            request.production_targets.insert(item, rate_per_min);
        }
    }

    for raw in &args.recipe {
        let (item_str, recipes_str) = raw.split_once('=').ok_or_else(|| {
            anyhow!("配方覆写格式错误：「{raw}」，请使用 `物品=配方1,配方2` 格式")
        })?;
        let item = resolve_item(item_str)?;
        let mut rids = Vec::new();
        for r in recipes_str.split([',', '，']) {
            let trimmed = r.trim();
            if !trimmed.is_empty() {
                rids.push(resolve_recipe(trimmed)?);
            }
        }
        if rids.is_empty() {
            return Err(anyhow!("物品「{item_str}」的配方覆写列表不能为空"));
        }
        request.recipe_overrides.insert(item, rids);
    }

    for raw in &args.disable_recipe {
        for r in raw.split([',', '，']) {
            let trimmed = r.trim();
            if !trimmed.is_empty() {
                request.disabled_recipes.insert(resolve_recipe(trimmed)?);
            }
        }
    }

    for raw in &args.external {
        for i in raw.split([',', '，']) {
            let trimmed = i.trim();
            if !trimmed.is_empty() {
                request.external_inputs.insert(resolve_item(trimmed)?);
            }
        }
    }

    if args.no_building_limits {
        request.enforce_building_limits = false;
    }

    // 3. 调用核心规划引擎。
    let result = plan(&request).map_err(|e| anyhow!("{e}"))?;

    // 4. 渲染或导出。
    let rendered = match args.format {
        PlanFormat::Tree => tree::render_plan_tree(&result, args.ascii),
        PlanFormat::Table => tree::render_plan_table(&result),
        PlanFormat::Json => export::export_json(&result)?,
        PlanFormat::Mermaid => export::export_mermaid(&result),
        PlanFormat::Dot => export::export_dot(&result),
    };

    if let Some(ref out_path) = args.out {
        fs::write(out_path, &rendered)
            .with_context(|| format!("写入输出文件失败：{}", out_path.display()))?;
        println!("已导出规划结果至：{}", out_path.display());
    } else {
        print!("{rendered}");
    }

    Ok(())
}
