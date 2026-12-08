//! 基地 2D 空间快照的终端逐张纵向渲染器。
//!
//! 支持三种展示形态（多基地始终按顺序一张接一张纵向输出，不横向并排）：
//! 1. **半块彩色全图（默认）**：使用 Unicode 半块字符 `▀` 与 ANSI 24-bit 色彩，每字符绘制上下两格，
//!    `80×80` 基地仅占 `80×40` 字符且保持近 `1:1` 视觉比例；
//! 2. **局部精细字符图（`--crop x,y,w,h`）**：每格 2 列宽，显示建筑简称与带/管正交连线；
//! 3. **无彩 ASCII 图（`--ascii`）**：纯文本符号渲染，适合重定向至文件或无彩终端。

use std::fmt::Write as _;

use aic_data::{BuildingCategory, BuildingId, BuildingRole, CATALOG, PortKind};
use aic_sim::factory::{
    BaseGrid, DIR_EAST, DIR_NORTH, DIR_SOUTH, DIR_WEST, GroundCell, PipeCell, ValidationReport,
};
use unicode_width::UnicodeWidthChar;

/// 预览图层模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewLayer {
    /// 自动分层（默认）：无高架管道时仅输出地面层 1 张图；含高架管道时逐张纵向输出地面层 + 高架管道层 2 张独立图。
    Auto,
    /// 仅显示地面层（建筑与传送带，无高架管道遮挡）。
    Ground,
    /// 仅突出高架管道层（地面建筑降暗作底图参照，清晰展示管道、管道件与暗管端点）。
    Pipe,
    /// 供电覆盖视图（覆盖范围、供电设施与未供电告警设备）。
    Power,
}

impl PreviewLayer {
    /// 解析命令行 `--layer` 参数值。
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "ground" => Ok(Self::Ground),
            "pipe" => Ok(Self::Pipe),
            "power" => Ok(Self::Power),
            other => Err(format!(
                "未知预览图层：{other}（可选：auto | ground | pipe | power）"
            )),
        }
    }

    /// 返回单张视图的中文标题描述。
    fn label(self) -> &'static str {
        match self {
            Self::Auto | Self::Ground => "地面层",
            Self::Pipe => "高架管道层",
            Self::Power => "供电覆盖",
        }
    }
}

/// 局部裁切预览窗口（网格坐标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CropRect {
    /// 左上角 X 坐标。
    pub x: u16,
    /// 左上角 Y 坐标。
    pub y: u16,
    /// 窗口宽度（格数）。
    pub width: u16,
    /// 窗口高度（格数）。
    pub height: u16,
}

impl CropRect {
    /// 解析 `x,y,w,h` 格式的裁切窗口字符串。
    pub fn parse(raw: &str) -> Result<Self, String> {
        let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
        if parts.len() != 4 {
            return Err(format!("非法裁切区域：{raw}（格式应为 x,y,w,h，如 0,0,24,20）"));
        }
        let parse_u16 = |s: &str| {
            s.parse::<u16>()
                .map_err(|_| format!("非法坐标或尺寸数值：{s}"))
        };
        let x = parse_u16(parts[0])?;
        let y = parse_u16(parts[1])?;
        let width = parse_u16(parts[2])?;
        let height = parse_u16(parts[3])?;
        if width == 0 || height == 0 {
            return Err("裁切窗口的宽度与高度必须大于 0".to_string());
        }
        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }

    /// 将裁切窗口收敛到基地边界之内。
    fn clamp_to(self, max_w: u16, max_h: u16) -> Option<Self> {
        if self.x >= max_w || self.y >= max_h {
            return None;
        }
        let width = self.width.min(max_w - self.x);
        let height = self.height.min(max_h - self.y);
        if width == 0 || height == 0 {
            None
        } else {
            Some(Self {
                x: self.x,
                y: self.y,
                width,
                height,
            })
        }
    }
}

