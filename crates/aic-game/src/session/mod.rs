//! 单人实时全游戏会话模块（多地区 2Hz 同步推演、单连接接管、视角投影与后台自动存档）。
//!
//! 职责拆分：
//! - `protocol`：整游静态骨架、当前视角订阅、2Hz 动态帧与双向消息结构定义；
//! - `projection`：从指定地区 `SimWorld` 投影当前基地动态帧、设备运行状态灯与单机内部详情；
//! - `manager`：持有各地区独立运行态、统一会话时钟、单连接接管、10 分钟定时自动存档与内部事件信号。

pub mod manager;
pub mod projection;
pub mod protocol;

pub use manager::{
    CapturedSessionState, GameSessionManager, MAX_MANUAL_STEP_TICKS, SaveCommitInfo, is_valid_speed,
};
pub use protocol::{
    CellItemFrame, ChannelProgressFrame, ClientMessage, DeviceRunStatus, DeviceRuntimeDetail,
    DeviceStatusFrame, ServerMessage, SessionRegionSnapshot, SessionSignal, SessionSnapshot,
    SimFrame, SlotItemFrame, ViewSubscription,
};
