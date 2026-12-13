//! 局部裁切精细字符预览渲染器（每格 2 列宽，支持中文建筑名称与正交框线连线）。

use std::fmt::Write as _;

use aic_sim::factory::{BaseGrid, GroundCell, PipeCell};

use crate::render::factory_map::palette::{
    Rgb, building_cell_label, building_color, cell_color, path_mask_glyph, single_cell_label,
};
use crate::render::factory_map::{CropRect, PreviewLayer};

/// 局部裁切精细字符预览（每格 2 字符宽，显示建筑中文简称与传送带/管道连线）。
pub(super) fn render_cropped_detail(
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
                let _ = write!(
                    out,
                    "\x1b[38;2;{};{};{}m{}",
                    color.0, color.1, color.2, token
                );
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
                    building_cell_label(kind, b.pos, b.width, b.height, x, y, ascii).unwrap_or_else(
                        || {
                            if ascii {
                                "##".to_string()
                            } else {
                                "░░".to_string()
                            }
                        },
                    )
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