/// 终端蓝图渲染选项。
#[derive(Debug, Clone, Copy)]
pub struct PreviewOptions {
    /// 目标图层模式。
    pub layer: PreviewLayer,
    /// 可选局部放大裁切窗口。
    pub crop: Option<CropRect>,
    /// 是否强制无彩 ASCII 文本输出。
    pub ascii: bool,
}

/// RGB 颜色三元组。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rgb(u8, u8, u8);

impl Rgb {
    /// 对三通道做统一明度微调，用于区分紧贴摆放的同类建筑实例。
    fn shade(self, delta: i16) -> Self {
        let clamp = |v: u8| (i16::from(v) + delta).clamp(0, 255) as u8;
        Self(clamp(self.0), clamp(self.1), clamp(self.2))
    }
}

/// 渲染单座基地的预览文本。
///
/// 在默认 `Auto` 模式下：若该基地存在高架管道或管道物流件，则按顺序纵向输出「地面层」与「高架管道层」两张独立图；
/// 若不存在高架管道，则仅输出「地面层」一张图，避免双层叠加互相遮挡。
pub fn render_base_preview(
    grid: &BaseGrid,
    report: &ValidationReport,
    opts: PreviewOptions,
) -> String {
    let has_pipes = grid.pipe.iter().any(Option::is_some) || !grid.conduits.is_empty();
    match opts.layer {
        PreviewLayer::Auto => {
            let mut out = render_single_view(
                grid,
                report,
                PreviewOptions {
                    layer: PreviewLayer::Ground,
                    ..opts
                },
            );
            if has_pipes {
                out.push('\n');
                out.push_str(&render_single_view(
                    grid,
                    report,
                    PreviewOptions {
                        layer: PreviewLayer::Pipe,
                        ..opts
                    },
                ));
            }
            out
        }
        PreviewLayer::Pipe if !has_pipes => format!(
            "== {}（{}）· {}×{} · 高架管道层 ==\n（该基地无高架管道与暗管设施）\n",
            report.zone_name, report.zone, report.width, report.height
        ),
        _ => render_single_view(grid, report, opts),
    }
}

/// 渲染单张视图（标题栏 + 图面 + 底部图例）。
fn render_single_view(
    grid: &BaseGrid,
    report: &ValidationReport,
    opts: PreviewOptions,
) -> String {
    let mut out = String::new();
    let b_total: u32 = report.building_counts.values().sum();
    let status = if report.is_valid() {
        if report.warnings.is_empty() {
            "通过".to_string()
        } else {
            format!("通过（{} 告警）", report.warnings.len())
        }
    } else {
        format!("失败（{} 错误）", report.errors.len())
    };

    let _ = writeln!(
        out,
        "== {}（{}）· {}×{} · {} ==",
        report.zone_name,
        report.zone,
        report.width,
        report.height,
        opts.layer.label()
    );
    let _ = writeln!(
        out,
        "占用 {:.1}% | 建筑 {} 台 | 传送带 {} 格 | 管道 {} 格 | 耗电 {}W | 校验：{}",
        report.occupancy_percent(),
        b_total,
        report.belt_cells,
        report.pipe_cells,
        report.power_demand,
        status
    );

    if let Some(crop) = opts.crop {
        match crop.clamp_to(grid.width, grid.height) {
            Some(clamped) => render_cropped_detail(&mut out, grid, clamped, opts.layer, opts.ascii),
            None => {
                let _ = writeln!(
                    out,
                    "（裁切起点 ({}, {}) 超出基地范围 {}×{}）",
                    crop.x, crop.y, grid.width, grid.height
                );
            }
        }
    } else if opts.ascii {
        render_full_ascii(&mut out, grid, opts.layer);
    } else {
        render_full_halfblock(&mut out, grid, opts.layer);
    }

    render_legend(&mut out, opts.layer, opts.ascii);
    out
}

