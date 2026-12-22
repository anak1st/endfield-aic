//! 单个建筑实例的可选配置字段与边界准入合法性校验。

use aic_data::{
    BuildingDef, BuildingMode, BuildingRole, CATALOG, ConduitFlow, Direction, LogisticsKind,
    PortFlow, PortKind, RangeEffect, WarehouseRole,
};

use crate::factory::device_rules::validate_initial_items;
use crate::factory::geometry::rotate_footprint;
use crate::factory::schema::{BuildingPlacement, IssueCode};

use super::IssueSink;

/// 判断准入口的外部供料是否位于基地边缘，且输入口朝外、输出口朝内。
pub(super) fn admission_external_source_faces_inward(
    base_width: u16,
    base_height: u16,
    b: &BuildingPlacement,
    def: &BuildingDef,
    mode: BuildingMode,
) -> bool {
    let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
    let x0 = i32::from(b.pos[0]);
    let y0 = i32::from(b.pos[1]);
    let x1 = x0 + i32::from(fw);
    let y1 = y0 + i32::from(fh);
    let mut outward = Vec::new();
    if y0 == 0 {
        outward.push(Direction::North);
    }
    if x1 == i32::from(base_width) {
        outward.push(Direction::East);
    }
    if y1 == i32::from(base_height) {
        outward.push(Direction::South);
    }
    if x0 == 0 {
        outward.push(Direction::West);
    }
    if outward.is_empty() {
        return false;
    }
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();
    for port in def.ports {
        if port.mode.is_some_and(|req| req != mode) {
            continue;
        }
        let dir = port.dir.rotate_cw(b.rot);
        match port.flow {
            PortFlow::Input | PortFlow::ActivationInput => inputs.push(dir),
            PortFlow::Output => outputs.push(dir),
        }
    }
    outward
        .iter()
        .any(|&dir| inputs.contains(&dir) && outputs.contains(&dir.opposite()))
}

/// 校验单个建筑实例上声明的可选配置字段是否与该建筑原型及当前模式兼容。
pub(super) fn validate_building_config(
    b: &BuildingPlacement,
    def: &BuildingDef,
    mode: BuildingMode,
    issues: &mut IssueSink,
) {
    let [x, y] = b.pos;

    if b.disabled && !def.can_disable() {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!("{}({x},{y}) 不支持手动关闭开关（disabled）", def.name),
        );
    }
    if b.storage_mode
        && !matches!(
            def.role,
            BuildingRole::Warehouse(WarehouseRole::Stash { .. })
        )
    {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!("{}({x},{y}) 不支持仓储模式开关（storage_mode）", def.name),
        );
    }
    if b.auto_clear
        && !matches!(
            def.role,
            BuildingRole::Reactor {
                auto_clear_blocked_channels: Some(_),
                ..
            }
        )
    {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!(
                "{}({x},{y}) 不支持复数配方阻塞自动清槽开关（auto_clear）",
                def.name
            ),
        );
    }

    if let Some(item) = b.item {
        match def.role {
            BuildingRole::Warehouse(WarehouseRole::Unloader) => {
                if !PortKind::Belt.accepts(CATALOG.item(item).matter()) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 仅支持出货固态物品，当前配置为「{}」",
                            def.name,
                            CATALOG.item(item).name
                        ),
                    );
                }
            }
            BuildingRole::Logistics {
                channel,
                kind: LogisticsKind::Admission,
                ..
            } => {
                if !channel.accepts(CATALOG.item(item).matter()) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 过滤物品「{}」与通道形态不匹配",
                            def.name,
                            CATALOG.item(item).name
                        ),
                    );
                }
            }
            _ => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不支持物品配置（item）", def.name),
                );
            }
        }
    }

    if let Some(rate) = b.rate {
        match def.admission_spec() {
            Some(spec) => {
                if b.item.is_none() {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 必须先选择过滤物品才能启用限速", def.name),
                    );
                } else if !spec.accepts_rate(rate) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 的限速必须为 {}~{} 且为 {} 的倍数",
                            def.name,
                            spec.min_rate_per_min,
                            spec.max_rate_per_min,
                            spec.rate_step_per_min
                        ),
                    );
                }
            }
            None => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不支持限流速率配置（rate）", def.name),
                );
            }
        }
    }

    if let Some(limit) = b.limit {
        match def.admission_spec() {
            Some(spec) if spec.supports_limit => {
                if b.item.is_none() {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 必须先选择过滤物品才能启用定量通行", def.name),
                    );
                } else if limit == 0 {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 的定量上限（limit）必须大于 0", def.name),
                    );
                }
            }
            _ => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不支持定量上限配置（limit）", def.name),
                );
            }
        }
    }

    for (slot_name, &item) in &b.outputs {
        let matched = def.ports.iter().find(|p| {
            p.flow == PortFlow::Output
                && p.mode.is_none_or(|m| m == mode)
                && p.slot == Some(slot_name.as_str())
        });
        match matched {
            None => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不存在可配置输出口「{slot_name}」", def.name),
                );
            }
            Some(port) if !port.kind.accepts(CATALOG.item(item).matter()) => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!(
                        "{}({x},{y}) 输出口「{slot_name}」配置的「{}」与端口形态不匹配",
                        def.name,
                        CATALOG.item(item).name
                    ),
                );
            }
            Some(_) => {}
        }
    }

    if !b.formations.is_empty() {
        let max_slots = def
            .ranges
            .iter()
            .filter(|r| matches!(r.effect, RangeEffect::FormationZone { .. }))
            .count();
        if max_slots == 0 {
            issues.error(
                IssueCode::Config,
                &[[x, y]],
                format!("{}({x},{y}) 不支持阵列配置（formations）", def.name),
            );
        } else if b.formations.len() > max_slots {
            issues.error(
                IssueCode::Config,
                &[[x, y]],
                format!(
                    "{}({x},{y}) 阵列配置数量 {} 超出支持上限 {max_slots}",
                    def.name,
                    b.formations.len()
                ),
            );
        }
    }

    if let Some(source_item) = b.source {
        match def.role {
            BuildingRole::Conduit {
                flow: ConduitFlow::Outlet,
                ..
            } => {
                if !PortKind::Pipe.accepts(CATALOG.item(source_item).matter()) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 外部暗管供料仅支持液/气态，当前配置为「{}」",
                            def.name,
                            CATALOG.item(source_item).name
                        ),
                    );
                }
            }
            BuildingRole::Logistics {
                channel,
                kind: LogisticsKind::Admission,
                ..
            } => {
                if !channel.accepts(CATALOG.item(source_item).matter()) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 外部供料「{}」与通道形态不匹配",
                            def.name,
                            CATALOG.item(source_item).name
                        ),
                    );
                }
                if b.item.is_none() {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 必须先选择过滤物品才能配置外部供料", def.name),
                    );
                } else if b.item != Some(source_item) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 的外部供料物品必须与过滤物品一致", def.name),
                    );
                }
            }
            _ => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不支持外部供料配置（source）", def.name),
                );
            }
        }
    }

    if b.sink
        && !matches!(
            def.role,
            BuildingRole::Conduit {
                flow: ConduitFlow::Inlet,
                ..
            }
        )
    {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!("{}({x},{y}) 不支持外部排放配置（sink）", def.name),
        );
    }

    for reason in validate_initial_items(def, mode, &b.initial_items) {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!("{}({x},{y}) {reason}", def.name),
        );
    }
}
