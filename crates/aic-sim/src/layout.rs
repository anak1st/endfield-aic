//! 纯内部 ID 声明式基地布局模型、路径展开与双层静态校验器。
//!
//! 布局 JSON 直接反序列化到 `aic-data` 强类型标识（`BuildingId`、`BuildingMode`、
//! `ItemId`、`Direction`、`ProjectionKind`），不包含任何外部翻译名或无意义的实体字符串 ID。

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use aic_data::{
    BaseAreaDef, BuildingId, BuildingMode, CATALOG, Direction, ItemId, PortFlow, PortKind,
    ProjectionKind, WarehouseBusSpec,
};
use serde::{Deserialize, Serialize};

use crate::error::SimError;

fn is_zero_u16(v: &u16) -> bool {
    *v == 0
}

fn is_false(v: &bool) -> bool {
    !*v
}

/// 单座工业基地的声明式布局文件结构（`layouts/<region>/<zone>.json`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BaseLayout {
    /// 建筑与 1×1 物流功能件（统一使用内部 `BuildingId`）。
    pub buildings: Vec<BuildingPlacement>,
    /// 地面层传送带折线路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub belts: Vec<PathSegment>,
    /// 高架层管道折线路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pipes: Vec<PathSegment>,
    /// 基地内部暗管配对列表：`[暗管入口坐标, 暗管出口坐标]`。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conduits: Vec<[[u16; 2]; 2]>,
}

/// 单个建筑或 1×1 物流功能件的摆放实例。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingPlacement {
    /// 建筑内部强类型标识。
    pub kind: BuildingId,
    /// 左上角网格坐标 `[x, y]`。
    pub pos: [u16; 2],
    /// 顺时针旋转角（`0` / `90` / `180` / `270`，默认 `0`）。
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub rot: u16,
    /// 运行模式（为设备默认模式时省略）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<BuildingMode>,
    /// 物品配置（取货口出货物品，或准入口过滤物品）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemId>,
    /// 限流速率（个/分钟，仅准入口有效）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<u32>,
    /// 定量通行上限（累计放行满该数量后自动关阀，仅物品准入口有效）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// 设备关闭开关（所有设备通用：`true` 表示手动关闭停机且不耗电，默认开启）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub disabled: bool,
    /// 仓储模式开关（仅协议储存箱有效：关闭无线传输，默认无线传输模式）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub storage_mode: bool,
    /// 明晦投影相位配置（明晦炉为 1 项，分影明晦炉为 `[东侧, 南侧]` 2 项）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projections: Vec<ProjectionKind>,
    /// 输出阻塞时自动清理溢流缓存开关（扩容反应池）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto_clear: bool,
    /// 反应池/扩容反应池输出端口物品过滤配置。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outputs: Option<ReactorOutputs>,
    /// 外部边界流体/气体供料声明（未配对暗管出口或边界管道准入口）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<ItemId>,
    /// 外部边界排污/泄洪声明（未配对暗管入口）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub sink: bool,
}

/// 反应池/扩容反应池多产物输出口过滤配置。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReactorOutputs {
    /// 第一路流体输出口（本地 `(w-1, 1)`）指定产物。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fluid_a: Option<ItemId>,
    /// 第二路流体输出口（本地 `(w-1, 3)`）指定产物。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fluid_b: Option<ItemId>,
    /// 固体输出口指定产物。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solid: Option<ItemId>,
}

/// 传送带或管道的正交折线段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathSegment {
    /// 起点格接收上游来料的方向。
    #[serde(rename = "in")]
    pub dir_in: Direction,
    /// 终点格向下游出料的方向。
    #[serde(rename = "out")]
    pub dir_out: Direction,
    /// 正交折线拐点序列（单格可仅含 1 个点）。
    pub pts: Vec<[u16; 2]>,
}

/// 单座基地静态校验结果。
#[derive(Debug, Clone, Serialize)]
pub struct ValidationReport {
    /// 基地所属地区标识字符串。
    pub region: String,
    /// 区域标识（如 `city`、`yinglongguan`、`old_dam`）。
    pub zone: String,
    /// 区域中文名。
    pub zone_name: String,
    /// 建设点中文名。
    pub base_name: String,
    /// 基地网格宽度。
    pub width: u16,
    /// 基地网格高度。
    pub height: u16,
    /// 地面层占用格数（含设备与传送带）。
    pub ground_occupied_cells: usize,
    /// 基地总格数。
    pub total_cells: usize,
    /// 传送带总格数。
    pub belt_cells: usize,
    /// 管道总格数。
    pub pipe_cells: usize,
    /// 按建筑类型汇总的实建台数（BOM）。
    pub building_counts: BTreeMap<BuildingId, u32>,
    /// 基地设备额定总耗电（不含发电）。
    pub power_demand: u32,
    /// 阻塞性静态错误列表。
    pub errors: Vec<String>,
    /// 非阻塞告警列表（如未连接端点、存取线计数提醒等）。
    pub warnings: Vec<String>,
}

