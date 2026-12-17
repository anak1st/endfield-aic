//! 内置静态游戏数据查询表渲染器（物品、建筑、配方、地区）。

use std::fmt::Write as _;

use aic_data::{
    BuildingDef, BuildingMode, CATALOG, ItemAmount, PortFlow, PortKind, WarehouseBusSpec,
};

use crate::render::columns::{Align, ColumnTable};
use crate::render::fmt::{
    base_kind_zh, building_category_zh, dir_zh, format_compact_num, item_category_zh, matter_zh,
    mode_zh,
};

/// 渲染物品目录查询表。
pub fn render_items(query: Option<&str>) -> String {
    let items = CATALOG.search_items(query.unwrap_or(""));
    let mut table = ColumnTable::new(
        &["ID", "名称", "形态", "分类"],
        &[Align::Left, Align::Left, Align::Left, Align::Left],
    );
    for item in items {
        table.add_row(vec![
            item.id.as_str().into(),
            item.name.into(),
            matter_zh(item.matter()).into(),
            item_category_zh(item.category).into(),
        ]);
    }
    table.render()
}

/// 渲染建筑目录查询表。
pub fn render_buildings(query: Option<&str>) -> String {
    let q = query.unwrap_or("").trim();
    let lower = q.to_lowercase();
    let mut table = ColumnTable::new(
        &[
            "ID",
            "名称",
            "分类",
            "版本",
            "模式",
            "占地",
            "耗电",
            "端口概要",
        ],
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
    table.render()
}

/// 渲染配方目录查询表。
pub fn render_recipes(query: Option<&str>) -> String {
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
            let matches_io = r
                .inputs
                .iter()
                .map(|io| io.item)
                .chain(r.expected_outputs().into_iter().map(|(item, _)| item))
                .any(|item_id| {
                    let item = CATALOG.item(item_id);
                    item.id.as_str().contains(&lower) || item.name.contains(q)
                });
            if !matches_self && !matches_io {
                continue;
            }
        }
        let b_names = r
            .buildings
            .iter()
            .map(|id| CATALOG.building(id).name)
            .collect::<Vec<_>>()
            .join("/");
        let cpm = r.cycles_per_min();
        let expected_outputs: Vec<ItemAmount> = r
            .expected_outputs()
            .into_iter()
            .map(|(item, amount)| ItemAmount { item, amount })
            .collect();
        table.add_row(vec![
            r.id.as_str().into(),
            r.name.into(),
            r.introduced_in.as_str().into(),
            b_names,
            format!("{}s", format_compact_num(r.duration_secs)),
            format_recipe_io(r.inputs, cpm),
            format_recipe_io(&expected_outputs, cpm),
        ]);
    }
    table.render()
}

/// 渲染所有内置地区的资源上限、设备上限与下辖工业基地规格表。
pub fn render_regions() -> String {
    let mut out = String::new();
    for region in CATALOG.regions() {
        let capability = |supported: bool, name: &str| {
            if supported {
                format!("支持{name}")
            } else {
                format!("不支持{name}")
            }
        };
        let _ = writeln!(
            out,
            "== {} ({}) · 单项仓库上限 {} · {} · {} · {} ==",
            region.name,
            region.id,
            region.warehouse_cap_per_item,
            capability(region.supports_pipes, "管道"),
            capability(region.supports_gas_environment, "环境气体"),
            capability(region.supports_luminance_projection, "明晦投影"),
        );
        let mut res_table = ColumnTable::new(&["资源", "上限"], &[Align::Left, Align::Right]);
        for lim in region.resource_limits {
            res_table.add_row(vec![
                CATALOG.item(lim.item).name.into(),
                format!("{}/min", format_compact_num(lim.per_min)),
            ]);
        }
        out.push_str(&res_table.render());
        if !region.building_limits.is_empty() {
            let _ = writeln!(
                out,
                "全区设备上限：{}",
                building_limits_zh(region.building_limits)
            );
        }
        let _ = writeln!(out, "下辖工业基地：");
        let mut base_table = ColumnTable::new(
            &[
                "区域",
                "建设点",
                "层级",
                "版本",
                "尺寸",
                "外圈",
                "仓库存取线",
            ],
            &[
                Align::Left,
                Align::Left,
                Align::Left,
                Align::Left,
                Align::Right,
                Align::Right,
                Align::Left,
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
            ]);
        }
        out.push_str(&base_table.render());
        out.push('\n');
    }
    out
}

fn modes_summary(modes: &[BuildingMode]) -> String {
    modes
        .iter()
        .map(|&m| mode_zh(m))
        .collect::<Vec<_>>()
        .join("+")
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
        WarehouseBusSpec::BuildableComponents => "自建源桩 + 基段".into(),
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

fn format_recipe_io(items: &[aic_data::ItemAmount], cycles_per_min: f64) -> String {
    if items.is_empty() {
        return "-".into();
    }
    items
        .iter()
        .map(|a| {
            let name = CATALOG.item(a.item).name;
            let rate = a.amount * cycles_per_min;
            format!(
                "{name} x{} ({}/min)",
                format_compact_num(a.amount),
                format_compact_num(rate)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
