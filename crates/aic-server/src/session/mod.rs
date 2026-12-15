//! 实时游戏会话模块（双地区同步 2Hz 推进调度、连接级视角投影与自动存档）。
//!
//! 职责拆分：
//! - `protocol`：全游戏会话静态骨架、连接级视角订阅、2Hz 动态帧与 WebSocket 双向消息定义；
//! - `projection`：从指定地区 `SimWorld` 投影当前基地动态帧、设备运行状态灯与单机内部详情；
//! - `manager`：持有全部独立地区运行态、统一世界时钟、10 分钟定时自动存档与轻量广播信号。

pub mod manager;
pub mod projection;
pub mod protocol;

pub use manager::{CapturedSessionState, GameSessionManager};
pub use protocol::{
    CellItemFrame, ChannelProgressFrame, ClientMessage, DeviceRunStatus, DeviceRuntimeDetail,
    DeviceStatusFrame, ServerMessage, SessionRegionSnapshot, SessionSignal, SessionSnapshot,
    SimFrame, SlotItemFrame, ViewSubscription,
};
