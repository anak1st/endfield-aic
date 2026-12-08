//! `aic data` 子命令实现。
//!
//! 提供内置静态游戏数据的终端无框线对齐查询（物品、建筑、配方、地区）。

use aic_data::{
    BaseKind, BuildingCategory, BuildingDef, BuildingMode, CATALOG, Direction, ItemCategory,
    ItemMatter, PortFlow, PortKind, WarehouseBusSpec,
};
use anyhow::Result;

use crate::cli::DataAction;
use crate::render::columns::{Align, ColumnTable};

/// 执行 `aic data` 子命令。
pub fn run(action: DataAction) -> Result<()> {
    match action {
        DataAction::Items { query } => print_items(query.as_deref()),
        DataAction::Buildings { query } => print_buildings(query.as_deref()),
        DataAction::Recipes { query } => print_recipes(query.as_deref()),
        DataAction::Regions => print_regions(),
    }
}

fn mode_zh(m: BuildingMode) -> &'static str {
    match m {
        BuildingMode::Normal => "基础",
        BuildingMode::Solid => "固体",
        BuildingMode::Liquid => "液体",
        BuildingMode::Gas => "气体",
    }
}

fn modes_summary(modes: &[BuildingMode]) -> String {
    modes
        .iter()
        .map(|&m| mode_zh(m))
        .collect::<Vec<_>>()
        .join("+")
}

fn matter_zh(m: ItemMatter) -> &'static str {
    match m {
        ItemMatter::Solid => "固态",
        ItemMatter::Liquid => "液态",
        ItemMatter::Gas => "气态",
    }
}

fn category_zh(c: ItemCategory) -> &'static str {
    match c {
        ItemCategory::NaturalResource => "自然资源",
        ItemCategory::IndustrialProduct => "工业产物",
        ItemCategory::UsableItem => "可用道具",
        ItemCategory::FunctionalItem => "功能道具",
    }
}

fn building_category_zh(c: BuildingCategory) -> &'static str {
    match c {
        BuildingCategory::Logistics => "物流设备",
        BuildingCategory::ResourceExtraction => "资源开采",
        BuildingCategory::Warehouse => "仓库存取",
        BuildingCategory::BasicProduction => "基础生产",
        BuildingCategory::AdvancedManufacturing => "合成制造",
        BuildingCategory::Power => "电力供应",
        BuildingCategory::Functional => "功能设备",
        BuildingCategory::CombatSupport => "战斗辅助",
    }
}

fn base_kind_zh(k: BaseKind) -> &'static str {
    match k {
        BaseKind::MainBase => "主基地",
        BaseKind::SubBase => "副基地",
    }
}

fn dir_zh(d: Direction) -> &'static str {
    match d {
        Direction::North => "北",
        Direction::East => "东",
        Direction::South => "南",
        Direction::West => "西",
    }
}

fn warehouse_bus_zh(spec: WarehouseBusSpec) -> String {
    match spec {
        WarehouseBusSpec::FixedPerimeter { edges } => {
            let sides = edges
                .iter()
                .map(|&d| dir_zh(d))
                .collect::<Vec<_>>()
                .join("、");
            format!("界外全覆盖（{sides}）")
        }
        WarehouseBusSpec::BuildableComponents {
            max_sources,
            max_segments,
        } => {
            let src = max_sources.map_or_else(|| "待核实".into(), |v| format!("≤{v}"));
            let seg = max_segments.map_or_else(|| "待核实".into(), |v| format!("≤{v}"));
            format!("自建源桩({src}) + 基段({seg})")
        }
    }
}

fn building_limits_zh(limits: &[(aic_data::BuildingId, u32)]) -> String {
    if limits.is_empty() {
        return "-".into();
    }
    limits
        .iter()
        .map(|&(bid, max)| format!("{} ≤ {} 台", CATALOG.building(bid).name, max))
        .collect::<Vec<_>>()
        .join("、")
}

fn port_summary(b: &BuildingDef) -> String {
    if b.ports.is_empty() {
        return "-".into();
    }
    let bi = b
        .ports
        .iter()
        .filter(|p| p.kind == PortKind::Belt && p.flow == PortFlow::Input)
        .count();
    let bo = b
        .ports
        .iter()
        .filter(|p| p.kind == PortKind::Belt && p.flow == PortFlow::Output)
        .count();
    let pa = b
        .ports
        .iter()
        .filter(|p| p.kind == PortKind::Pipe && p.flow == PortFlow::ActivationInput)
        .count();
    let pi = b
        .ports
        .iter()
        .filter(|p| p.kind == PortKind::Pipe && p.flow == PortFlow::Input)
        .count();
    let po = b
        .ports
        .iter()
        .filter(|p| p.kind == PortKind::Pipe && p.flow == PortFlow::Output)
        .count();
    let mut parts = Vec::new();
    if bi > 0 || bo > 0 {
        parts.push(format!("带 {bi}进/{bo}出"));
    }
    if pa > 0 || pi > 0 || po > 0 {
        if pa > 0 {
            parts.push(format!("管 {pa}激/{pi}进/{po}出"));
        } else {
            parts.push(format!("管 {pi}进/{po}出"));
        }
    }
    parts.join(" ")
}

fn format_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.2}")
    }
}

