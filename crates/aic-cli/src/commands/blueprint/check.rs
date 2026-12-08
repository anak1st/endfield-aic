//! `aic blueprint check`：蓝图落位静态校验与汇总表输出。

use aic_blueprint::load_region_blueprints;
use aic_data::CATALOG;
use aic_sim::factory_validate;
use anyhow::{Result, bail};

use crate::cli::BlueprintTargetArgs;
use crate::render::columns::{Align, ColumnTable};

/// 执行单个蓝图文件或整个地区蓝图目录的静态校验并输出汇总表。
pub fn run(target: &BlueprintTargetArgs) -> Result<()> {
    let loaded = load_region_blueprints(
        &target.path,
        target.region.as_deref(),
        target.zone.as_deref(),
    )?;
    let region_def = CATALOG.region(loaded.region);
    let factories = loaded.to_factories();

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
    for (base, factory) in &factories {
        let rep = factory_validate(base, factory)?;
        let b_total: u32 = rep.building_counts.values().sum();
        let status = if rep.is_valid() {
            if rep.warnings.is_empty() {
                "通过".to_string()
            } else {
                format!("通过（{} 告警）", rep.warnings.len())
            }
        } else {
            total_errors += rep.errors.len();
            format!("失败（{} 错误）", rep.errors.len())
        };
        table.add_row(vec![
            format!("{}（{}）", rep.zone_name, rep.zone),
            format!("{}×{}", rep.width, rep.height),
            format!("{:.1}%", rep.occupancy_percent()),
            format!("{} 格", rep.belt_cells),
            format!("{} 格", rep.pipe_cells),
            format!("{b_total} 台"),
            format!("{}W", rep.power_demand),
            status,
        ]);
        for e in rep.errors {
            details.push(format!("  [错误][{}] {e}", rep.zone_name));
        }
        for w in rep.warnings {
            details.push(format!("  [告警][{}] {w}", rep.zone_name));
        }
    }

    println!(
        "蓝图静态校验 · 地区：{}（{}）\n",
        region_def.name, loaded.region
    );
    print!("{}", table.render());
    if !details.is_empty() {
        println!("\n【详细诊断】");
        for line in details {
            println!("{line}");
        }
    }
    if total_errors > 0 {
        bail!("蓝图静态校验未通过（共 {total_errors} 处错误）");
    }
    Ok(())
}
