//! 无框线多列对齐依赖树与汇总报表渲染器。
//!
//! 左侧绘制树形层级连接线（默认 Unicode 线条，支持 `--ascii` 纯 ASCII 降级），
//! 右侧利用 `ColumnTable` 实现中英文混排精确列对齐，清晰呈现速率、物流带/管折算、
//! 选用配方、设备台数及折叠/截断标记。

use aic_data::ItemMatter;
use aic_planner::{ItemFlowRole, PlanResult, TreeFoldTag, TreeNode, WarningLevel};

use crate::render::columns::{Align, ColumnTable};

/// 渲染完整规划结果：多列依赖树 + 汇总表（设备 BOM、源头资源、环境、副产、功耗与告警）。
pub fn render_plan_tree(result: &PlanResult, ascii: bool) -> String {
    let mut out = String::new();

    // 标题概要行
    out.push_str(&format!(
        "产线规划报告 · 地区：{}（{}）\n",
        result.region_name,
        result.region.as_str()
    ));
    out.push_str(&render_header_targets(result));
    out.push('\n');

    // 1. 统一多列对齐依赖树（目标树 + 环境维持 + 下方共享中间产物独立树）
    out.push_str("【依赖树】\n");
    let mut table = ColumnTable::new(
        &[
            "依赖链路",
            "速率/min",
            "物流折算",
            "选用配方",
            "设备 / 阵列用量",
        ],
        &[
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Left,
            Align::Left,
        ],
    );

    for root in &result.tree_roots {
        push_tree_rows(&mut table, root, "", true, true, ascii);
    }
    out.push_str(&table.render());
    out.push('\n');

    // 2. 下方汇总表
    out.push_str(&render_summary_tables(result));
    out
}