fn format_recipe_io(items: &[aic_data::ItemAmount], cycles_per_min: f64) -> String {
    if items.is_empty() {
        return "-".into();
    }
    items
        .iter()
        .map(|a| {
            let name = CATALOG.item(a.item).name;
            let rate = a.amount * cycles_per_min;
            format!("{name} x{} ({}/min)", format_num(a.amount), format_num(rate))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn print_items(query: Option<&str>) -> Result<()> {
    let items = CATALOG.search_items(query.unwrap_or(""));
    let mut table = ColumnTable::new(
        &["ID", "名称", "形态", "分类", "堆叠"],
        &[
            Align::Left,
            Align::Left,
            Align::Left,
            Align::Left,
            Align::Right,
        ],
    );
    for item in items {
        table.add_row(vec![
            item.id.as_str().into(),
            item.name.into(),
            matter_zh(item.matter()).into(),
            category_zh(item.category).into(),
            item.stack()
                .map_or_else(|| "-".into(), |s| s.to_string()),
        ]);
    }
    print!("{}", table.render());
    Ok(())
}

fn print_buildings(query: Option<&str>) -> Result<()> {
    let q = query.unwrap_or("").trim();
    let lower = q.to_lowercase();
    let mut table = ColumnTable::new(
        &["ID", "名称", "分类", "版本", "模式", "占地", "耗电", "端口概要"],
        &[
            Align::Left,
            Align::Left,
            Align::Left,
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Left,
        ],
    );
    for b in CATALOG.buildings() {
        if !q.is_empty()
            && !b.id.as_str().contains(&lower)
            && !b.name.contains(q)
            && !building_category_zh(b.category).contains(q)
        {
            continue;
        }
        table.add_row(vec![
            b.id.as_str().into(),
            b.name.into(),
            building_category_zh(b.category).into(),
            b.introduced_in.as_str().into(),
            modes_summary(b.modes),
            format!("{}x{}", b.width, b.height),
            b.power_demand().to_string(),
            port_summary(b),
        ]);
    }
    print!("{}", table.render());
    Ok(())
}

fn print_recipes(query: Option<&str>) -> Result<()> {
    let q = query.unwrap_or("").trim();
    let lower = q.to_lowercase();
    let mut table = ColumnTable::new(
        &["ID", "名称", "版本", "设备", "周期", "输入", "输出"],
        &[
            Align::Left,
            Align::Left,
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Left,
            Align::Left,
        ],
    );
    for r in CATALOG.recipes() {
        if !q.is_empty() {
            let matches_self = r.id.as_str().contains(&lower) || r.name.contains(q);
            let matches_io = r.inputs.iter().chain(r.outputs.iter()).any(|io| {
                let item = CATALOG.item(io.item);
                item.id.as_str().contains(&lower) || item.name.contains(q)
            });
            if !matches_self && !matches_io {
                continue;
            }
        }
        let b_names = r
            .buildings
            .iter()
            .map(|&id| CATALOG.building(id).name)
            .collect::<Vec<_>>()
            .join("/");
        let cpm = r.cycles_per_min();
        table.add_row(vec![
            r.id.as_str().into(),
            r.name.into(),
            r.introduced_in.as_str().into(),
            b_names,
            format!("{}s", format_num(r.duration_secs)),
            format_recipe_io(r.inputs, cpm),
            format_recipe_io(r.outputs, cpm),
        ]);
    }
    print!("{}", table.render());
    Ok(())
}

fn print_regions() -> Result<()> {
    for region in CATALOG.regions() {
        let pipe_flag = if region.supports_pipes {
            "支持管道"
        } else {
            "不支持管道"
        };
        println!(
            "== {} ({}) · 单项仓库上限 {} · {} ==",
            region.name, region.id, region.warehouse_cap_per_item, pipe_flag
        );
        let mut res_table = ColumnTable::new(&["资源", "上限"], &[Align::Left, Align::Right]);
        for lim in region.resource_limits {
            res_table.add_row(vec![
                CATALOG.item(lim.item).name.into(),
                format!("{}/min", format_num(lim.per_min)),
            ]);
        }
        print!("{}", res_table.render());
        if !region.building_limits.is_empty() {
            println!("全区设备上限：{}", building_limits_zh(region.building_limits));
        }
        println!("下辖工业基地：");
        let mut base_table = ColumnTable::new(
            &["区域", "建设点", "层级", "版本", "尺寸", "外圈", "仓库存取线", "管道上限"],
            &[
                Align::Left,
                Align::Left,
                Align::Left,
                Align::Left,
                Align::Right,
                Align::Right,
                Align::Left,
                Align::Right,
            ],
        );
        for base in region.bases {
            base_table.add_row(vec![
                format!("{} ({})", base.zone_name, base.zone),
                base.name.into(),
                base_kind_zh(base.kind).into(),
                base.introduced_in.as_str().into(),
                format!("{}×{}", base.width, base.height),
                base.outer_ring.to_string(),
                warehouse_bus_zh(base.warehouse_bus),
                base.max_pipe_logistics
                    .map_or_else(|| "-".into(), |v| v.to_string()),
            ]);
        }
        print!("{}", base_table.render());
        println!();
    }
    Ok(())
}