impl ValidationReport {
    /// 地面空间利用率（百分比 `0.0..=100.0`）。
    pub fn occupancy_percent(&self) -> f64 {
        if self.total_cells == 0 {
            0.0
        } else {
            self.ground_occupied_cells as f64 * 100.0 / self.total_cells as f64
        }
    }

    /// 校验是否无阻塞性错误。
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

impl BaseLayout {
    /// 从 JSON 字符串解析基地布局。
    pub fn from_json_str(content: &str, path_hint: &Path) -> Result<Self, SimError> {
        serde_json::from_str(content).map_err(|source| SimError::Json {
            path: path_hint.to_path_buf(),
            source,
        })
    }

    /// 从磁盘文件读取并解析基地布局 JSON。
    pub fn from_file(path: &Path) -> Result<Self, SimError> {
        let content = fs::read_to_string(path).map_err(|source| SimError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_json_str(&content, path)
    }
}

/// 将建筑本地坐标 `(lx, ly)` 按顺时针角度 `rot` 变换到旋转后局部坐标。
pub const fn rotate_point(lx: u16, ly: u16, w: u16, h: u16, rot: u16) -> (u16, u16) {
    match rot % 360 {
        0 => (lx, ly),
        90 => (h - 1 - ly, lx),
        180 => (w - 1 - lx, h - 1 - ly),
        270 => (ly, w - 1 - lx),
        _ => (lx, ly),
    }
}

/// 将带符号的本地矩形区域（如环境投影或气体覆盖范围）按顺时针角度 `rot` 变换为 `(min_x, min_y, width, height)`。
pub fn rotate_rect(
    lx: i32,
    ly: i32,
    rw: i32,
    rh: i32,
    bw: i32,
    bh: i32,
    rot: u16,
) -> (i32, i32, i32, i32) {
    let corners = [
        (lx, ly),
        (lx + rw - 1, ly),
        (lx, ly + rh - 1),
        (lx + rw - 1, ly + rh - 1),
    ];
    let mut min_x = i32::MAX;
    let mut max_x = i32::MIN;
    let mut min_y = i32::MAX;
    let mut max_y = i32::MIN;
    for (x, y) in corners {
        let (rx, ry) = match rot % 360 {
            0 => (x, y),
            90 => (bh - 1 - y, x),
            180 => (bw - 1 - x, bh - 1 - y),
            270 => (y, bw - 1 - x),
            _ => (x, y),
        };
        min_x = min_x.min(rx);
        max_x = max_x.max(rx);
        min_y = min_y.min(ry);
        max_y = max_y.max(ry);
    }
    (min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
}

/// 计算顺时针旋转后的占地宽高 `(w, h)`。
pub const fn rotate_footprint(w: u16, h: u16, rot: u16) -> (u16, u16) {
    match rot % 360 {
        90 | 270 => (h, w),
        _ => (w, h),
    }
}

/// 判断该建筑标识是否属于高架管道层 1×1 物流件。
pub const fn fitting_is_pipe(kind: BuildingId) -> bool {
    matches!(
        kind,
        BuildingId::Pipe
            | BuildingId::PipeSplitter
            | BuildingId::PipeConverger
            | BuildingId::PipeConnector
            | BuildingId::PipeAdmission
    )
}

/// 判断该建筑标识是否属于地面传送带 1×1 物流件。
pub const fn fitting_is_belt(kind: BuildingId) -> bool {
    matches!(
        kind,
        BuildingId::Belt
            | BuildingId::BeltSplitter
            | BuildingId::BeltConverger
            | BuildingId::BeltConnector
            | BuildingId::BeltAdmission
    )
}

/// 判断该地面建筑是否允许高架管道/管道功能件从上方跨越（如传送带、存取线、存/取货口）。
pub const fn allows_pipe_overhead(kind: BuildingId) -> bool {
    fitting_is_belt(kind)
        || matches!(
            kind,
            BuildingId::WarehouseBusSource
                | BuildingId::WarehouseBusSegment
                | BuildingId::WarehouseLoader
                | BuildingId::WarehouseUnloader
        )
}

/// 判断位于 `relay_pos` 的 2×2 供电桩（12×12 覆盖区）是否覆盖指定建筑占地矩形。
pub fn relay_covers_footprint(relay_pos: [u16; 2], pos: [u16; 2], fw: u16, fh: u16) -> bool {
    let rx0 = relay_pos[0] as i32 - 5;
    let ry0 = relay_pos[1] as i32 - 5;
    let rx1 = relay_pos[0] as i32 + 6;
    let ry1 = relay_pos[1] as i32 + 6;
    let bx0 = pos[0] as i32;
    let by0 = pos[1] as i32;
    let bx1 = bx0 + fw as i32 - 1;
    let by1 = by0 + fh as i32 - 1;
    bx0 <= rx1 && bx1 >= rx0 && by0 <= ry1 && by1 >= ry0
}

/// 解析建筑实际生效的运行模式，并校验其合法性。
pub fn resolve_building_mode(
    zone: &str,
    b: &BuildingPlacement,
) -> Result<BuildingMode, SimError> {
    let def = CATALOG.building(b.kind);
    let mode = b.mode.unwrap_or_else(|| def.default_mode());
    if !def.modes.contains(&mode) {
        return Err(SimError::UnsupportedMode {
            zone: zone.to_string(),
            building: b.kind,
            x: b.pos[0],
            y: b.pos[1],
            mode,
        });
    }
    Ok(mode)
}

/// 将正交折线拐点展开为逐格坐标序列（含首尾格）。
pub fn expand_path(
    zone: &str,
    kind: &'static str,
    index: usize,
    pts: &[[u16; 2]],
) -> Result<Vec<[u16; 2]>, SimError> {
    if pts.is_empty() {
        return Err(SimError::InvalidPath {
            zone: zone.to_string(),
            kind,
            index,
            reason: "拐点列表不能为空".to_string(),
        });
    }
    let mut cells = vec![pts[0]];
    for pair in pts.windows(2) {
        let [x0, y0] = pair[0];
        let [x1, y1] = pair[1];
        if x0 == x1 && y0 == y1 {
            continue;
        }
        if x0 != x1 && y0 != y1 {
            return Err(SimError::InvalidPath {
                zone: zone.to_string(),
                kind,
                index,
                reason: format!("线段 ({x0},{y0})→({x1},{y1}) 不是水平或垂直正交段"),
            });
        }
        let dx = (x1 as i32 - x0 as i32).signum();
        let dy = (y1 as i32 - y0 as i32).signum();
        let mut x = x0 as i32;
        let mut y = y0 as i32;
        while x != x1 as i32 || y != y1 as i32 {
            x += dx;
            y += dy;
            cells.push([x as u16, y as u16]);
        }
    }
    Ok(cells)
}

/// 执行单座基地布局的静态空间、端口与地区规格校验。
pub fn layout_validate(
    base: &BaseAreaDef,
    layout: &BaseLayout,
) -> Result<ValidationReport, SimError> {
    let bw = base.width;
    let bh = base.height;
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut building_counts: BTreeMap<BuildingId, u32> = BTreeMap::new();
    let mut power_demand: u32 = 0;

    // 地面层占用表（建筑 + 传送带）与高架管道层占用表（管道 + 管道功能件）
    let mut ground_grid: HashMap<(u16, u16), (BuildingId, [u16; 2])> = HashMap::new();
    let mut pipe_grid: HashMap<(u16, u16), (BuildingId, [u16; 2])> = HashMap::new();
    let mut conduits_by_pos: HashMap<[u16; 2], BuildingId> = HashMap::new();

    // 端口索引，用于检验传送带与管道的端点是否对接有效端口
    let mut belt_ports: HashMap<(i32, i32, Direction), (bool, bool)> = HashMap::new();
    let mut pipe_ports: HashMap<(i32, i32, Direction), (bool, bool)> = HashMap::new();

    // 预先收集供电桩坐标，用于统计耗电（仓储模式/无电的协议储存箱省电 0W）与校验供电覆盖
    let relays: Vec<[u16; 2]> = layout
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingId::RelayTower)
        .map(|b| b.pos)
        .collect();

    for b in &layout.buildings {
        if !matches!(b.rot, 0 | 90 | 180 | 270) {
            return Err(SimError::InvalidRotation {
                zone: base.zone.to_string(),
                building: b.kind,
                x: b.pos[0],
                y: b.pos[1],
                rot: b.rot,
            });
        }
        let mode = resolve_building_mode(base.zone, b)?;
        let def = CATALOG.building(b.kind);
        *building_counts.entry(b.kind).or_insert(0) += 1;

        let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
        let powered = relays.is_empty()
            || relays
                .iter()
                .any(|&rp| relay_covers_footprint(rp, b.pos, fw, fh));
        // 只要接入电网且未手动关闭，即恒定消耗额定功率（与是否在生产、仓储/无线传输模式无关）
        if !b.disabled && powered {
            power_demand += def.power_usage;
        }
        if !b.disabled
            && !relays.is_empty()
            && def.power_usage > 0
            && b.kind != BuildingId::ProtocolStash
            && !powered
        {
            errors.push(format!(
                "{}({},{}) 耗电 {}W 但未处于任何供电桩 12×12 供电范围内",
                def.name, b.pos[0], b.pos[1], def.power_usage
            ));
        }
        let [x0, y0] = b.pos;
        if x0 + fw > bw || y0 + fh > bh {
            errors.push(format!(
                "{}（{}×{}，rot={}°）位于 ({},{}) 超出基地边界 {}×{}",
                def.name, fw, fh, b.rot, x0, y0, bw, bh
            ));
        }

        let target_grid = if fitting_is_pipe(b.kind) {
            &mut pipe_grid
        } else {
            &mut ground_grid
        };
        for dx in 0..fw {
            for dy in 0..fh {
                let cell = (x0 + dx, y0 + dy);
                if let Some((prev_kind, prev_pos)) = target_grid.get(&cell) {
                    errors.push(format!(
                        "网格 ({},{}) 存在重叠：{}({},{}) 与 {}({},{})",
                        cell.0,
                        cell.1,
                        CATALOG.building(*prev_kind).name,
                        prev_pos[0],
                        prev_pos[1],
                        def.name,
                        x0,
                        y0
                    ));
                } else {
                    target_grid.insert(cell, (b.kind, b.pos));
                }
            }
        }

        if matches!(
            b.kind,
            BuildingId::ConduitInlet
                | BuildingId::ConduitOutlet
                | BuildingId::ConduitInletManifold
                | BuildingId::ConduitOutletManifold
        ) {
            conduits_by_pos.insert(b.pos, b.kind);
        }

        // 记录该建筑有效端口
        for port in def.ports {
            if let Some(req_mode) = port.mode
                && req_mode != mode
            {
                continue;
            }
            let (rx, ry) = rotate_point(
                port.x as u16,
                port.y as u16,
                def.width as u16,
                def.height as u16,
                b.rot,
            );
            let rd = port.dir.rotate_cw(b.rot);
            let key = ((x0 + rx) as i32, (y0 + ry) as i32, rd);
            let map = match port.kind {
                PortKind::Belt => &mut belt_ports,
                PortKind::Pipe => &mut pipe_ports,
            };
            let entry = map.entry(key).or_insert((false, false));
            match port.flow {
                PortFlow::Input | PortFlow::ActivationInput => entry.0 = true,
                PortFlow::Output => entry.1 = true,
            }
        }
    }

    // 校验地面传送带路径
    let mut belt_cells = 0usize;
    for (idx, seg) in layout.belts.iter().enumerate() {
        let cells = expand_path(base.zone, "传送带", idx, &seg.pts)?;
        belt_cells += cells.len();
        for &[cx, cy] in &cells {
            if cx >= bw || cy >= bh {
                errors.push(format!("第 {idx} 条传送带格 ({cx},{cy}) 超出基地边界"));
                continue;
            }
            if let Some((prev_kind, prev_pos)) = ground_grid.get(&(cx, cy)) {
                errors.push(format!(
                    "第 {idx} 条传送带格 ({cx},{cy}) 与 {}({},{}) 冲突",
                    CATALOG.building(*prev_kind).name,
                    prev_pos[0],
                    prev_pos[1]
                ));
            } else {
                ground_grid.insert((cx, cy), (BuildingId::Belt, [cx, cy]));
            }
        }
        // 端点连接检查
        let [sx, sy] = cells[0];
        let (dx, dy) = seg.dir_in.delta();
        let up = (sx as i32 + dx, sy as i32 + dy, seg.dir_in.opposite());
        if !belt_ports.get(&up).is_some_and(|p| p.1) {
            warnings.push(format!(
                "第 {idx} 条传送带起点 ({sx},{sy}) 的 {:?} 侧未对接有效出料口",
                seg.dir_in
            ));
        }
        let [ex, ey] = *cells.last().unwrap();
        let (dx, dy) = seg.dir_out.delta();
        let dn = (ex as i32 + dx, ey as i32 + dy, seg.dir_out.opposite());
        if !belt_ports.get(&dn).is_some_and(|p| p.0) {
            warnings.push(format!(
                "第 {idx} 条传送带终点 ({ex},{ey}) 的 {:?} 侧未对接有效进料口",
                seg.dir_out
            ));
        }
    }

    // 校验高架管道路径
    let mut pipe_cells = 0usize;
    for (idx, seg) in layout.pipes.iter().enumerate() {
        let cells = expand_path(base.zone, "管道", idx, &seg.pts)?;
        pipe_cells += cells.len();
        for &[cx, cy] in &cells {
            if cx >= bw || cy >= bh {
                errors.push(format!("第 {idx} 条管道格 ({cx},{cy}) 超出基地边界"));
                continue;
            }
            if let Some((prev_kind, prev_pos)) = pipe_grid.get(&(cx, cy)) {
                errors.push(format!(
                    "第 {idx} 条管道格 ({cx},{cy}) 与 {}({},{}) 重叠",
                    CATALOG.building(*prev_kind).name,
                    prev_pos[0],
                    prev_pos[1]
                ));
            } else {
                pipe_grid.insert((cx, cy), (BuildingId::Pipe, [cx, cy]));
            }
        }
        let [sx, sy] = cells[0];
        let (dx, dy) = seg.dir_in.delta();
        let up = (sx as i32 + dx, sy as i32 + dy, seg.dir_in.opposite());
        if !pipe_ports.get(&up).is_some_and(|p| p.1) {
            warnings.push(format!(
                "第 {idx} 条管道起点 ({sx},{sy}) 的 {:?} 侧未对接有效出液/出气口",
                seg.dir_in
            ));
        }
        let [ex, ey] = *cells.last().unwrap();
        let (dx, dy) = seg.dir_out.delta();
        let dn = (ex as i32 + dx, ey as i32 + dy, seg.dir_out.opposite());
        if !pipe_ports.get(&dn).is_some_and(|p| p.0) {
            warnings.push(format!(
                "第 {idx} 条管道终点 ({ex},{ey}) 的 {:?} 侧未对接有效进液/进气口",
                seg.dir_out
            ));
        }
    }

    // 校验高架管道与地面高建筑（非允许跨越建筑）的冲突
    for (&cell, &(pkind, _)) in &pipe_grid {
        if let Some(&(gkind, gpos)) = ground_grid.get(&cell)
            && !allows_pipe_overhead(gkind)
        {
            errors.push(format!(
                "高架管道层 ({},{}) 的 {} 与地面建筑 {}({},{}) 冲突",
                cell.0,
                cell.1,
                CATALOG.building(pkind).name,
                CATALOG.building(gkind).name,
                gpos[0],
                gpos[1]
            ));
        }
    }

    // 校验内部暗管配对
    for &[from_pos, to_pos] in &layout.conduits {
        match conduits_by_pos.get(&from_pos) {
            Some(BuildingId::ConduitInlet | BuildingId::ConduitInletManifold) => {}
            _ => errors.push(format!(
                "暗管配对起点 ({},{}) 不是有效的暗管入口",
                from_pos[0], from_pos[1]
            )),
        }
        match conduits_by_pos.get(&to_pos) {
            Some(BuildingId::ConduitOutlet | BuildingId::ConduitOutletManifold) => {}
            _ => errors.push(format!(
                "暗管配对终点 ({},{}) 不是有效的暗管出口",
                to_pos[0], to_pos[1]
            )),
        }
    }

    // 校验基地存取线组件上限与管道数量提示
    if let WarehouseBusSpec::BuildableComponents {
        max_sources,
        max_segments,
    } = base.warehouse_bus
    {
        let sources = *building_counts
            .get(&BuildingId::WarehouseBusSource)
            .unwrap_or(&0);
        let segments = *building_counts
            .get(&BuildingId::WarehouseBusSegment)
            .unwrap_or(&0);
        if let Some(limit) = max_sources
            && sources > u32::from(limit)
        {
            errors.push(format!("存取线源桩数量 {sources} 超出基地上限 {limit}"));
        }
        if let Some(limit) = max_segments
            && segments > u32::from(limit)
        {
            errors.push(format!("存取线基段数量 {segments} 超出基地上限 {limit}"));
        }
    }

    Ok(ValidationReport {
        region: base.region.to_string(),
        zone: base.zone.to_string(),
        zone_name: base.zone_name.to_string(),
        base_name: base.name.to_string(),
        width: bw,
        height: bh,
        ground_occupied_cells: ground_grid.len(),
        total_cells: (bw as usize) * (bh as usize),
        belt_cells,
        pipe_cells,
        building_counts,
        power_demand,
        errors,
        warnings,
    })
}
