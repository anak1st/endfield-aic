//! `aic sim` 子命令：运行 2Hz 多基地离散仿真并输出稳态验厂报告。

use std::fmt::Write as _;
use std::fs;
use std::io::{self, IsTerminal, Write as _};
use std::time::{Duration, Instant};

use aic_data::{CATALOG, ItemMatter};
use aic_sim::{
    FullWarehousePolicy, PowerMode, SimOptions, SimReport, TICKS_PER_SEC,
    region_simulate_with_progress,
};
use anyhow::{Context, Result, bail};

use crate::cli::{SimAction, SimRunArgs};
use crate::commands::layout::load_region_layouts;
use crate::render::columns::{Align, ColumnTable};

pub fn run(action: SimAction) -> Result<()> {
    match action {
        SimAction::Run(args) => run_sim(args),
    }
}

fn run_sim(args: SimRunArgs) -> Result<()> {
    let duration_secs = parse_duration_secs(&args.duration)?;
    let warmup_secs = parse_duration_secs(&args.warmup)?;
    if warmup_secs >= duration_secs {
        bail!("预热时长（{warmup_secs}s）必须小于总仿真时长（{duration_secs}s）");
    }
    let warehouse_policy = match args.policy.as_str() {
        "out-before-in" => FullWarehousePolicy::OutBeforeIn,
        "converge" => FullWarehousePolicy::MultiPassConverge,
        "strict" => FullWarehousePolicy::SinglePassStrict,
        other => bail!("未知满仓边界策略：{other}（可选：out-before-in | converge | strict）"),
    };
    let power_mode = match args.power_mode.as_str() {
        "strict" => PowerMode::Strict,
        "infinite" => PowerMode::Infinite,
        other => bail!("未知电力仿真模式：{other}（可选：strict | infinite）"),
    };

    let (region_id, entries) = load_region_layouts(&args.path, args.region.as_deref(), None)?;
    let pairs: Vec<_> = entries.iter().map(|(b, l)| (*b, l)).collect();

    let t0 = Instant::now();
    let show_progress = io::stderr().is_terminal();
    let mut last_draw: Option<Instant> = None;
    let result = region_simulate_with_progress(
        region_id,
        &pairs,
        SimOptions {
            duration_secs,
            warmup_secs,
            power_mode,
            warehouse_policy,
            ..SimOptions::default()
        },
        |done, total| {
            if !show_progress {
                return;
            }
            let now = Instant::now();
            if done > 0
                && done < total
                && let Some(prev) = last_draw
                && now.duration_since(prev) < Duration::from_millis(80)
            {
                return;
            }
            last_draw = Some(now);
            draw_progress(done, total, now.duration_since(t0));
        },
    );
    if show_progress {
        clear_progress_line();
    }
    let report = result?;
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let rendered = render_sim_report(&report, elapsed_ms);
    if let Some(out_path) = &args.out {
        fs::write(out_path, &rendered)
            .with_context(|| format!("写入仿真报告失败：{}", out_path.display()))?;
        println!("仿真报告已写入：{}", out_path.display());
    } else {
        print!("{rendered}");
    }
    Ok(())
}

fn draw_progress(done: u64, total: u64, elapsed: Duration) {
    const BAR_WIDTH: usize = 24;
    let ratio = if total == 0 {
        1.0
    } else {
        (done as f64 / total as f64).clamp(0.0, 1.0)
    };
    let filled = (ratio * BAR_WIDTH as f64).round() as usize;
    let bar = format!("{}{}", "█".repeat(filled), "░".repeat(BAR_WIDTH - filled));

    let done_secs = done / TICKS_PER_SEC;
    let total_secs = total / TICKS_PER_SEC;
    let sim_span = format_sim_progress(done_secs, total_secs);
    let elapsed_secs = elapsed.as_secs_f64();
    let eta = if done == 0 || elapsed_secs < 0.2 {
        "--".to_string()
    } else if done >= total {
        "0.0s".to_string()
    } else {
        let rem = elapsed_secs * (total - done) as f64 / done as f64;
        format_wall_secs(rem)
    };

    let mut stderr = io::stderr().lock();
    let _ = write!(
        stderr,
        "\r\x1b[2K仿真进度 [{bar}] {:5.1}% | {sim_span} | 已耗时 {} | 剩余 {eta}",
        ratio * 100.0,
        format_wall_secs(elapsed_secs)
    );
    let _ = stderr.flush();
}