/// 渲染通用底部汇总区（物品稳态速率、设备 BOM、源头资源、副产物盈余、电网功耗与诊断告警）。
fn render_summary_tables(result: &PlanResult) -> String {
    let mut out = String::new();

    // 物品稳态速率汇总（最终产物 + 控产中间 + 中间产物，按任务节点顺序排列）
    let product_flows: Vec<_> = result
        .items
        .iter()
        .filter(|it| {
            matches!(
                it.role,
                ItemFlowRole::Target | ItemFlowRole::Controlled | ItemFlowRole::Intermediate
            )
        })
        .collect();
    if !product_flows.is_empty() {
        let heading = if result.production_targets.is_empty() {
            "【物品稳态速率（最终产物 / 中间产物）】\n"
        } else {
            "【物品稳态速率（最终产物 / 控产中间 / 中间产物）】\n"
        };
        out.push_str(heading);
        let mut flow_table = ColumnTable::new(
            &[
                "物品",
                "分类",
                "稳态产出/min",
                "内部消耗/min",
                "稳态净产/min",
                "自返料/min",
                "物流折算",
            ],
            &[
                Align::Left,
                Align::Left,
                Align::Right,
                Align::Right,
                Align::Right,
                Align::Right,
                Align::Right,
            ],
        );
        for it in product_flows {
            let role_str = match it.role {
                ItemFlowRole::Target => "最终产物",
                ItemFlowRole::Controlled => "控产中间",
                ItemFlowRole::Intermediate => "中间产物",
                ItemFlowRole::Resource => "源头资源",
                ItemFlowRole::Byproduct => "副产盈余",
            };
            let ret_str = if it.self_return_per_min > 1e-4 {
                fmt_num(it.self_return_per_min)
            } else {
                "-".to_string()
            };
            let unit = match it.matter {
                ItemMatter::Solid => "带",
                ItemMatter::Liquid | ItemMatter::Gas => "管",
            };
            flow_table.add_row(vec![
                it.item_name.clone(),
                role_str.to_string(),
                fmt_num(it.production_per_min),
                fmt_num(it.internal_consumption_per_min),
                fmt_num(it.net_output_per_min),
                ret_str,
                format!("{} {unit}", fmt_num(it.logistics_lines)),
            ]);
        }
        out.push_str(&flow_table.render());
        out.push('\n');
    }

    // 设备清单
    out.push_str("【设备清单】\n");
    let mut bom_table = ColumnTable::new(
        &["建筑设备", "理论台数", "实建台数", "地区上限", "总耗电"],
        &[
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
        ],
    );
    let mut total_actual_buildings = 0u32;
    for entry in &result.bom {
        total_actual_buildings = total_actual_buildings.saturating_add(entry.actual_count);
        let limit_str = match entry.region_limit {
            Some(lim) if entry.at_or_over_limit => format!("{lim} [触顶]"),
            Some(lim) => lim.to_string(),
            None => "-".to_string(),
        };
        bom_table.add_row(vec![
            entry.building_name.clone(),
            fmt_num(entry.exact_count),
            entry.actual_count.to_string(),
            limit_str,
            entry.total_power_usage.to_string(),
        ]);
    }
    out.push_str(&bom_table.render());
    out.push_str(&format!(
        "合计实建设备：{total_actual_buildings} 台 | 总耗电：{} | 协议核心供电：{} | 需额外发电：{}\n\n",
        result.power.total_power_usage,
        result.power.protocol_core_base_output,
        result.power.net_power_required
    ));

    // 明晦阵列直穿过带与阵列理论下限（按过阵物料拆分）
    if !result.formation_lanes.is_empty() {
        out.push_str("【明晦阵列过带与阵列（直穿理论下限）】\n");
        let mut form_table = ColumnTable::new(
            &[
                "阵列类型",
                "过阵物料",
                "净产出/min",
                "过阵总速/min",
                "直穿格 / 连续带",
                "整带数",
                "最少5x5区",
                "所需阵列",
            ],
            &[
                Align::Left,
                Align::Left,
                Align::Right,
                Align::Right,
                Align::Right,
                Align::Right,
                Align::Right,
                Align::Right,
            ],
        );
        for lane in &result.formation_lanes {
            if lane.items.len() == 1 {
                let it = &lane.items[0];
                form_table.add_row(vec![
                    lane.building_name.clone(),
                    format!("{} -> {}", it.input_name, it.output_name),
                    fmt_num(it.net_output_per_min),
                    fmt_num(it.gross_belt_rate_per_min),
                    format!(
                        "{} 格 / {} 带",
                        fmt_num(it.exact_cells),
                        fmt_num(it.continuous_belts)
                    ),
                    format!("{} 带", it.discrete_belts),
                    format!("{} 区", lane.min_zones),
                    format!("{} 阵列", lane.formation_units),
                ]);
            } else {
                for it in &lane.items {
                    form_table.add_row(vec![
                        lane.building_name.clone(),
                        format!("{} -> {}", it.input_name, it.output_name),
                        fmt_num(it.net_output_per_min),
                        fmt_num(it.gross_belt_rate_per_min),
                        format!(
                            "{} 格 / {} 带",
                            fmt_num(it.exact_cells),
                            fmt_num(it.continuous_belts)
                        ),
                        format!("{} 带", it.discrete_belts),
                        "-".to_string(),
                        "-".to_string(),
                    ]);
                }
                form_table.add_row(vec![
                    lane.building_name.clone(),
                    "小计".to_string(),
                    fmt_num(lane.net_output_per_min),
                    fmt_num(lane.gross_belt_rate_per_min),
                    format!(
                        "{} 格 / {} 带",
                        fmt_num(lane.exact_cells),
                        fmt_num(lane.continuous_belts)
                    ),
                    format!("{} 带", lane.discrete_belts),
                    format!("{} 区", lane.min_zones),
                    format!("{} 阵列", lane.formation_units),
                ]);
            }
        }
        out.push_str(&form_table.render());
        out.push('\n');
    }

    // 源头自然资源消耗
    if !result.resources.is_empty() {
        out.push_str("【源头自然资源消耗】\n");
        let mut res_table = ColumnTable::new(
            &[
                "资源",
                "形态",
                "需求速率/min",
                "地区上限/min",
                "上限占比",
                "状态",
            ],
            &[
                Align::Left,
                Align::Left,
                Align::Right,
                Align::Right,
                Align::Right,
                Align::Left,
            ],
        );
        for res in &result.resources {
            let matter = match res.matter {
                ItemMatter::Solid => "固态",
                ItemMatter::Liquid => "液态",
                ItemMatter::Gas => "气态",
            };
            let lim_str = res
                .region_limit
                .map(fmt_num)
                .unwrap_or_else(|| "不限".to_string());
            let pct_str = res
                .utilization_pct
                .map(|p| format!("{p:.1}%"))
                .unwrap_or_else(|| "-".to_string());
            let status = if res.exceeded { "超限!" } else { "正常" };
            res_table.add_row(vec![
                res.item_name.clone(),
                matter.to_string(),
                fmt_num(res.rate_per_min),
                lim_str,
                pct_str,
                status.to_string(),
            ]);
        }
        out.push_str(&res_table.render());
        out.push('\n');
    }

    // 副产物盈余
    if !result.byproducts.is_empty() {
        out.push_str("【净副产物盈余（需消纳/处理）】\n");
        let mut byp_table = ColumnTable::new(
            &["副产物", "形态", "盈余速率/min"],
            &[Align::Left, Align::Left, Align::Right],
        );
        for byp in &result.byproducts {
            let matter = match byp.matter {
                ItemMatter::Solid => "固态",
                ItemMatter::Liquid => "液态",
                ItemMatter::Gas => "气态",
            };
            byp_table.add_row(vec![
                byp.item_name.clone(),
                matter.to_string(),
                fmt_num(byp.rate_per_min),
            ]);
        }
        out.push_str(&byp_table.render());
        out.push('\n');
    }

    // 告警与说明
    if !result.warnings.is_empty() {
        out.push_str("【诊断与告警】\n");
        for w in &result.warnings {
            let prefix = match w.level {
                WarningLevel::Info => "[提示]",
                WarningLevel::Warn => "[告警]",
            };
            out.push_str(&format!("  {prefix} {}\n", w.message));
        }
    }

    out
}