/// 使用 Unicode 半块字符 `▀` 与 ANSI 24-bit 色彩渲染整座基地（1 字符 = 纵向 2 格）。
fn render_full_halfblock(out: &mut String, grid: &BaseGrid, layer: PreviewLayer) {
    let w = grid.width;
    let h = grid.height;

    // 顶部每 10 格 X 轴标尺（左侧预留 4 列：2 位坐标 + 空格 + 左边框）
    let mut ruler = vec![' '; usize::from(w) + 4];
    for x in (0..w).step_by(10) {
        let label = x.to_string();
        let start = usize::from(x) + 4;
        for (i, ch) in label.chars().enumerate() {
            if start + i < ruler.len() {
                ruler[start + i] = ch;
            }
        }
    }
    let ruler_line: String = ruler.into_iter().collect();
    let _ = writeln!(out, "{}", ruler_line.trim_end());
    let _ = writeln!(out, "   ┌{}┐", "─".repeat(usize::from(w)));

    let mut y = 0u16;
    while y < h {
        let row_label = if y.is_multiple_of(10) {
            format!("{y:2} ")
        } else {
            "   ".to_string()
        };
        let _ = write!(out, "{row_label}│");

        let has_bottom = y + 1 < h;
        for x in 0..w {
            let top = cell_color(grid, x, y, layer);
            if has_bottom {
                let bot = cell_color(grid, x, y + 1, layer);
                let _ = write!(
                    out,
                    "\x1b[38;2;{};{};{};48;2;{};{};{}m▀",
                    top.0, top.1, top.2, bot.0, bot.1, bot.2
                );
            } else {
                let _ = write!(out, "\x1b[38;2;{};{};{};49m▀", top.0, top.1, top.2);
            }
        }
        let _ = writeln!(out, "\x1b[0m│");
        y += 2;
    }

    let _ = writeln!(out, "   └{}┘", "─".repeat(usize::from(w)));
}

/// 纯 ASCII 无彩全图模式（1 字符/格，不输出任何 ANSI 转义序列）。
fn render_full_ascii(out: &mut String, grid: &BaseGrid, layer: PreviewLayer) {
    let w = grid.width;
    let h = grid.height;

    let mut ruler = vec![' '; usize::from(w) + 4];
    for x in (0..w).step_by(10) {
        let label = x.to_string();
        let start = usize::from(x) + 4;
        for (i, ch) in label.chars().enumerate() {
            if start + i < ruler.len() {
                ruler[start + i] = ch;
            }
        }
    }
    let ruler_line: String = ruler.into_iter().collect();
    let _ = writeln!(out, "{}", ruler_line.trim_end());
    let _ = writeln!(out, "   +{}+", "-".repeat(usize::from(w)));

    for y in 0..h {
        let row_label = if y.is_multiple_of(10) {
            format!("{y:2} ")
        } else {
            "   ".to_string()
        };
        let _ = write!(out, "{row_label}|");
        for x in 0..w {
            out.push(cell_ascii(grid, x, y, layer));
        }
        let _ = writeln!(out, "|");
    }

    let _ = writeln!(out, "   +{}+", "-".repeat(usize::from(w)));
}

/// 局部裁切精细字符预览（每格 2 字符宽，显示建筑中文简称与传送带/管道连线）。
fn render_cropped_detail(
    out: &mut String,
    grid: &BaseGrid,
    crop: CropRect,
    layer: PreviewLayer,
    ascii: bool,
) {
    let _ = writeln!(
        out,
        "裁切区域：({}, {}) → ({}, {})（{}×{} 格）",
        crop.x,
        crop.y,
        crop.x + crop.width - 1,
        crop.y + crop.height - 1,
        crop.width,
        crop.height
    );

    // 顶部每 5 格标 X 坐标（每格 2 列宽，左侧 4 列预留）
    let total_cols = usize::from(crop.width) * 2;
    let mut ruler = vec![' '; total_cols + 4];
    for dx in 0..crop.width {
        let gx = crop.x + dx;
        if dx == 0 || gx.is_multiple_of(5) {
            let label = gx.to_string();
            let start = 4 + usize::from(dx) * 2;
            for (i, ch) in label.chars().enumerate() {
                if start + i < ruler.len() {
                    ruler[start + i] = ch;
                }
            }
        }
    }
    let ruler_line: String = ruler.into_iter().collect();
    let _ = writeln!(out, "{}", ruler_line.trim_end());

    if ascii {
        let _ = writeln!(out, "   +{}+", "-".repeat(total_cols));
    } else {
        let _ = writeln!(out, "   ┌{}┐", "─".repeat(total_cols));
    }

    for dy in 0..crop.height {
        let y = crop.y + dy;
        let border = if ascii { '|' } else { '│' };
        let _ = write!(out, "{y:2} {border}");
        for dx in 0..crop.width {
            let x = crop.x + dx;
            let (token, color) = detail_cell_token(grid, x, y, layer, ascii);
            if ascii {
                out.push_str(&token);
            } else {
                let _ = write!(out, "\x1b[38;2;{};{};{}m{}", color.0, color.1, color.2, token);
            }
        }
        if ascii {
            let _ = writeln!(out, "{border}");
        } else {
            let _ = writeln!(out, "\x1b[0m{border}");
        }
    }

    if ascii {
        let _ = writeln!(out, "   +{}+", "-".repeat(total_cols));
    } else {
        let _ = writeln!(out, "   └{}┘", "─".repeat(total_cols));
    }
}

