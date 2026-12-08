//! 整座基地的全图终端渲染器（Unicode 半块 24-bit 彩图与无彩 ASCII 图）。

use std::fmt::Write as _;

use aic_sim::factory::BaseGrid;

use crate::render::factory_map::PreviewLayer;
use crate::render::factory_map::palette::{cell_ascii, cell_color};

/// 使用 Unicode 半块字符 `▀` 与 ANSI 24-bit 色彩渲染整座基地（1 字符 = 纵向 2 格，无背景网格线）。
pub(super) fn render_full_halfblock(out: &mut String, grid: &BaseGrid, layer: PreviewLayer) {
    let w = grid.width;
    let h = grid.height;

    write_x_ruler(out, w);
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
pub(super) fn render_full_ascii(out: &mut String, grid: &BaseGrid, layer: PreviewLayer) {
    let w = grid.width;
    let h = grid.height;

    write_x_ruler(out, w);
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

/// 输出顶部每 10 格 X 轴标尺（左侧预留 4 列：2 位坐标 + 空格 + 左边框）。
fn write_x_ruler(out: &mut String, width: u16) {
    let mut ruler = vec![' '; usize::from(width) + 4];
    for x in (0..width).step_by(10) {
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
}
