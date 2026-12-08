//! `aic-blueprint` —— 终末地工业蓝图插件库。
//!
//! 蓝图是独立于基地实景与仿真核心的可复用模板能力：
//! - `schema`：相对坐标声明式蓝图结构（`Blueprint`）、包围盒计算、归一化、整体旋转与 BOM 汇总；
//! - `ops`：蓝图与基地实景（`BaseFactory`）之间的桥接操作（`stamp` 旋转落位、`capture` 框选提取）；
//! - `io`：单文件与整区蓝图目录的发现、加载与按基地顺序整理；
//! - `error`：蓝图加载、解析与几何变换强类型中文错误。

pub mod error;
pub mod io;
pub mod ops;
pub mod schema;

pub use error::BlueprintError;
pub use io::{LoadedRegionBlueprints, load_region_blueprints};
pub use schema::{Blueprint, BlueprintBounds};
