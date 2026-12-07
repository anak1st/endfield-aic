//! `aic sim` 子命令：运行 2Hz 多基地离散仿真验厂并可选对照 `aic-planner` 理论解。

use std::fmt::Write as _;
use std::fs;
use std::time::Instant;

use aic_data::{CATALOG, ItemMatter};
use aic_sim::{FullWarehousePolicy, SimOptions, SimReport, region_simulate};
use anyhow::{Context, Result, bail};

use crate::cli::{SimAction, SimRunArgs};
use crate::commands::layout::load_region_layouts;
use crate::config::load_plan_scenario;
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

    let (region_id, entries) = load_region_layouts(&args.path, args.region.as_deref(), None)?;
    let pairs: Vec<_> = entries.iter().map(|(b, l)| (*b, l)).collect();

    let t0 = Instant::now();
    let report = region_simulate(
        region_id,
        &pairs,
        SimOptions {
            duration_secs,
            warmup_secs,
            warehouse_policy,
            ..SimOptions::default()
        },
    )?;
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let plan_result = match &args.compare {
        Some(plan_path) => {
            let req = load_plan_scenario(plan_path)?;
            Some(aic_planner::plan(&req).context("规划对照求解失败")?)
        }
        None => None,
    };

    let rendered = render_sim_report(&report, plan_result.as_ref(), elapsed_ms);
    if let Some(out_path) = &args.out {
        fs::write(out_path, &rendered)
            .with_context(|| format!("写入仿真报告失败：{}", out_path.display()))?;
        println!("仿真报告已写入：{}", out_path.display());
    } else {
        print!("{rendered}");
    }
    Ok(())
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

fn render_sim_report(
    report: &SimReport,
    plan: Option<&aic_planner::PlanResult>,
    elapsed_ms: f64,
) -> String {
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

    // 若提供规划对照，先展示目标/控产产物实测 vs 理论对照表
    if let Some(plan) = plan {
        let _ = writeln!(out, "【规划理论 vs 仿真稳态对照】");
        let mut cmp = ColumnTable::new(
            &["物品", "角色", "规划总产/min", "仿真总产/min", "仿真净余/交付", "达成率"],
            &[
                Align::Left,
                Align::Left,
                Align::Right,
                Align::Right,
                Align::Right,
                Align::Right,
            ],
        );
        for flow in &plan.items {
            let role = match flow.role {
                aic_planner::ItemFlowRole::Target => "最终目标",
                aic_planner::ItemFlowRole::Controlled => "控产中间",
                _ => continue,
            };
            let sim_stat = report.item_stat(flow.item);
            let sim_prod = sim_stat.map_or(0.0, |s| s.produced_per_min);
            let sim_net = sim_stat.map_or(0.0, |s| s.net_warehouse_per_min);
            let ratio = if flow.production_per_min > 1e-6 {
                sim_prod * 100.0 / flow.production_per_min
            } else {
                100.0
            };
            cmp.add_row(vec![
                CATALOG.item(flow.item).name.to_string(),
                role.to_string(),
                format!("{:.2}", flow.production_per_min),
                format!("{:.2}", sim_prod),
                format!("{:.2}", sim_net),
                format!("{:.1}%", ratio),
            ]);
        }
        out.push_str(&cmp.render());
        out.push('\n');
    }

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
        let matter = match def.matter {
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
