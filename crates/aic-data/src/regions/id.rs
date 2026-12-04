//! 地区强类型标识定义（按解锁先后：先四号谷地，后武陵）。

use crate::common::define_id_enum;

define_id_enum! {
    /// 地区强类型标识。
    pub enum RegionId {
        ValleyIv => "valley_iv",
        Wuling => "wuling",
    }
}
