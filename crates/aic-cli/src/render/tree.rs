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

    // 1. 多列对齐依赖树（顶层目标产线）
    let tree_heading = if result.shared_trees.is_empty() {
        "【依赖树】\n"
    } else {
        "【依赖树 · 目标产线】\n"
    };
    out.push_str(tree_heading);
    let mut table = ColumnTable::new(
        &["依赖链路", "速率/min", "物流折算", "选用配方", "设备与台数", "标记/备注"],
        &[
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Left,
            Align::Left,
            Align::Left,
        ],
    );

    for root in &result.tree_roots {
        push_tree_rows(&mut table, root, "", true, true, ascii);
    }
    out.push_str(&table.render());
    out.push('\n');

    // 1.5. 独立抽取的共享中间产线树
    if !result.shared_trees.is_empty() {
        out.push_str("【共享中间产线（独立抽取）】\n");
        let mut shared_table = ColumnTable::new(
            &["共享产线", "速率/min", "物流折算", "选用配方", "设备与台数", "标记/备注"],
            &[
                Align::Left,
                Align::Right,
                Align::Right,
                Align::Left,
                Align::Left,
                Align::Left,
            ],
        );
        for root in &result.shared_trees {
            push_tree_rows(&mut shared_table, root, "", true, true, ascii);
        }
        out.push_str(&shared_table.render());
        out.push('\n');
    }

    // 2. 下方汇总表
    out.push_str(&render_summary_tables(result));
    out
}

/// 仅渲染紧凑汇总表（对应 `--format table`：工艺明细、设备 BOM、源头资源、副产、功耗与告警）。
pub fn render_plan_table(result: &PlanResult) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "产线规划汇总 · 地区：{}（{}）\n",
        result.region_name,
        result.region.as_str()
    ));
    out.push_str(&render_header_targets(result));
    out.push('\n');

    // 全局配方运行明细表
    out.push_str("【活跃配方明细（全局合并）】\n");
    let mut rtable = ColumnTable::new(
        &["配方", "执行设备", "理论台数", "实建台数", "主产物产出/min", "激活消耗/min"],
        &[
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Left,
            Align::Left,
        ],
    );
    for rs in &result.recipes {
        let outputs_str = if rs.outputs.is_empty() {
            "-".to_string()
        } else {
            rs.outputs
                .iter()
                .map(|&(id, rate)| format!("{} {}", aic_data::CATALOG.item(id).name, fmt_num(rate)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let act_str = if rs.activation_inputs.is_empty() {
            "-".to_string()
        } else {
            rs.activation_inputs
                .iter()
                .map(|&(id, rate)| format!("{} {}", aic_data::CATALOG.item(id).name, fmt_num(rate)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        rtable.add_row(vec![
            rs.recipe_name.clone(),
            rs.building_name.clone(),
            fmt_num(rs.machines),
            rs.actual_machines.to_string(),
            outputs_str,
            act_str,
        ]);
    }
    out.push_str(&rtable.render());
    out.push('\n');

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

    // 设备清单 BOM
    out.push_str("【设备清单（BOM）】\n");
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

    // 源头自然资源消耗
    if !result.resources.is_empty() {
        out.push_str("【源头自然资源消耗】\n");
        let mut res_table = ColumnTable::new(
            &["资源", "形态", "需求速率/min", "地区上限/min", "上限占比", "状态"],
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
        (Some(rate), Some(ItemMatter::Solid)) => format!("{} 带", fmt_num(rate / 30.0)),
        (Some(rate), Some(ItemMatter::Liquid | ItemMatter::Gas)) => {
            format!("{} 管", fmt_num(rate / 120.0))
        }
        _ => "-".to_string(),
    };

    let recipe_str = node
        .recipe_name
        .clone()
        .unwrap_or_else(|| "-".to_string());

    let building_str = match (&node.building_name, node.machines) {
        (Some(b), Some(m)) => format!("{b} x{}", fmt_num(m)),
        (Some(b), None) => b.clone(),
        _ => "-".to_string(),
    };

    let tag_str = match node.tag {
        TreeFoldTag::None => "",
        TreeFoldTag::SharedRef => "(*)",
        TreeFoldTag::CycleRef => {
            if ascii {
                "(cycle)"
            } else {
                "(↻)"
            }
        }
        TreeFoldTag::Capped => "[触顶]",
        TreeFoldTag::Unmet => "[缺口]",
    };
    let note_cell = match (tag_str, &node.note) {
        ("", None) => "-".to_string(),
        ("", Some(n)) => n.clone(),
        (t, None) => t.to_string(),
        (t, Some(n)) => format!("{t} {n}"),
    };

    table.add_row(vec![
        branch_label,
        rate_str,
        logistics_str,
        recipe_str,
        building_str,
        note_cell,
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

/// 紧凑数字格式化（整数省略 `.00`，小数保留最多两位并去尾零）。
pub(crate) fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-4 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
