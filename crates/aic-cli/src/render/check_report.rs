//! 基地静态校验汇总报告渲染器。

use std::fmt::Write as _;

use aic_data::{CATALOG, RegionId};
use aic_sim::ValidationReport;

use crate::render::columns::{Align, ColumnTable};
use crate::render::fmt::validation_status_zh;

/// 将整组基地静态校验结果渲染为无框线列对齐汇总表与详细诊断文本，并返回阻塞性错误总数。
pub fn render_check_report(
    title: &str,
    region: RegionId,
    reports: &[ValidationReport],
) -> (String, usize) {
    let region_def = CATALOG.region(region);
    let mut table = ColumnTable::new(
        &[
            "区域基地",
            "尺寸",
            "地面占用",
            "传送带",
            "管道",
            "建筑数",
            "耗电",
            "结果",
        ],
        &[
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Left,
        ],
    );

    let mut total_errors = 0usize;
    let mut details = Vec::new();
    for rep in reports {
        let b_total: u32 = rep.building_counts.values().sum();
        total_errors += rep.errors.len();
        table.add_row(vec![
            format!("{}（{}）", rep.zone_name, rep.zone),
            format!("{}×{}", rep.width, rep.height),
            format!("{:.1}%", rep.occupancy_percent()),
            format!("{} 格", rep.belt_cells),
            format!("{} 格", rep.pipe_cells),
            format!("{b_total} 台"),
            format!("{}W", rep.power_demand),
            validation_status_zh(rep),
        ]);
        for e in &rep.errors {
            details.push(format!("  [错误][{}] {e}", rep.zone_name));
        }
        for w in &rep.warnings {
            details.push(format!("  [告警][{}] {w}", rep.zone_name));
        }
        for info in &rep.infos {
            details.push(format!("  [提示][{}] {info}", rep.zone_name));
        }
    }

    let mut out = String::new();
    let _ = writeln!(out, "{title} · 地区：{}（{}）\n", region_def.name, region);
    out.push_str(&table.render());
    if !details.is_empty() {
        let _ = writeln!(out, "\n【详细诊断】");
        for line in details {
            let _ = writeln!(out, "{line}");
        }
    }
    (out, total_errors)
}