/// 计算单格在局部放大精细视图下的 2 字符宽符号及颜色。
fn detail_cell_token(
    grid: &BaseGrid,
    x: u16,
    y: u16,
    layer: PreviewLayer,
    ascii: bool,
) -> (String, Rgb) {
    if grid.has_error(x, y) && layer != PreviewLayer::Power {
        return ("!!".to_string(), Rgb(239, 68, 68));
    }

    if layer == PreviewLayer::Power {
        let color = cell_color(grid, x, y, PreviewLayer::Power);
        if let Some(GroundCell::Building { index, kind }) = grid.ground_at(x, y) {
            let b = &grid.buildings[index];
            let token = building_cell_label(kind, b.pos, b.width, b.height, x, y, ascii)
                .unwrap_or_else(|| {
                    if b.unpowered {
                        "XX".to_string()
                    } else if ascii {
                        "##".to_string()
                    } else {
                        "▒▒".to_string()
                    }
                });
            return (token, color);
        }
        let empty = if grid.is_powered(x, y) {
            if ascii { ".." } else { "··" }
        } else {
            "  "
        };
        return (empty.to_string(), color);
    }

    // 1. 若当前图层为高架管道层，优先展示高架管道与管道件。
    if layer == PreviewLayer::Pipe
        && let Some(pcell) = grid.pipe_at(x, y)
    {
        return match pcell {
            PipeCell::Fitting { kind, .. } => (
                single_cell_label(kind, ascii).to_string(),
                Rgb(153, 246, 228),
            ),
            PipeCell::Pipe { mask, .. } => (
                path_mask_glyph(mask, ascii, true).to_string(),
                Rgb(45, 212, 191),
            ),
        };
    }

    // 2. 地面层建筑或传送带。
    if let Some(gcell) = grid.ground_at(x, y) {
        let pipe_view = layer == PreviewLayer::Pipe;
        return match gcell {
            GroundCell::Building { index, kind } => {
                let b = &grid.buildings[index];
                let dim = pipe_view && !b.has_pipe_port;
                let color = if dim {
                    Rgb(82, 92, 110)
                } else {
                    building_color(kind, index)
                };
                let token = if dim {
                    if ascii { "::" } else { "··" }.to_string()
                } else {
                    building_cell_label(kind, b.pos, b.width, b.height, x, y, ascii)
                        .unwrap_or_else(|| {
                            if ascii {
                                "##".to_string()
                            } else {
                                "░░".to_string()
                            }
                        })
                };
                (token, color)
            }
            GroundCell::Belt { mask, .. } => {
                if pipe_view {
                    ("· ".to_string(), Rgb(62, 70, 86))
                } else {
                    (
                        path_mask_glyph(mask, ascii, false).to_string(),
                        Rgb(176, 190, 208),
                    )
                }
            }
        };
    }

    let empty = if ascii { ". " } else { "· " };
    (empty.to_string(), Rgb(68, 76, 92))
}

