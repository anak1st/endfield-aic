//! 仿真引擎核心机制的合成蓝图场景测试入口。
//!
//! 公共依赖与最小夹具在入口及 `common.rs` 中维护，具体场景按领域拆分：
//! - `validation`：静态校验规则与容量边界；
//! - `logistics`：物流通道、存取线与准入口运行；
//! - `devices`：生产与供能设备机制；
//! - `paths`：路径原型与连续段规范化；
//! - `persistence`：存档恢复、实时步进与落盘。

mod common;
#[path = "mechanics/devices.rs"]
mod devices;
#[path = "mechanics/logistics.rs"]
mod logistics;
#[path = "mechanics/paths.rs"]
mod paths;
#[path = "mechanics/persistence.rs"]
mod persistence;
#[path = "mechanics/validation.rs"]
mod validation;

use std::collections::BTreeMap;

use aic_data::{BuildingId, CATALOG, Direction, ItemId, RegionId};
use aic_sim::{
    BaseFactory, IssueCode, IssueSeverity, PathSegment, PowerMode, SimOptions, simulate_region,
    validate_factory,
};
use common::{assert_clean, assert_issue, assert_no_issue_code, path, place};
