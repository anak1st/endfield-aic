//! 地区工业存档（`RegionSave`）领域模块与统一仿真驱动流水线。
//!
//! 职责拆分：
//! - `schema`：`RegionSave`、`WorldSnapshot`、`SaveSummary` 及 JSON 序列化读写；
//! - `capture`：将实时 `SimWorld` 状态拍摄为总仓与 `WorldSnapshot`；
//! - `restore` / `restore_device`：面向手工编辑存档的鲁棒恢复与清洗；
//! - `runner`：在 `RegionSave` 与 `SimWorld` 上提供统一的校验、编译、恢复与仿真流水线入口。

pub mod capture;
pub mod restore;
mod restore_device;
mod runner;
pub mod schema;

pub use schema::{
    ActiveChannelSnapshot, CellSnapshot, DeviceSnapshot, NodeSnapshot, QuotaSnapshot, RegionSave,
    SAVE_FORMAT_VERSION, SaveBaseSummary, SaveSummary, SlotSnapshot, WorldSnapshot,
    atomic_write_string,
};
