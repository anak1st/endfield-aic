//! 相对坐标声明式蓝图结构、包围盒、归一化、整体旋转与 BOM 汇总。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use aic_data::{BuildingId, CATALOG, ItemId};
use aic_sim::factory::{BuildingPlacement, PathSegment, rotate_footprint, rotate_point};
use serde::{Deserialize, Serialize};

use crate::error::BlueprintError;

/// 蓝图在 2D 网格上的轴对齐最小包围盒。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BlueprintBounds {
    /// 包围盒左上角 X 坐标。
    pub min_x: u16,
    /// 包围盒左上角 Y 坐标。
    pub min_y: u16,
    /// 包围盒宽度（空蓝图为 `0`）。
    pub width: u16,
    /// 包围盒高度（空蓝图为 `0`）。
    pub height: u16,
}

impl BlueprintBounds {
    /// 判断蓝图是否为空。
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
}

/// 可复用、不绑定具体基地的 2D 蓝图模板。
///
/// 蓝图记录相对坐标下的建筑、传送带、管道与暗管配对，可通过 `stamp` 粘贴落位到任意基地实景，
/// 也可通过 `capture` 从基地实景中框选截取出来保存与分享。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Blueprint {
    /// 建筑与 1×1 物流功能件（统一使用内部 `BuildingId`）。
    pub buildings: Vec<BuildingPlacement>,
    /// 地面层传送带折线路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub belts: Vec<PathSegment>,
    /// 高架层管道折线路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pipes: Vec<PathSegment>,
    /// 内部暗管配对列表：`[暗管入口坐标, 暗管出口坐标]`。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conduits: Vec<[[u16; 2]; 2]>,
    /// 可选：随整基地蓝图附带的地区总仓冷启动建议库存（非蓝图几何本体，落位时可一并合并）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub initial_warehouse: BTreeMap<ItemId, u64>,
}

impl Blueprint {
    /// 从 JSON 字符串解析蓝图。
    pub fn from_json_str(content: &str, path_hint: &Path) -> Result<Self, BlueprintError> {
        serde_json::from_str(content).map_err(|source| BlueprintError::Json {
            path: path_hint.to_path_buf(),
            source,
        })
    }

