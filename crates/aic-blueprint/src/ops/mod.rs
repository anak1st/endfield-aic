//! 蓝图与基地实体工厂（`BaseFactory`）之间的落位与提取操作。
//!
//! - `stamp`：粘贴落位、整张基地装配与启动要求应用；
//! - `capture`：从基地实景反向提取蓝图（`capture` / `from_factory`）。

mod capture;
mod stamp;

pub use stamp::StampMode;
