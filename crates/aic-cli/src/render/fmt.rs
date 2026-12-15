//! 终端展示公共中文格式化工具（枚举中文化、数值与校验状态摘要）。

use aic_data::{BaseKind, BuildingCategory, BuildingMode, Direction, ItemCategory, ItemMatter};
use aic_sim::ValidationReport;

/// 将物品物理形态转为中文名称。
pub const fn matter_zh(m: ItemMatter) -> &'static str {
    match m {
        ItemMatter::Solid => "固态",
        ItemMatter::Liquid => "液态",
        ItemMatter::Gas => "气态",
    }
}

/// 将物品分类转为中文名称。
pub const fn item_category_zh(c: ItemCategory) -> &'static str {
    match c {
        ItemCategory::NaturalResource => "自然资源",
        ItemCategory::IndustrialProduct => "工业产物",
        ItemCategory::UsableItem => "可用道具",
        ItemCategory::FunctionalItem => "功能道具",
    }
}

/// 将建筑分类转为中文名称。
pub const fn building_category_zh(c: BuildingCategory) -> &'static str {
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

/// 将建筑运行模式转为中文名称。
pub const fn mode_zh(m: BuildingMode) -> &'static str {
    match m {
        BuildingMode::Normal => "基础",
        BuildingMode::Solid => "固体",
        BuildingMode::Liquid => "液体",
        BuildingMode::Gas => "气体",
    }
}

/// 将基地层级转为中文名称。
pub const fn base_kind_zh(k: BaseKind) -> &'static str {
    match k {
        BaseKind::MainBase => "主基地",
        BaseKind::SubBase => "副基地",
    }
}

/// 将网格方向转为中文简称。
pub const fn dir_zh(d: Direction) -> &'static str {
    match d {
        Direction::North => "北",
        Direction::East => "东",
        Direction::South => "南",
        Direction::West => "西",
    }
}

/// 格式化浮点数值（近似整数时省略小数位）。
pub fn format_compact_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.2}")
    }
}

/// 将单座基地静态校验报告格式化为紧凑中文状态文案。
pub fn validation_status_zh(report: &ValidationReport) -> String {
    if !report.is_valid() {
        return format!("失败（{} 错误）", report.errors.len());
    }
    match (report.warnings.len(), report.infos.len()) {
        (0, 0) => "通过".to_string(),
        (warnings, 0) => format!("通过（{warnings} 告警）"),
        (0, infos) => format!("通过（{infos} 提示）"),
        (warnings, infos) => format!("通过（{warnings} 告警，{infos} 提示）"),
    }
}

/// 将仿真累计秒数格式化为可读的中文时长字符串（如 `24h 0m`、`30m`、`45s`）。
pub fn format_sim_duration(secs: u64) -> String {
    if secs >= 3600 {
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        if s > 0 {
            format!("{h}h{m:02}m{s:02}s")
        } else if m > 0 {
            format!("{h}h{m:02}m")
        } else {
            format!("{h}h")
        }
    } else if secs >= 60 {
        let m = secs / 60;
        let s = secs % 60;
        if s > 0 {
            format!("{m}m{s:02}s")
        } else {
            format!("{m}m")
        }
    } else {
        format!("{secs}s")
    }
}