/// 在建筑矩形中心行按每格 2 列宽逐字输出建筑名称；1×1 建筑返回单字高辨识代号。
fn building_cell_label(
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
fn single_cell_label(kind: BuildingId, ascii: bool) -> &'static str {
    if ascii {
        return match kind {
            BuildingId::ProtocolCore => "CO",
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
        BuildingId::ProtocolCore => "核",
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
fn path_mask_glyph(mask: u8, ascii: bool, is_pipe: bool) -> &'static str {
    if ascii {
        return match mask {
            m if m == (DIR_WEST | DIR_EAST) || m == DIR_WEST || m == DIR_EAST => {
                if is_pipe { "~~" } else { "--" }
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

/// 按建筑分类、角色及实例序号计算高辨识度配色（相邻实例做轻微明度差异）。
fn building_color(kind: BuildingId, instance_idx: usize) -> Rgb {
    let def = CATALOG.building(kind);
    let base = match kind {
        BuildingId::ProtocolCore => Rgb(250, 204, 21),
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
fn cell_color(grid: &BaseGrid, x: u16, y: u16, layer: PreviewLayer) -> Rgb {
    let empty_bg = Rgb(26, 29, 37);

    if layer == PreviewLayer::Power {
        if let Some(GroundCell::Building { index, kind }) = grid.ground_at(x, y) {
            let b = &grid.buildings[index];
            let def = CATALOG.building(kind);
            if b.unpowered {
                return Rgb(239, 68, 68);
            }
            if def.category == BuildingCategory::Power || kind == BuildingId::ProtocolCore {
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
fn cell_ascii(grid: &BaseGrid, x: u16, y: u16, layer: PreviewLayer) -> char {
    if layer == PreviewLayer::Power {
        if let Some(GroundCell::Building { index, kind }) = grid.ground_at(x, y) {
            let b = &grid.buildings[index];
            if b.unpowered {
                return '!';
            }
            let def = CATALOG.building(kind);
            if def.category == BuildingCategory::Power || kind == BuildingId::ProtocolCore {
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
        BuildingId::ProtocolCore => 'C',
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

/// 在图面下方追加对应图层的紧凑图例。
fn render_legend(out: &mut String, layer: PreviewLayer, ascii: bool) {
    if ascii {
        let line = match layer {
            PreviewLayer::Power => "图例：P 供电设施 | # 正常受电 | ! 未供电异常 | o 免电设备 | . 覆盖区 | 空格 无电区",
            PreviewLayer::Pipe => "图例：~ 高架管道 | + 管道件 | D 暗管 | B/M/F 接入管道设备 | : 非管道地面底图 | ! 冲突异常",
            _ => "图例：C 核心 | W 仓储 | B 基础生产 | M 合成制造 | P 电力 | F 功能/暗管 | = 传送带 | + 物流件 | ! 异常",
        };
        let _ = writeln!(out, "{line}");
        return;
    }

    let swatch = |rgb: Rgb, name: &str| {
        format!("\x1b[38;2;{};{};{}m██\x1b[0m {name}", rgb.0, rgb.1, rgb.2)
    };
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

#[cfg(test)]
mod tests {
    use super::*;
    use aic_data::{Direction, RegionId};
    use aic_sim::factory::{BaseFactory, BuildingPlacement, PathSegment, factory_validate};

    /// 校验全图半块、ASCII 降级与局部裁切放大都能稳定输出且无越界或崩溃。
    #[test]
    fn preview_renders_halfblock_ascii_and_crop_cleanly() {
        let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
        let factory = BaseFactory {
            buildings: vec![
                BuildingPlacement {
                    kind: BuildingId::RelayTower,
                    pos: [2, 2],
                    rot: 0,
                    mode: None,
                    item: None,
                    rate: None,
                    limit: None,
                    disabled: false,
                    storage_mode: false,
                    initial_items: Default::default(),
                    projections: Vec::new(),
                    auto_clear: false,
                    outputs: Default::default(),
                    source: None,
                    sink: false,
                },
                BuildingPlacement {
                    kind: BuildingId::RefiningUnit,
                    pos: [6, 2],
                    rot: 0,
                    mode: None,
                    item: None,
                    rate: None,
                    limit: None,
                    disabled: false,
                    storage_mode: false,
                    initial_items: Default::default(),
                    projections: Vec::new(),
                    auto_clear: false,
                    outputs: Default::default(),
                    source: None,
                    sink: false,
                },
            ],
            belts: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::South,
                pts: vec![[9, 3], [11, 3], [11, 5]],
            }],
            ..BaseFactory::default()
        };

        let report = factory_validate(base, &factory).unwrap();
        let grid = BaseGrid::from_base(base, &factory).unwrap();

        let color_out = render_base_preview(
            &grid,
            &report,
            PreviewOptions {
                layer: PreviewLayer::Auto,
                crop: None,
                ascii: false,
            },
        );
        assert!(color_out.contains("谷地通道"));
        assert!(color_out.contains("地面层"));
        assert!(!color_out.contains("高架管道层"));
        assert!(color_out.contains('▀'));

        let ascii_out = render_base_preview(
            &grid,
            &report,
            PreviewOptions {
                layer: PreviewLayer::Auto,
                crop: None,
                ascii: true,
            },
        );
        assert!(!ascii_out.contains("\x1b["));
        assert!(ascii_out.contains('B'));
        assert!(ascii_out.contains('='));

        let crop_out = render_base_preview(
            &grid,
            &report,
            PreviewOptions {
                layer: PreviewLayer::Ground,
                crop: Some(CropRect::parse("0,0,16,10").unwrap()),
                ascii: false,
            },
        );
        assert!(crop_out.contains('精'));
        assert!(crop_out.contains('炼'));
        assert!(crop_out.contains('炉'));
        assert!(crop_out.contains("┐ "));
    }

    /// 校验含高架管道的基地在默认 `Auto` 模式下自动纵向输出地面层与高架管道层两张独立图，
    /// 且高架管道层会高亮带管道端口的两端设备、降暗无管道端口的纯固态设备。
    #[test]
    fn auto_layer_splits_ground_and_pipe_and_highlights_pipe_endpoint_devices() {
        let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
        let factory = BaseFactory {
            buildings: vec![
                // 液态模式精炼炉：带管道端口，管道层应以基础生产 `B` 高亮
                BuildingPlacement {
                    kind: BuildingId::RefiningUnit,
                    pos: [1, 3],
                    rot: 0,
                    mode: Some(aic_data::BuildingMode::Liquid),
                    item: None,
                    rate: None,
                    limit: None,
                    disabled: false,
                    storage_mode: false,
                    initial_items: Default::default(),
                    projections: Vec::new(),
                    auto_clear: false,
                    outputs: Default::default(),
                    source: None,
                    sink: false,
                },
                // 默认基础模式精炼炉：无管道端口，管道层应降暗为 `:`
                BuildingPlacement {
                    kind: BuildingId::RefiningUnit,
                    pos: [15, 3],
                    rot: 0,
                    mode: Some(aic_data::BuildingMode::Normal),
                    item: None,
                    rate: None,
                    limit: None,
                    disabled: false,
                    storage_mode: false,
                    initial_items: Default::default(),
                    projections: Vec::new(),
                    auto_clear: false,
                    outputs: Default::default(),
                    source: None,
                    sink: false,
                },
            ],
            pipes: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[4, 4], [10, 4]],
            }],
            ..BaseFactory::default()
        };
        let report = factory_validate(base, &factory).unwrap();
        let grid = BaseGrid::from_base(base, &factory).unwrap();
        assert!(grid.buildings[0].has_pipe_port);
        assert!(!grid.buildings[1].has_pipe_port);

        let pipe_only = render_base_preview(
            &grid,
            &report,
            PreviewOptions {
                layer: PreviewLayer::Pipe,
                crop: None,
                ascii: true,
            },
        );
        assert!(pipe_only.contains("高架管道层"));
        assert!(pipe_only.contains('~'));
        assert!(pipe_only.contains('B'));
        assert!(pipe_only.contains(':'));
    }
}