fn clear_progress_line() {
    let mut stderr = io::stderr().lock();
    let _ = write!(stderr, "\r\x1b[2K");
    let _ = stderr.flush();
}

fn format_sim_progress(done_secs: u64, total_secs: u64) -> String {
    if total_secs >= 3600 {
        format!(
            "{:.1}h/{:.1}h",
            done_secs as f64 / 3600.0,
            total_secs as f64 / 3600.0
        )
    } else if total_secs >= 60 {
        format!("{}m/{}m", done_secs / 60, total_secs / 60)
    } else {
        format!("{done_secs}s/{total_secs}s")
    }
}

fn format_wall_secs(secs: f64) -> String {
    if secs >= 60.0 {
        let total = secs.round() as u64;
        format!("{}m{:02}s", total / 60, total % 60)
    } else {
        format!("{secs:.1}s")
    }
}

fn parse_duration_secs(raw: &str) -> Result<u64> {
    let s = raw.trim();
    if let Some(m) = s.strip_suffix('m') {
        let v: u64 = m.parse().with_context(|| format!("非法时长：{raw}"))?;
        Ok(v * 60)
    } else if let Some(h) = s.strip_suffix('h') {
        let v: u64 = h.parse().with_context(|| format!("非法时长：{raw}"))?;
        Ok(v * 3600)
    } else if let Some(sec) = s.strip_suffix('s') {
        sec.parse().with_context(|| format!("非法时长：{raw}"))
    } else {
        s.parse().with_context(|| format!("非法时长：{raw}"))
    }
}

fn render_sim_report(report: &SimReport, elapsed_ms: f64) -> String {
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
        "仿真时长：{}min（预热 {}min，稳态窗口 {}min，2Hz）| 真实耗时：{:.0} ms",
        report.duration_secs / 60,
        report.warmup_secs / 60,
        report.measure_secs / 60,
        elapsed_ms
    );
    let _ = writeln!(
        out,
        "全区耗电：{}W | 平均发电：{:.0}W\n",
        report.power_demand, report.avg_power_generation
    );

    // 源头自然资源消耗与地区上限占比
    let _ = writeln!(out, "【源头自然资源实测】");
    let mut res_tbl = ColumnTable::new(
        &["资源", "形态", "实测消耗/min", "外圈供给/min", "地区上限/min", "占比"],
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
        if def.category != aic_data::ItemCategory::NaturalResource {
            continue;
        }
        let matter = match def.matter() {
            ItemMatter::Solid => "固态",
            ItemMatter::Liquid => "液态",
            ItemMatter::Gas => "气态",
        };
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
            _ => ("不限".to_string(), "-".to_string()),
        };
        res_tbl.add_row(vec![
            def.name.to_string(),
            matter.to_string(),
            format!("{:.2}", stat.consumed_per_min),
            format!("{:.2}", stat.external_in_per_min),
            lim_str,
            pct_str,
        ]);
    }
    out.push_str(&res_tbl.render());
    out.push('\n');

    // 工业产物与可用道具稳态速率
    let _ = writeln!(out, "【产物稳态吞吐（个/min）】");
    let mut prod_tbl = ColumnTable::new(
        &["物品", "总产出", "总消耗", "总仓净增", "重建交付", "末尾库存"],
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
        if def.category == aic_data::ItemCategory::NaturalResource {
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

    // 设备利用率汇总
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
