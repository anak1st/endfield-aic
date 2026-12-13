//! 基地 2D 空间快照终端渲染的配色板、字符符号、路径框线与图例辅助函数。

use std::fmt::Write as _;

use aic_data::{BuildingCategory, BuildingId, BuildingRole, CATALOG, PortKind};
use aic_sim::factory::{BaseGrid, DIR_EAST, DIR_NORTH, DIR_SOUTH, DIR_WEST, GroundCell, PipeCell};
use unicode_width::UnicodeWidthChar;

use crate::render::factory_map::PreviewLayer;

/// RGB 颜色三元组。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// 对三通道做统一明度微调，用于区分紧贴摆放的同类建筑实例。
    pub(super) fn shade(self, delta: i16) -> Self {
        let clamp = |v: u8| (i16::from(v) + delta).clamp(0, 255) as u8;
        Self(clamp(self.0), clamp(self.1), clamp(self.2))
    }
}

/// 按建筑分类、角色及实例序号计算高辨识度配色（相邻实例做轻微明度差异）。
pub(super) fn building_color(kind: BuildingId, instance_idx: usize) -> Rgb {
    let def = CATALOG.building(kind);
    let base = match kind {
        BuildingId::ProtocolCore | BuildingId::ProtocolCoreSub => Rgb(250, 204, 21),
        BuildingId::ConduitInlet | BuildingId::ConduitOutlet => Rgb(244, 114, 182),
        _ => match def.role {
            BuildingRole::Logistics {
                channel: PortKind::Belt,
                ..
            } => Rgb(215, 224, 236),
            BuildingRole::Logistics {
                channel: PortKind::Pipe,
                ..
            } => Rgb(153, 246, 228),
            _ => match def.category {
                BuildingCategory::Warehouse => Rgb(251, 146, 60),
                BuildingCategory::BasicProduction => Rgb(56, 189, 248),
                BuildingCategory::AdvancedManufacturing => Rgb(192, 132, 252),
                BuildingCategory::Power => Rgb(163, 230, 53),
                BuildingCategory::Functional => Rgb(244, 114, 182),
                BuildingCategory::ResourceExtraction => Rgb(52, 211, 153),
                BuildingCategory::Logistics => Rgb(215, 224, 236),
                BuildingCategory::CombatSupport => Rgb(248, 113, 113),
            },
        },
    };
    let delta = match instance_idx % 3 {
        0 => 0,
        1 => -16,
        _ => 14,
    };
    base.shade(delta)
}

/// 计算单格在半块彩色模式下的 RGB 颜色。
pub(super) fn cell_color(grid: &BaseGrid, x: u16, y: u16, layer: PreviewLayer) -> Rgb {
    let empty_bg = Rgb(26, 29, 37);

    if layer == PreviewLayer::Power {
        if let Some(GroundCell::Building { index, kind }) = grid.ground_at(x, y) {
            let b = &grid.buildings[index];
            let def = CATALOG.building(kind);
            if b.unpowered {
                return Rgb(239, 68, 68);
            }
            if def.category == BuildingCategory::Power
                || matches!(kind, BuildingId::ProtocolCore | BuildingId::ProtocolCoreSub)
            {
                return Rgb(250, 204, 21);
            }
            if def.power.requires_grid() {
                return Rgb(56, 165, 230).shade(if index.is_multiple_of(2) { 0 } else { -14 });
            }
            return Rgb(92, 104, 124);
        }
        return if grid.is_powered(x, y) {
            Rgb(28, 72, 52)
        } else {
            empty_bg
        };
    }

    if grid.has_error(x, y) {
        return Rgb(239, 68, 68);
    }

    if layer == PreviewLayer::Pipe
        && let Some(pcell) = grid.pipe_at(x, y)
    {
        return match pcell {
            PipeCell::Fitting { .. } => Rgb(153, 246, 228),
            PipeCell::Pipe { .. } => Rgb(45, 212, 191),
        };
    }

    if let Some(gcell) = grid.ground_at(x, y) {
        if layer == PreviewLayer::Pipe {
            return match gcell {
                GroundCell::Building { kind, index } if grid.buildings[index].has_pipe_port => {
                    building_color(kind, index)
                }
                GroundCell::Building { .. } => Rgb(44, 49, 62),
                GroundCell::Belt { .. } => Rgb(33, 37, 48),
            };
        }
        return match gcell {
            GroundCell::Building { index, kind } => building_color(kind, index),
            GroundCell::Belt { .. } => Rgb(148, 163, 184),
        };
    }

    empty_bg
}

