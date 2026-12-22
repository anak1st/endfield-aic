//! 离散仿真验厂报告与地区存档状态概览渲染器。

use std::fmt::Write as _;

use aic_data::{CATALOG, ItemCategory};
use aic_sim::{SaveSummary, SimReport};

use crate::render::columns::{Align, ColumnTable};
use crate::render::fmt::{format_sim_duration, item_category_zh, matter_zh};

/// 将离散仿真报告渲染为多段无框线终端文本报表。
pub fn render_sim_report(report: &SimReport, elapsed_ms: f64) -> String {
    let mut out = String::new();
    let region_def = CATALOG.region(report.region);
    let base_names: Vec<String> = report
        .bases
        .iter()
        .map(|b| format!("{}({}×{})", b.zone_name, b.width, b.height))
        .collect();

    let _ = writeln!(
        out,
        "离散仿真验厂报告 · 地区：{}（{}）",
        region_def.name, report.region
    );
    let _ = writeln!(out, "参与基地：{}", base_names.join(" + "));
    let _ = writeln!(
        out,
        "本次推进：{}（世界时刻 {}，剔除预热 {}，稳态观测 {}，2Hz）| 真实耗时：{:.0} ms",
        format_sim_duration(report.duration_secs),
        format_sim_duration(report.world_secs),
        format_sim_duration(report.warmup_secs),
        format_sim_duration(report.measure_secs),
        elapsed_ms
    );
    if report.sampled {
        let _ = writeln!(
            out,
            "全区耗电：{}W | 平均发电：{:.0}W\n",
            report.power_demand, report.avg_power_generation
        );
    } else {
        let _ = writeln!(
            out,
            "全区耗电：{}W | 平均发电：未采样\n",
            report.power_demand
        );
    }

    // 1. 源头自然资源消耗与地区上限占比
    let _ = writeln!(out, "【源头自然资源实测】");
    let mut res_tbl = ColumnTable::new(
        &[
            "资源",
            "形态",
            "实测消耗/min",
            "外圈供给/min",
            "地区上限/min",
            "占比",
        ],
        &[
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
        ],
    );
    for stat in &report.item_flows {
        let def = CATALOG.item(stat.item);
        if def.category != ItemCategory::NaturalResource {
            continue;
        }
        let limit = region_def
            .resource_limits
            .iter()
            .find(|r| r.item == stat.item)
            .map(|r| r.per_min);
        let (lim_str, pct_str) = match limit {
            Some(l) if l > 0.0 => (
                format!("{l:.0}"),
                format!("{:.1}%", stat.consumed_per_min * 100.0 / l),
            ),
            Some(_) => ("0".to_string(), "-".to_string()),
            None => ("不限".to_string(), "-".to_string()),
        };
        res_tbl.add_row(vec![
            def.name.to_string(),
            matter_zh(def.matter()).to_string(),
            format!("{:.2}", stat.consumed_per_min),
            format!("{:.2}", stat.external_in_per_min),
            lim_str,
            pct_str,
        ]);
    }
    out.push_str(&res_tbl.render());
    out.push('\n');

    // 2. 工业产物与可用道具稳态速率
    let _ = writeln!(out, "【产物稳态吞吐（个/min）】");
    let mut prod_tbl = ColumnTable::new(
        &[
            "物品",
            "总产出",
            "总消耗",
            "总仓净增",
            "重建交付",
            "末尾库存",
        ],
        &[
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
        ],
    );
    for stat in &report.item_flows {
        let def = CATALOG.item(stat.item);
        if def.category == ItemCategory::NaturalResource {
            continue;
        }
        prod_tbl.add_row(vec![
            def.name.to_string(),
            format!("{:.2}", stat.produced_per_min),
            format!("{:.2}", stat.consumed_per_min),
            format!("{:.2}", stat.net_warehouse_per_min),
            format!("{:.2}", stat.rebuilding_per_min),
            stat.final_stock.to_string(),
        ]);
    }
    out.push_str(&prod_tbl.render());
    out.push('\n');

    // 3. 设备利用率汇总
    let _ = writeln!(out, "【生产设备利用率】");
    let mut mach_tbl = ColumnTable::new(
        &["设备", "台数", "平均开工率", "平均阻塞率", "溢流清理"],
        &[
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
        ],
    );
    for m in &report.machine_stats {
        mach_tbl.add_row(vec![
            CATALOG.building(m.building).name.to_string(),
            m.count.to_string(),
            format!("{:.1}%", m.avg_utilization_pct),
            format!("{:.1}%", m.avg_blocked_pct),
            m.overflow_cleared.to_string(),
        ]);
    }
    out.push_str(&mach_tbl.render());

    if !report.warnings.is_empty() {
        let _ = writeln!(out, "\n【诊断与告警】");
        for w in &report.warnings {
            let _ = writeln!(out, "  [告警] {w}");
        }
    }

    out
}

/// 将地区存档概览（`SaveSummary`）渲染为易读的终端摘要文本。
pub fn render_save_info(summary: &SaveSummary) -> String {
    let mut out = String::new();
    let region_def = CATALOG.region(summary.region);
    let runtime_desc = if summary.has_runtime {
        format!(
            "已推进至 {}（tick {}）· 在途格槽 {} 个 · 电网：{}",
            format_sim_duration(summary.world_secs),
            summary.tick,
            summary.in_transit_items,
            if summary.power_outage {
                "断电"
            } else {
                "正常"
            }
        )
    } else {
        "初始冷启动存档（tick 0，尚未推进运行态）".to_string()
    };

    let _ = writeln!(
        out,
        "地区存档概览 · 地区：{}（{}）· 存档版本 v{}",
        region_def.name, summary.region, summary.version
    );
    let _ = writeln!(out, "运行态：{runtime_desc}\n");

    let _ = writeln!(out, "【基地列表】");
    let mut base_tbl = ColumnTable::new(
        &["区域基地", "建设点", "尺寸", "建筑数", "传送带段", "管道段"],
        &[
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
        ],
    );
    for b in &summary.bases {
        base_tbl.add_row(vec![
            format!("{}（{}）", b.zone_name, b.zone),
            b.base_name.clone(),
            format!("{}×{}", b.width, b.height),
            b.building_count.to_string(),
            b.belt_segments.to_string(),
            b.pipe_segments.to_string(),
        ]);
    }
    out.push_str(&base_tbl.render());

    if !summary.warehouse.is_empty() {
        let _ = writeln!(out, "\n【共享总仓当前库存】");
        let mut wh_tbl = ColumnTable::new(
            &["物品", "分类", "形态", "库存"],
            &[Align::Left, Align::Left, Align::Left, Align::Right],
        );
        for (&item, &count) in &summary.warehouse {
            let def = CATALOG.item(item);
            wh_tbl.add_row(vec![
                def.name.to_string(),
                item_category_zh(def.category).to_string(),
                matter_zh(def.matter()).to_string(),
                count.to_string(),
            ]);
        }
        out.push_str(&wh_tbl.render());
    }

    out
}
