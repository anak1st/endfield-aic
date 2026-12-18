//! 实时会话的传输协议与视角投影定义。

pub(crate) mod channel_memory;
pub mod projection;
pub mod protocol;
pub mod recent_activation;

pub use protocol::{
    CellItemFrame, ChannelProgressFrame, ClientMessage, DeviceEnvironmentFrame, DeviceRunStatus,
    DeviceRuntimeDetail, DeviceStatusFrame, FormationFrame, FormationStateFrame, ServerMessage,
    SessionRegionSnapshot, SessionSnapshot, SimFrame, SlotItemFrame, ViewSubscription,
};