    /// 从磁盘 JSON 文件读取并解析蓝图。
    pub fn from_file(path: &Path) -> Result<Self, BlueprintError> {
        let content = fs::read_to_string(path).map_err(|source| BlueprintError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_json_str(&content, path)
    }

    /// 序列化为格式化 JSON 字符串。
    pub fn to_json_pretty(&self, path_hint: &Path) -> Result<String, BlueprintError> {
        serde_json::to_string_pretty(self).map_err(|source| BlueprintError::Json {
            path: path_hint.to_path_buf(),
            source,
        })
    }

    /// 将蓝图保存至指定磁盘 JSON 文件。
    pub fn save_to_file(&self, path: &Path) -> Result<(), BlueprintError> {
        let content = self.to_json_pretty(path)?;
        fs::write(path, content).map_err(|source| BlueprintError::Io {
            path: path.to_path_buf(),
            source,
        })
    }

    /// 计算蓝图内所有建筑占地、路径拐点与暗管端点的最小包围盒。
    pub fn bounds(&self) -> BlueprintBounds {
        let mut min_x = u16::MAX;
        let mut min_y = u16::MAX;
        let mut max_x_excl = 0u16;
        let mut max_y_excl = 0u16;

        let mut include_rect = |x: u16, y: u16, w: u16, h: u16| {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x_excl = max_x_excl.max(x.saturating_add(w));
            max_y_excl = max_y_excl.max(y.saturating_add(h));
        };

        for b in &self.buildings {
            let def = CATALOG.building(b.kind);
            let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
            include_rect(b.pos[0], b.pos[1], fw, fh);
        }
        for seg in self.belts.iter().chain(self.pipes.iter()) {
            for &[x, y] in &seg.pts {
                include_rect(x, y, 1, 1);
            }
        }
        for &[from, to] in &self.conduits {
            include_rect(from[0], from[1], 1, 1);
            include_rect(to[0], to[1], 1, 1);
        }

        if min_x == u16::MAX {
            BlueprintBounds::default()
        } else {
            BlueprintBounds {
                min_x,
                min_y,
                width: max_x_excl.saturating_sub(min_x),
                height: max_y_excl.saturating_sub(min_y),
            }
        }
    }

    /// 将蓝图左上角平移归零至 `(0, 0)`，产出归一化后的相对坐标蓝图。
    pub fn normalize(&self) -> Self {
        let b = self.bounds();
        if b.is_empty() || (b.min_x == 0 && b.min_y == 0) {
            return self.clone();
        }
        let dx = b.min_x;
        let dy = b.min_y;
        Self {
            buildings: self
                .buildings
                .iter()
                .map(|item| {
                    let mut cloned = item.clone();
                    cloned.pos = [item.pos[0] - dx, item.pos[1] - dy];
                    cloned
                })
                .collect(),
            belts: shift_segments(&self.belts, dx, dy),
            pipes: shift_segments(&self.pipes, dx, dy),
            conduits: self
                .conduits
                .iter()
                .map(|&[a, c]| [[a[0] - dx, a[1] - dy], [c[0] - dx, c[1] - dy]])
                .collect(),
            initial_warehouse: self.initial_warehouse.clone(),
        }
    }

    /// 围绕归一化后的自身包围盒顺时针整体旋转 `rot` 度（仅支持 `0 / 90 / 180 / 270`）。
    pub fn rotate_cw(&self, rot: u16) -> Result<Self, BlueprintError> {
        if !matches!(rot, 0 | 90 | 180 | 270) {
            return Err(BlueprintError::InvalidRotation(rot));
        }
        let norm = self.normalize();
        if rot == 0 {
            return Ok(norm);
        }
        let bounds = norm.bounds();
        if bounds.is_empty() {
            return Ok(norm);
        }
        let (bw, bh) = (bounds.width, bounds.height);

        let buildings = norm
            .buildings
            .iter()
            .map(|b| {
                let def = CATALOG.building(b.kind);
                let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
                let [bx, by] = b.pos;
                let (nx, ny) = match rot {
                    90 => (bh - (by + fh), bx),
                    180 => (bw - (bx + fw), bh - (by + fh)),
                    270 => (by, bw - (bx + fw)),
                    _ => (bx, by),
                };
                let mut cloned = b.clone();
                cloned.pos = [nx, ny];
                cloned.rot = (b.rot + rot) % 360;
                cloned
            })
            .collect();

        let rotate_seg = |seg: &PathSegment| PathSegment {
            dir_in: seg.dir_in.rotate_cw(rot),
            dir_out: seg.dir_out.rotate_cw(rot),
            pts: seg
                .pts
                .iter()
                .map(|&[x, y]| {
                    let (nx, ny) = rotate_point(x, y, bw, bh, rot);
                    [nx, ny]
                })
                .collect(),
        };

        let belts = norm.belts.iter().map(rotate_seg).collect();
        let pipes = norm.pipes.iter().map(rotate_seg).collect();
        let conduits = norm
            .conduits
            .iter()
            .map(|&[a, c]| {
                let (ax, ay) = rotate_point(a[0], a[1], bw, bh, rot);
                let (cx, cy) = rotate_point(c[0], c[1], bw, bh, rot);
                [[ax, ay], [cx, cy]]
            })
            .collect();

        Ok(Self {
            buildings,
            belts,
            pipes,
            conduits,
            initial_warehouse: norm.initial_warehouse,
        })
    }

    /// 汇总蓝图内按建筑类型统计的材料清单（BOM，不含纯路径格）。
    pub fn bom(&self) -> BTreeMap<BuildingId, u32> {
        let mut counts = BTreeMap::new();
        for b in &self.buildings {
            *counts.entry(b.kind).or_insert(0) += 1;
        }
        counts
    }
}

/// 将路径段拐点坐标统一减去 `(dx, dy)` 偏移。
fn shift_segments(segments: &[PathSegment], dx: u16, dy: u16) -> Vec<PathSegment> {
    segments
        .iter()
        .map(|seg| PathSegment {
            dir_in: seg.dir_in,
            dir_out: seg.dir_out,
            pts: seg.pts.iter().map(|&[x, y]| [x - dx, y - dy]).collect(),
        })
        .collect()
}
