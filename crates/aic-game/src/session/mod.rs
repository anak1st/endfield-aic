//! 实时会话的传输协议、统一观测层与视角投影定义。

pub mod projection;
pub mod protocol;
pub(crate) mod telemetry;

pub use protocol::{
    BaseLayoutUpdate, CellItemFrame, ChannelHaltReason, ChannelProgressFrame, ClientMessage,
    DepartedItemFrame, DeviceEnvironmentFrame, DeviceRunStatus, DeviceRuntimeDetail,
    DeviceRuntimeState, DeviceStatusFrame, FormationFrame, FormationStateFrame,
    LogisticsChannelRuntimeDetail, ServerMessage, SessionLayout, SessionRegionLayout, SimFrame,
    SlotItemFrame, ViewSubscription,
};
