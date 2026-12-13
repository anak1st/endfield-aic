//! 基地 2D 空间快照终端逐张纵向渲染器模块。
//!
//! 职责拆分：
//! - `palette`：建筑/物流 RGB 色板、ASCII 符号、中文简称、正交框线与图例；
//! - `full`：整座基地半块 24-bit 彩图与无彩 ASCII 全图；
//! - `crop`：局部裁切放大精细字符视图（每格 2 列宽）；
//! - 本模块：渲染配置类型、整区逐张纵向编排及自动双层（地面层 + 高架管道层）分图调度。

mod crop;
mod full;
mod palette;

use std::fmt::Write as _;

use aic_data::{CATALOG, RegionId};
use aic_sim::factory::{BaseGrid, ValidationReport};

use crate::render::fmt::validation_status_zh;

/// 预览图层模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewLayer {
    /// 自动分层（默认）：无高架管道时仅输出地面层 1 张图；含高架管道时逐张纵向输出地面层 + 高架管道层 2 张独立图。
    Auto,
    /// 仅显示地面层（建筑与传送带，无高架管道遮挡）。
    Ground,
    /// 仅突出高架管道层（同时高亮管道两端带管道端口的设备，非管道地面建筑降暗作底图参照）。
    Pipe,
    /// 供电覆盖视图（覆盖范围、供电设施与未供电告警设备）。
    Power,
}

impl PreviewLayer {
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

/// 终端基地空间渲染选项。
#[derive(Debug, Clone, Copy)]
pub struct PreviewOptions {
    /// 目标图层模式。
    pub layer: PreviewLayer,
    /// 可选局部放大裁切窗口。
    pub crop: Option<CropRect>,
    /// 是否强制无彩 ASCII 文本输出。
    pub ascii: bool,
}

/// 按地区基地顺序逐张纵向渲染多座基地预览文本（绝不横向并排）。
pub fn render_region_preview(
    title: &str,
    region: RegionId,
    inspected: &[(BaseGrid, ValidationReport)],
    opts: PreviewOptions,
) -> String {
    let region_def = CATALOG.region(region);
    let mut out = format!(
        "{title} · 地区：{}（{}）· 共 {} 座基地\n\n",
        region_def.name,
        region,
        inspected.len()
    );
    for (idx, (grid, report)) in inspected.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str(&render_base_preview(grid, report, opts));
    }
    out
}

/// 渲染单座基地的预览文本。
///
/// 在默认 `Auto` 模式下：若该基地存在高架管道或暗管设施，则按顺序纵向输出「地面层」与「高架管道层」两张独立图；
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

/// 渲染单张视图（标题栏 + 统计概要 + 图面 + 底部图例）。
fn render_single_view(grid: &BaseGrid, report: &ValidationReport, opts: PreviewOptions) -> String {
    let mut out = String::new();
    let b_total: u32 = report.building_counts.values().sum();
    let status = validation_status_zh(report);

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

    if let Some(crop_rect) = opts.crop {
        match crop_rect.clamp_to(grid.width, grid.height) {
            Some(clamped) => {
                crop::render_cropped_detail(&mut out, grid, clamped, opts.layer, opts.ascii)
            }
            None => {
                let _ = writeln!(
                    out,
                    "（裁切起点 ({}, {}) 超出基地范围 {}×{}）",
                    crop_rect.x, crop_rect.y, grid.width, grid.height
                );
            }
        }
    } else if opts.ascii {
        full::render_full_ascii(&mut out, grid, opts.layer);
    } else {
        full::render_full_halfblock(&mut out, grid, opts.layer);
    }

    palette::render_legend(&mut out, opts.layer, opts.ascii);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use aic_data::{BuildingId, BuildingMode, Direction, RegionId};
    use aic_sim::factory::{BaseFactory, BuildingPlacement, PathSegment, factory_inspect};

    fn make_placement(
        kind: BuildingId,
        pos: [u16; 2],
        mode: Option<BuildingMode>,
    ) -> BuildingPlacement {
        BuildingPlacement {
            kind,
            pos,
            rot: 0,
            mode,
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
        }
    }

    /// 校验全图半块、ASCII 降级与局部裁切放大都能稳定输出且无越界或崩溃。
    #[test]
    fn preview_renders_halfblock_ascii_and_crop_cleanly() {
        let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
        let factory = BaseFactory {
            buildings: vec![
                make_placement(BuildingId::RelayTower, [2, 2], None),
                make_placement(BuildingId::RefiningUnit, [6, 2], None),
            ],
            belts: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::South,
                pts: vec![[9, 3], [11, 3], [11, 5]],
            }],
            ..BaseFactory::default()
        };

        let (grid, report) = factory_inspect(base, &factory).unwrap();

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
                crop: Some(CropRect {
                    x: 0,
                    y: 0,
                    width: 16,
                    height: 10,
                }),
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
                make_placement(BuildingId::RefiningUnit, [1, 3], Some(BuildingMode::Liquid)),
                make_placement(
                    BuildingId::RefiningUnit,
                    [15, 3],
                    Some(BuildingMode::Normal),
                ),
            ],
            pipes: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[4, 4], [10, 4]],
            }],
            ..BaseFactory::default()
        };
        let (grid, report) = factory_inspect(base, &factory).unwrap();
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
