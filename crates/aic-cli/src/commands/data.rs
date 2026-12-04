//! `aic data` 子命令实现。
//!
//! 提供内置静态游戏数据的终端查询（物品、建筑、配方、地区）以及
//! `docs/game/` Markdown 审查文档一键导出，确保文档与内核代码始终一致。

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use aic_data::{
    BaseKind, BuildingCategory, BuildingDef, BuildingMode, CATALOG, Direction, EnvironmentKind,
    ItemCategory, ItemMatter, OverflowPolicy, PortFlow, PortKind, RecipeDef, WarehouseBusSpec,
};
use anyhow::{Context, Result};

use crate::cli::DataAction;
use crate::render::columns::{Align, ColumnTable};

/// 执行 `aic data` 子命令。
pub fn run(action: DataAction) -> Result<()> {
    match action {
        DataAction::Items { query } => print_items(query.as_deref()),
        DataAction::Buildings { query } => print_buildings(query.as_deref()),
        DataAction::Recipes { query } => print_recipes(query.as_deref()),
        DataAction::Regions => print_regions(),
        DataAction::ExportDocs { out_dir } => export_docs(&out_dir),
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

fn env_kind_zh(k: EnvironmentKind) -> &'static str {
    match k {
        EnvironmentKind::InertGas => "惰气环境",
        EnvironmentKind::AcidGas => "酸气环境",
        EnvironmentKind::LightProjection => "明投影",
        EnvironmentKind::DarkProjection => "晦投影",
        EnvironmentKind::DualProjection => "明+晦双投影",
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

fn dir_short(d: Direction) -> &'static str {
    match d {
        Direction::North => "N",
        Direction::East => "E",
        Direction::South => "S",
        Direction::West => "W",
    }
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
            matter_zh(item.matter).into(),
            category_zh(item.category).into(),
            item.stack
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
            b.power_usage.to_string(),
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
            &["基地", "层级", "版本", "尺寸", "外圈", "仓库存取线", "管道上限"],
            &[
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

fn export_docs(out_dir: &Path) -> Result<()> {
    fs::create_dir_all(out_dir)
        .with_context(|| format!("创建导出目录失败：{}", out_dir.display()))?;

    write_items_doc(&out_dir.join("01-items.md"))?;
    write_buildings_doc(&out_dir.join("02-buildings.md"))?;
    write_recipes_doc(&out_dir.join("03-recipes.md"))?;
    write_regions_priorities_doc(&out_dir.join("04-regions-and-priorities.md"))?;

    println!("已导出 4 份游戏数据审查文档到 {}", out_dir.display());
    Ok(())
}

fn write_items_doc(path: &Path) -> Result<()> {
    let mut s = String::new();
    let all: Vec<_> = CATALOG.items().collect();
    writeln!(s, "# 物品数据审查表（`aic-data`）\n")?;
    writeln!(
        s,
        "> 本文档由 `cargo run -p aic-cli -- data export-docs` 直接从 `crates/aic-data/src/items/` 按游戏内官方物品分类导出，共 **{}** 项。审查发现错误请直接修正 Rust 代码并重新导出。\n",
        all.len()
    )?;
    let categories = [
        ItemCategory::NaturalResource,
        ItemCategory::IndustrialProduct,
        ItemCategory::UsableItem,
        ItemCategory::FunctionalItem,
    ];
    for cat in categories {
        let group: Vec<_> = all
            .iter()
            .copied()
            .filter(|item| item.category == cat)
            .collect();
        if group.is_empty() {
            continue;
        }
        writeln!(s, "## {}（{} 项）\n", category_zh(cat), group.len())?;
        writeln!(s, "| ID | 中文名 | 形态 | 堆叠上限 |")?;
        writeln!(s, "| :--- | :--- | :--- | ---: |")?;
        for item in group {
            writeln!(
                s,
                "| `{}` | {} | {} | {} |",
                item.id,
                item.name,
                matter_zh(item.matter),
                item.stack
                    .map_or_else(|| "-".into(), |v| v.to_string())
            )?;
        }
        writeln!(s)?;
    }
    fs::write(path, s).with_context(|| format!("写入审查文档失败：{}", path.display()))
}

fn write_buildings_doc(path: &Path) -> Result<()> {
    let mut s = String::new();
    let all: Vec<&BuildingDef> = CATALOG.buildings().collect();
    writeln!(s, "# 建筑与设备数据审查表（`aic-data`）\n")?;
    writeln!(
        s,
        "> 本文档由 `cargo run -p aic-cli -- data export-docs` 直接从 `crates/aic-data/src/buildings/` 按**游戏内官方设备分类**导出，共 **{}** 项。",
        all.len()
    )?;
    writeln!(
        s,
        "> 设备模式采用官方 4 种分类：**基础模式 / 固体模式 / 液体模式 / 气体模式**；端口中 `管激` 表示**激活口**（持续通入流体/气体激活设备，如 `6/min`）。"
    )?;
    writeln!(
        s,
        "> ⚠️ **待重点审查**：各设备引入版本号与端口坐标（`x,y,朝向`）请结合游戏实机核对；进入 Phase 2 网格摆放前会逐台校准精确端口位置。\n"
    )?;

    let categories = [
        BuildingCategory::Logistics,
        BuildingCategory::ResourceExtraction,
        BuildingCategory::Warehouse,
        BuildingCategory::BasicProduction,
        BuildingCategory::AdvancedManufacturing,
        BuildingCategory::Power,
        BuildingCategory::Functional,
        BuildingCategory::CombatSupport,
    ];

    for cat in categories {
        let group: Vec<_> = all.iter().copied().filter(|b| b.category == cat).collect();
        if group.is_empty() {
            continue;
        }
        writeln!(s, "## {}（{} 项）\n", building_category_zh(cat), group.len())?;
        writeln!(
            s,
            "| ID | 中文名 | 引入版本 | 支持模式 | 占地 | 耗电 | 发电 | 溢流策略 | 端口概要 | 环境覆盖 |"
        )?;
        writeln!(
            s,
            "| :--- | :--- | :--- | :--- | ---: | ---: | ---: | :--- | :--- | :--- |"
        )?;
        for b in group {
            let overflow = match b.overflow {
                OverflowPolicy::Block => "阻塞",
                OverflowPolicy::AutoClear => "自动处理复数配方阻塞",
            };
            let cov = match b.coverage {
                Some(c) => format!(
                    "范围 ±{}×±{}（规划参考 {} 台，维持 `{}`）",
                    c.reach_x, c.reach_y, c.planning_capacity, c.maintenance_recipe
                ),
                None => "-".into(),
            };
            writeln!(
                s,
                "| `{}` | {} | `{}` | {} | `{}×{}` | {} | {} | {} | {} | {} |",
                b.id,
                b.name,
                b.introduced_in,
                modes_summary(b.modes),
                b.width,
                b.height,
                b.power_usage,
                b.power_output,
                overflow,
                port_summary(b),
                cov
            )?;
        }
        writeln!(s)?;
    }

    writeln!(s, "## 建筑端口明细（初稿，待实机逐项核对）\n")?;
    for b in all {
        if b.ports.is_empty() {
            continue;
        }
        let ports = b
            .ports
            .iter()
            .map(|p| {
                let k = match p.kind {
                    PortKind::Belt => "带",
                    PortKind::Pipe => "管",
                };
                let f = match p.flow {
                    PortFlow::Input => "入",
                    PortFlow::ActivationInput => "激",
                    PortFlow::Output => "出",
                };
                let mode_tag = match p.mode {
                    Some(m) => format!("[{}]", mode_zh(m)),
                    None => String::new(),
                };
                format!("`({},{}) {} {}{}{}`", p.x, p.y, dir_short(p.dir), k, f, mode_tag)
            })
            .collect::<Vec<_>>()
            .join("、");
        writeln!(
            s,
            "- **{}**（`{}`，`{}×{}`，{}）：{}",
            b.name,
            b.id,
            b.width,
            b.height,
            modes_summary(b.modes),
            ports
        )?;
    }
    fs::write(path, s).with_context(|| format!("写入审查文档失败：{}", path.display()))
}

fn write_recipes_doc(path: &Path) -> Result<()> {
    let mut s = String::new();
    let all: Vec<&RecipeDef> = CATALOG.recipes().collect();
    writeln!(s, "# 配方数据审查表（`aic-data`）\n")?;
    writeln!(
        s,
        "> 本文档由 `cargo run -p aic-cli -- data export-docs` 直接从 `crates/aic-data/src/recipes/by_building/` 按**具体设备本身**分节导出，共 **{}** 条。\n",
        all.len()
    )?;

    for building in CATALOG.buildings() {
        let group: Vec<_> = all
            .iter()
            .copied()
            .filter(|r| r.default_building() == building.id)
            .collect();
        if group.is_empty() {
            continue;
        }
        writeln!(
            s,
            "## {}（`{}`，{} 条）\n",
            building.name,
            building.id,
            group.len()
        )?;
        writeln!(
            s,
            "| ID | 名称 | 引入版本 | 模式 | 周期 | 输入（含每分钟） | 输出（含每分钟） | 激活消耗 | 环境要求 | 兼容设备 |"
        )?;
        writeln!(
            s,
            "| :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- | :--- |"
        )?;
        for r in group {
            let compat = if r.buildings.len() > 1 {
                r.buildings[1..]
                    .iter()
                    .map(|&id| CATALOG.building(id).name)
                    .collect::<Vec<_>>()
                    .join(" / ")
            } else {
                "-".into()
            };
            let mode = r.building_mode.map_or("-", mode_zh);
            let cpm = r.cycles_per_min();
            let maint = if r.activation_inputs.is_empty() {
                "-".into()
            } else {
                r.activation_inputs
                    .iter()
                    .map(|m| {
                        format!(
                            "{} {}/min",
                            CATALOG.item(m.item).name,
                            format_num(m.per_min)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let env = match r.environment {
                Some(e) => format!(
                    "{} ×{}（{}）",
                    env_kind_zh(e.kind),
                    e.units,
                    CATALOG.building(e.emitter).name
                ),
                None => "-".into(),
            };
            writeln!(
                s,
                "| `{}` | {} | `{}` | {} | {}s | {} | {} | {} | {} | {} |",
                r.id,
                r.name,
                r.introduced_in,
                mode,
                format_num(r.duration_secs),
                format_recipe_io(r.inputs, cpm),
                format_recipe_io(r.outputs, cpm),
                maint,
                env,
                compat
            )?;
        }
        writeln!(s)?;
    }
    fs::write(path, s).with_context(|| format!("写入审查文档失败：{}", path.display()))
}

fn write_regions_priorities_doc(path: &Path) -> Result<()> {
    let mut s = String::new();
    writeln!(s, "# 地区预设与默认配方优先级审查表（`aic-data`）\n")?;
    writeln!(
        s,
        "> 本文档由 `cargo run -p aic-cli -- data export-docs` 直接从 `crates/aic-data/src/regions/` 与 `crates/aic-data/src/recipes/priorities.rs` 导出（资源上限按当前最新版本最高配额录入）。\n"
    )?;

    writeln!(s, "## 一、默认配方优先级链（运行时可自由覆盖）\n")?;
    writeln!(s, "| 目标物品 | 优先级顺序（高 → 低） |")?;
    writeln!(s, "| :--- | :--- |")?;
    for rule in CATALOG.priorities() {
        let chain = rule
            .recipes
            .iter()
            .enumerate()
            .map(|(idx, &rid)| {
                let r = CATALOG.recipe(rid);
                format!("{}. {}（`{}`）", idx + 1, r.name, r.id)
            })
            .collect::<Vec<_>>()
            .join(" → ");
        writeln!(
            s,
            "| {}（`{}`） | {} |",
            CATALOG.item(rule.item).name,
            rule.item,
            chain
        )?;
    }

    writeln!(s, "\n## 二、地区预设与基地规格\n")?;
    for region in CATALOG.regions() {
        writeln!(s, "### {}（`{}`）\n", region.name, region.id)?;
        writeln!(
            s,
            "- **单项共享仓库上限**：`{}`",
            region.warehouse_cap_per_item
        )?;
        writeln!(
            s,
            "- **管道物流与流体/气体支持**：{}",
            if region.supports_pipes {
                "支持"
            } else {
                "不支持（无管道与息壤系设备）"
            }
        )?;
        if !region.building_limits.is_empty() {
            writeln!(
                s,
                "- **全区设备数量上限**：{}",
                building_limits_zh(region.building_limits)
            )?;
        }
        writeln!(s, "\n#### 资源供应上限\n")?;
        writeln!(s, "| 资源 | 上限速率 |")?;
        writeln!(s, "| :--- | ---: |")?;
        for lim in region.resource_limits {
            writeln!(
                s,
                "| {}（`{}`） | {}/min |",
                CATALOG.item(lim.item).name,
                lim.item,
                format_num(lim.per_min)
            )?;
        }

        writeln!(s, "\n#### 下辖工业基地规格（按任务解锁顺序）\n")?;
        writeln!(
            s,
            "> 主基地与副基地的基础工业建造能力基本一致，“主/副”仅作层级标记；核心差异在于网格尺寸、仓库存取线规格、地区能力、管道上限与设备数量上限。\n"
        )?;
        writeln!(
            s,
            "| 基地 ID | 名称 | 层级标记 | 解锁版本 | 网格尺寸 | 外圈 | 仓库存取线 | 管道上限 | 单基地设备上限 |"
        )?;
        writeln!(
            s,
            "| :--- | :--- | :--- | :--- | ---: | ---: | :--- | ---: | :--- |"
        )?;
        for base in region.bases {
            writeln!(
                s,
                "| `{}` | {} | {} | `{}` | `{}×{}` | {} | {} | {} | {} |",
                base.id,
                base.name,
                base_kind_zh(base.kind),
                base.introduced_in,
                base.width,
                base.height,
                base.outer_ring,
                warehouse_bus_zh(base.warehouse_bus),
                base.max_pipe_logistics
                    .map_or_else(|| "-".into(), |v| v.to_string()),
                building_limits_zh(base.building_limits),
            )?;
        }
        writeln!(s)?;
    }
    fs::write(path, s).with_context(|| format!("写入审查文档失败：{}", path.display()))
}