/// 计算单格在纯 ASCII 模式下的代表字符。
pub(super) fn cell_ascii(grid: &BaseGrid, x: u16, y: u16, layer: PreviewLayer) -> char {
    if layer == PreviewLayer::Power {
        if let Some(GroundCell::Building { index, kind }) = grid.ground_at(x, y) {
            let b = &grid.buildings[index];
            if b.unpowered {
                return '!';
            }
            let def = CATALOG.building(kind);
            if def.category == BuildingCategory::Power
                || matches!(kind, BuildingId::ProtocolCore | BuildingId::ProtocolCoreSub)
            {
                return 'P';
            }
            return if def.power.requires_grid() { '#' } else { 'o' };
        }
        return if grid.is_powered(x, y) { '.' } else { ' ' };
    }

    if grid.has_error(x, y) {
        return '!';
    }

    if layer == PreviewLayer::Pipe
        && let Some(pcell) = grid.pipe_at(x, y)
    {
        return match pcell {
            PipeCell::Fitting { .. } => '+',
            PipeCell::Pipe { .. } => '~',
        };
    }

    if let Some(gcell) = grid.ground_at(x, y) {
        if layer == PreviewLayer::Pipe {
            return match gcell {
                GroundCell::Building { kind, index } if grid.buildings[index].has_pipe_port => {
                    building_ascii_char(kind)
                }
                GroundCell::Building { .. } => ':',
                GroundCell::Belt { .. } => '.',
            };
        }
        return match gcell {
            GroundCell::Belt { .. } => '=',
            GroundCell::Building { kind, .. } => building_ascii_char(kind),
        };
    }

    '.'
}

/// 返回建筑在纯 ASCII 预览中的分类代号字符。
fn building_ascii_char(kind: BuildingId) -> char {
    match kind {
        BuildingId::ProtocolCore | BuildingId::ProtocolCoreSub => 'C',
        BuildingId::ConduitInlet | BuildingId::ConduitOutlet => 'D',
        _ => match CATALOG.building(kind).category {
            BuildingCategory::Warehouse => 'W',
            BuildingCategory::BasicProduction => 'B',
            BuildingCategory::AdvancedManufacturing => 'M',
            BuildingCategory::Power => 'P',
            BuildingCategory::Functional => 'F',
            BuildingCategory::Logistics => '+',
            _ => '#',
        },
    }
}

/// 在建筑矩形中心行按每格 2 列宽逐字输出建筑名称；1×1 建筑返回单字高辨识代号。
pub(super) fn building_cell_label(
    kind: BuildingId,
    pos: [u16; 2],
    width: u16,
    height: u16,
    x: u16,
    y: u16,
    ascii: bool,
) -> Option<String> {
    let center_y = pos[1] + height / 2;
    if y != center_y {
        return None;
    }
    if ascii || width == 1 {
        if x == pos[0] + width / 2 {
            return Some(single_cell_label(kind, ascii).to_string());
        }
        return None;
    }

    let chars: Vec<char> = CATALOG.building(kind).name.chars().collect();
    let max_cells = usize::from(width);
    let shown = chars.len().min(max_cells);
    let start_x = pos[0] + (width - shown as u16) / 2;
    if x < start_x || x >= start_x + shown as u16 {
        return None;
    }
    let ch = chars[usize::from(x - start_x)];
    let w = ch.width().unwrap_or(1);
    if w >= 2 {
        Some(ch.to_string())
    } else {
        Some(format!("{ch} "))
    }
}

/// 返回严格占 2 终端列宽的单格建筑代号（用于 1×1 设备及 ASCII 局部放大模式）。
pub(super) fn single_cell_label(kind: BuildingId, ascii: bool) -> &'static str {
    if ascii {
        return match kind {
            BuildingId::ProtocolCore | BuildingId::ProtocolCoreSub => "CO",
            BuildingId::WarehouseUnloader => "WU",
            BuildingId::WarehouseLoader => "WL",
            BuildingId::WarehouseBusSource => "BS",
            BuildingId::WarehouseBusSegment => "BG",
            BuildingId::ProtocolStash => "ST",
            BuildingId::BeltSplitter | BuildingId::PipeSplitter => "SP",
            BuildingId::BeltConverger | BuildingId::PipeConverger => "CV",
            BuildingId::BeltConnector | BuildingId::PipeConnector => "BR",
            BuildingId::BeltAdmission | BuildingId::PipeAdmission => "AD",
            BuildingId::ConduitInlet => "CI",
            BuildingId::ConduitOutlet => "CO",
            _ => match CATALOG.building(kind).category {
                BuildingCategory::BasicProduction => "BP",
                BuildingCategory::AdvancedManufacturing => "AM",
                BuildingCategory::Power => "PW",
                BuildingCategory::Functional => "FN",
                BuildingCategory::Warehouse => "WH",
                BuildingCategory::Logistics => "LG",
                _ => "BD",
            },
        };
    }

    match kind {
        BuildingId::ProtocolCore | BuildingId::ProtocolCoreSub => "核",
        BuildingId::ProtocolStash => "储",
        BuildingId::WarehouseUnloader => "取",
        BuildingId::WarehouseLoader => "存",
        BuildingId::WarehouseBusSource => "源",
        BuildingId::WarehouseBusSegment => "段",
        BuildingId::BeltSplitter | BuildingId::PipeSplitter => "分",
        BuildingId::BeltConverger | BuildingId::PipeConverger => "汇",
        BuildingId::BeltConnector | BuildingId::PipeConnector => "桥",
        BuildingId::BeltAdmission | BuildingId::PipeAdmission => "准",
        BuildingId::ConduitInlet => "入",
        BuildingId::ConduitOutlet => "出",
        _ => "建",
    }
}

