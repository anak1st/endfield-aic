//! 通用迟滞状态去抖器（`StableState<T>`）。
//!
//! 覆盖设备状态、环境满足标记、阵列阶数、通道停滞原因与电网告警等所有瞬态抖动场景：
//! 恢复或人工操作立即切换，降级或异常须连续维持若干拍后才切换展示值。

/// 默认去抖保持拍数（2Hz 下 4 拍 = 2.0 秒，恰好覆盖满速传送带单件间隔）。
pub const DEFAULT_HOLD_TICKS: u8 = 4;

/// 通用迟滞状态去抖器。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StableState<T> {
    /// 当前对外展示的稳定值。
    displayed: T,
    /// 待确认的候选新值及其已连续维持的拍数。
    pending: Option<(T, u8)>,
    /// 候选值提交前必须连续维持的拍数。
    hold_ticks: u8,
}

impl<T: PartialEq> StableState<T> {
    /// 以给定初始值与保持拍数创建去抖器。
    pub fn new(initial: T, hold_ticks: u8) -> Self {
        Self {
            displayed: initial,
            pending: None,
            hold_ticks: hold_ticks.max(1),
        }
    }

    /// 返回当前对外展示的稳定值引用。
    pub fn value(&self) -> &T {
        &self.displayed
    }

    /// 按最新原始值推进一次观测；`immediate = true` 时零延迟提交。
    pub fn update(&mut self, raw: T, immediate: bool) {
        if raw == self.displayed {
            self.pending = None;
            return;
        }
        if immediate || self.hold_ticks <= 1 {
            self.displayed = raw;
            self.pending = None;
            return;
        }
        match &mut self.pending {
            Some((candidate, count)) if *candidate == raw => {
                *count = count.saturating_add(1);
                if *count >= self.hold_ticks {
                    self.displayed = raw;
                    self.pending = None;
                }
            }
            _ => {
                self.pending = Some((raw, 1));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 校验瞬时降级会被去抖，只有持续变化才提交。
    #[test]
    fn debounces_transient_downgrade_and_commits_sustained_change() {
        let mut state = StableState::new(true, 3);
        // 连续 2 拍降级不应触发切换，恢复后计数清零
        state.update(false, false);
        state.update(false, false);
        assert!(*state.value(), "未满保持拍数不应切换");
        state.update(true, true);
        assert!(*state.value());

        // 连续 3 拍持续降级后稳定提交
        state.update(false, false);
        state.update(false, false);
        assert!(*state.value(), "第 2 拍仍应维持旧值");
        state.update(false, false);
        assert!(!*state.value(), "满 3 拍应提交新值");

        // 恢复态立即生效
        state.update(true, true);
        assert!(*state.value(), "立即态应零延迟生效");
    }

    /// 校验切换候选值会重新开始持续计数。
    #[test]
    fn switching_candidate_restarts_hold_counter() {
        let mut state = StableState::new("running", 3);
        state.update("idle", false);
        state.update("idle", false);
        state.update("blocked", false);
        assert_eq!(*state.value(), "running", "候选值变化后应重新累计保持拍数");
        state.update("blocked", false);
        assert_eq!(*state.value(), "running");
        state.update("blocked", false);
        assert_eq!(*state.value(), "blocked");
    }
}