fn push_tree_rows(
    table: &mut ColumnTable,
    node: &TreeNode,
    prefix: &str,
    is_last: bool,
    is_root: bool,
    ascii: bool,
) {
    let branch_label = if is_root {
        node.label.clone()
    } else {
        let connector = match (ascii, is_last) {
            (false, false) => "├─ ",
            (false, true) => "└─ ",
            (true, false) => "|- ",
            (true, true) => "\\- ",
        };
        format!("{prefix}{connector}{}", node.label)
    };

    let rate_str = node
        .rate_per_min
        .map(fmt_num)
        .unwrap_or_else(|| "-".to_string());

    let logistics_str = match (node.rate_per_min, node.matter) {
        (Some(rate), Some(matter)) => {
            let unit = if matter == ItemMatter::Solid {
                "带"
            } else {
                "管"
            };
            format!(
                "{} {unit}",
                fmt_num(rate / matter.channel_capacity_per_min())
            )
        }
        _ => "-".to_string(),
    };

    let recipe_str = match node.tag {
        TreeFoldTag::SharedRef => "(*) 见下".to_string(),
        TreeFoldTag::CycleRef => {
            if ascii {
                "(cycle) 闭环回流".to_string()
            } else {
                "(↻) 闭环回流".to_string()
            }
        }
        _ => node.recipe_name.clone().unwrap_or_else(|| "-".to_string()),
    };

    let mut building_str = if !node.combined_recipes.is_empty() {
        node.combined_recipes
            .iter()
            .map(|part| workload_label(&part.building_name, &part.workload))
            .collect::<Vec<_>>()
            .join(" + ")
    } else {
        match (&node.building_name, &node.workload) {
            (Some(building), Some(workload)) => workload_label(building, workload),
            (Some(building), None) => building.clone(),
            _ => "-".to_string(),
        }
    };
    if node.tag == TreeFoldTag::Capped && building_str != "-" {
        building_str.push_str(" [触顶]");
    }

    table.add_row(vec![
        branch_label,
        rate_str,
        logistics_str,
        recipe_str,
        building_str,
    ]);

    let child_prefix = if is_root {
        String::new()
    } else {
        let seg = match (ascii, is_last) {
            (false, false) => "│  ",
            (false, true) => "   ",
            (true, false) => "|  ",
            (true, true) => "   ",
        };
        format!("{prefix}{seg}")
    };

    let len = node.children.len();
    for (idx, child) in node.children.iter().enumerate() {
        push_tree_rows(table, child, &child_prefix, idx + 1 == len, false, ascii);
    }
}

/// 渲染标题区的目标产物与控产中间产物汇总行。
fn render_header_targets(result: &PlanResult) -> String {
    let mut out = String::new();
    if !result.targets.is_empty() {
        let targets_str: Vec<String> = result
            .targets
            .iter()
            .map(|t| {
                format!(
                    "{} {}/min",
                    aic_data::CATALOG.item(t.item).name,
                    fmt_num(t.rate_per_min)
                )
            })
            .collect();
        out.push_str(&format!("目标产物：{}\n", targets_str.join("，")));
    }
    if !result.production_targets.is_empty() {
        let prod_str: Vec<String> = result
            .production_targets
            .iter()
            .map(|t| {
                format!(
                    "{} {}/min",
                    aic_data::CATALOG.item(t.item).name,
                    fmt_num(t.rate_per_min)
                )
            })
            .collect();
        out.push_str(&format!("控产目标（总产速）：{}\n", prod_str.join("，")));
    }
    out
}

/// 将实体设备用量或阵列用量格式化为便于终端阅读的标签。
fn workload_label(name: &str, workload: &aic_planner::RecipeWorkload) -> String {
    match workload {
        aic_planner::RecipeWorkload::Equipment { exact_machines, .. } => {
            format!("{name} x{}", fmt_num(*exact_machines))
        }
        aic_planner::RecipeWorkload::Array {
            exact_cells,
            discrete_belts,
        } => format!(
            "{name} · {} 带（{} 格）",
            discrete_belts,
            fmt_num(*exact_cells)
        ),
    }
}

/// 紧凑数字格式化（整数省略 `.00`，小数保留最多两位并去尾零）。
fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-4 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