/// 根据四向连通位掩码返回 2 字符宽的正交路径字符。
pub(super) fn path_mask_glyph(mask: u8, ascii: bool, is_pipe: bool) -> &'static str {
    if ascii {
        return match mask {
            m if m == (DIR_WEST | DIR_EAST) || m == DIR_WEST || m == DIR_EAST => {
                if is_pipe {
                    "~~"
                } else {
                    "--"
                }
            }
            m if m == (DIR_NORTH | DIR_SOUTH) || m == DIR_NORTH || m == DIR_SOUTH => "| ",
            _ => "+-",
        };
    }
    match mask {
        m if m == (DIR_WEST | DIR_EAST) => "──",
        m if m == (DIR_NORTH | DIR_SOUTH) => "│ ",
        m if m == (DIR_SOUTH | DIR_EAST) => "┌─",
        m if m == (DIR_SOUTH | DIR_WEST) => "┐ ",
        m if m == (DIR_NORTH | DIR_EAST) => "└─",
        m if m == (DIR_NORTH | DIR_WEST) => "┘ ",
        m if m == (DIR_NORTH | DIR_SOUTH | DIR_EAST) => "├─",
        m if m == (DIR_NORTH | DIR_SOUTH | DIR_WEST) => "┤ ",
        m if m == (DIR_WEST | DIR_EAST | DIR_SOUTH) => "┬─",
        m if m == (DIR_WEST | DIR_EAST | DIR_NORTH) => "┴─",
        m if m == (DIR_NORTH | DIR_EAST | DIR_SOUTH | DIR_WEST) => "┼─",
        DIR_NORTH => "╵ ",
        DIR_SOUTH => "╷ ",
        DIR_EAST => "╶─",
        DIR_WEST => "╴ ",
        _ => "··",
    }
}

/// 在图面下方追加对应图层的紧凑图例。
pub(super) fn render_legend(out: &mut String, layer: PreviewLayer, ascii: bool) {
    if ascii {
        let line = match layer {
            PreviewLayer::Power => {
                "图例：P 供电设施 | # 正常受电 | ! 未供电异常 | o 免电设备 | . 覆盖区 | 空格 无电区"
            }
            PreviewLayer::Pipe => {
                "图例：~ 高架管道 | + 管道件 | D 暗管 | B/M/F 接入管道设备 | : 非管道地面底图 | ! 冲突异常"
            }
            _ => {
                "图例：C 核心 | W 仓储 | B 基础生产 | M 合成制造 | P 电力 | F 功能/暗管 | = 传送带 | + 物流件 | ! 异常"
            }
        };
        let _ = writeln!(out, "{line}");
        return;
    }

    let swatch =
        |rgb: Rgb, name: &str| format!("\x1b[38;2;{};{};{}m██\x1b[0m {name}", rgb.0, rgb.1, rgb.2);
    let items: Vec<String> = match layer {
        PreviewLayer::Power => vec![
            swatch(Rgb(250, 204, 21), "供电/核心"),
            swatch(Rgb(56, 165, 230), "受电设备"),
            swatch(Rgb(239, 68, 68), "未供电异常"),
            swatch(Rgb(28, 72, 52), "供电覆盖区"),
            swatch(Rgb(26, 29, 37), "无电区"),
        ],
        PreviewLayer::Pipe => vec![
            swatch(Rgb(45, 212, 191), "高架管道"),
            swatch(Rgb(153, 246, 228), "管道件"),
            swatch(Rgb(56, 189, 248), "液/气基础设备"),
            swatch(Rgb(192, 132, 252), "液/气制造设备"),
            swatch(Rgb(244, 114, 182), "暗管/功能"),
            swatch(Rgb(44, 49, 62), "非管道底图"),
            swatch(Rgb(239, 68, 68), "异常"),
        ],
        _ => vec![
            swatch(Rgb(250, 204, 21), "核心"),
            swatch(Rgb(251, 146, 60), "仓储"),
            swatch(Rgb(56, 189, 248), "基础生产"),
            swatch(Rgb(192, 132, 252), "合成制造"),
            swatch(Rgb(163, 230, 53), "电力"),
            swatch(Rgb(244, 114, 182), "功能/暗管"),
            swatch(Rgb(148, 163, 184), "传送带"),
            swatch(Rgb(239, 68, 68), "异常"),
        ],
    };
    let _ = writeln!(out, "图例：{}", items.join("  "));
}
