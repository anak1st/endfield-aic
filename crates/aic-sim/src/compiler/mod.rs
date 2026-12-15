//! 多基地网格拓扑编译器模块（冷路径一次性执行）。
//!
//! 职责拆分：
//! - `schema`：编译后的扁平拓扑数据结构（节点、设备、暗管、投影区与调度动作）；
//! - `devices`：常规建筑与状态设备的端口展开、行为原型编译及配方白名单构建；
//! - `wiring`：地区/基地编译编排、物流元件与路径段实例化、桥接双通道推导、面贴合连线与空间绑定；
//! - `schedule`：逆拓扑推拉分层调度表（Kahn 下游优先分层与纯物流闭环回边补偿）。

pub(crate) mod devices;
pub mod schedule;
pub mod schema;
pub mod wiring;

pub use schema::{
    ChannelKind, CompiledBaseInfo, CompiledConduitLink, CompiledDevice, CompiledFormationZone,
    CompiledNode, CompiledPort, CompiledRegion, DeviceBehavior, Endpoint, LogisticsNodeKind,
    TransferAction, emission_matches_requirement,
};
pub use wiring::region_compile;
