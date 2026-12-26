//! 在 NSH 事件回调中请求移动端触感。所有入口共用旧款 iPhone 的降级逻辑。
//! 桌面端不发送反馈。已开启内置反馈的控件无需再调用同类方法。
use super::SliderHaptics;
pub use nsh_core::{Haptic, HapticImpact, HapticNotification};
use std::{cell::Cell, rc::Rc};

/// 确认一次按钮点击，与 `ui::button_with_haptics(true)` 一致。
pub fn button() {
    selection();
}

/// 开关、选项或刻度发生变化时的单次轻反馈。
pub fn selection() {
    play(Haptic::Selection);
}

/// 指定碰撞反馈的力度。
pub fn impact(style: HapticImpact) {
    play(Haptic::Impact(style));
}

/// 操作成功。
pub fn success() {
    play(Haptic::Notification(HapticNotification::Success));
}

/// 操作需要留意。
pub fn warning() {
    play(Haptic::Notification(HapticNotification::Warning));
}

/// 操作失败。
pub fn error() {
    play(Haptic::Notification(HapticNotification::Error));
}

/// 为一个自定义滑块创建独立的触感记录。默认档距为 1。
///
/// ```
/// use nsh_components::{haptics, ui};
/// fn volume_slider() -> ui::SliderElement {
///     let ticks = haptics::slider();
///     let end = ticks.clone();
///     ui::slider_with_haptics(ui::SliderHaptics::Off)
///         .on_change(move |v: &ui::SliderValue| ticks.tick(*v))
///         .on_change_end(move |_: &ui::SliderValue| end.reset())
/// }
/// ```
pub fn slider() -> SliderFeedback {
    SliderFeedback::new(SliderHaptics::Auto)
}

/// 滑块的分档与限流状态。每个控件创建一次，克隆后共享同一次拖动记录。
#[derive(Clone)]
pub struct SliderFeedback {
    feedback: SliderHaptics,
    gesture: Rc<Cell<SliderGesture>>,
}

impl SliderFeedback {
    /// 使用 `SliderHaptics::Interval(5.)` 等配置指定档距。
    pub fn new(feedback: SliderHaptics) -> Self {
        Self {
            feedback,
            gesture: Rc::default(),
        }
    }

    /// 仅在用户改变数值时调用。首次变化立即反馈，之后跨档且间隔至少 50 毫秒才反馈。
    /// 支持单值、双端区间和 `SliderValue`。被限流的反馈不会延迟补发。
    pub fn tick(&self, value: impl Into<nsh_ui::SliderValue>) {
        if cfg!(any(target_os = "ios", target_os = "android"))
            && self.should_tick(value.into(), std::time::Instant::now())
        {
            selection();
        }
    }

    fn should_tick(&self, value: nsh_ui::SliderValue, now: std::time::Instant) -> bool {
        let mut state = self.gesture.get();
        let tick = state.tick(self.feedback, value, now);
        self.gesture.set(state);
        tick
    }

    /// 拖动结束或取消时调用，让下一次操作从首次变化开始反馈。
    pub fn reset(&self) {
        self.gesture.set(SliderGesture::default());
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct SliderGesture {
    previous: Option<nsh_ui::SliderValue>,
    last_tick: Option<std::time::Instant>,
}

impl SliderGesture {
    fn tick(
        &mut self,
        feedback: SliderHaptics,
        value: nsh_ui::SliderValue,
        now: std::time::Instant,
    ) -> bool {
        let crossed = self.previous.replace(value).is_none_or(|old| {
            feedback.crossed(old.start(), value.start(), 0.)
                || feedback.crossed(old.end(), value.end(), 0.)
        });
        feedback != SliderHaptics::Off && crossed && self.allow_tick(now)
    }

    pub(super) fn allow_tick(&mut self, now: std::time::Instant) -> bool {
        if self.last_tick.is_some_and(|last| {
            now.saturating_duration_since(last) < std::time::Duration::from_millis(50)
        }) {
            return false;
        }
        self.last_tick = Some(now);
        true
    }
}

#[cfg(any(target_os = "ios", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IosFeedback {
    System,
    Legacy,
    IPhone6sPlus,
}

#[cfg(any(target_os = "ios", test))]
fn ios_feedback(ios15: bool, machine: &[u8]) -> IosFeedback {
    match (ios15, machine) {
        (true, b"iPhone8,2") => IosFeedback::IPhone6sPlus,
        (true, b"iPhone8,1" | b"iPhone8,4") => IosFeedback::Legacy,
        _ => IosFeedback::System,
    }
}

#[cfg(target_os = "ios")]
fn device_feedback() -> IosFeedback {
    use std::{ffi::CStr, mem::MaybeUninit, sync::OnceLock};

    static DEVICE: OnceLock<IosFeedback> = OnceLock::new();
    *DEVICE.get_or_init(|| {
        let ios15 = objc2::available!(ios = 15.0) && !objc2::available!(ios = 16.0);
        if !ios15 || cfg!(target_abi = "sim") {
            return IosFeedback::System;
        }
        let mut info = MaybeUninit::<libc::utsname>::uninit();
        // uname 成功后各字段为以 NUL 结尾的字符串；失败或未知型号保留系统行为。
        if unsafe { libc::uname(info.as_mut_ptr()) } != 0 {
            return IosFeedback::System;
        }
        let info = unsafe { info.assume_init() };
        let machine = unsafe { CStr::from_ptr(info.machine.as_ptr()) };
        ios_feedback(ios15, machine.to_bytes())
    })
}

#[cfg(target_os = "ios")]
pub(super) fn legacy_ios() -> bool {
    device_feedback() != IosFeedback::System
}

#[cfg(any(target_os = "ios", test))]
fn toast_feedback(device: IosFeedback, kind: HapticNotification) -> Haptic {
    if device == IosFeedback::IPhone6sPlus {
        Haptic::Impact(HapticImpact::Light)
    } else {
        Haptic::Notification(kind)
    }
}

pub(super) fn toast(kind: HapticNotification) {
    #[cfg(target_os = "ios")]
    play(toast_feedback(device_feedback(), kind));
    #[cfg(not(target_os = "ios"))]
    play(Haptic::Notification(kind));
}

#[cfg(any(target_os = "ios", test))]
fn sound_id(feedback: Haptic) -> Option<u32> {
    use nsh_core::HapticImpact::*;
    // Peek / Pop 的数字 ID 没有公开的兼容性保证，避免回退到长震动。
    match feedback {
        Haptic::Selection | Haptic::Impact(Light | Soft) => Some(1519),
        Haptic::Notification(_) | Haptic::Impact(Medium | Heavy | Rigid) => Some(1520),
        _ => None,
    }
}

/// 发送指定的 NSH 触感，自动应用 iOS 15 旧机型降级策略。
pub fn play(feedback: Haptic) {
    if !cfg!(any(target_os = "ios", target_os = "android")) {
        return;
    }
    #[cfg(target_os = "ios")]
    if legacy_ios()
        && let Some(id) = sound_id(feedback)
    {
        #[link(name = "AudioToolbox", kind = "framework")]
        unsafe extern "C" {
            fn AudioServicesPlaySystemSound(id: u32);
        }
        drop(nsh_core::element::run_on_main_thread(move || unsafe {
            AudioServicesPlaySystemSound(id);
        }));
        return;
    }
    nsh_core::element::haptic(feedback);
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::{HapticImpact::*, HapticNotification::*};

    #[test]
    fn only_known_legacy_phones_on_ios_15_use_audio_services() {
        for model in ["iPhone8,1", "iPhone8,2", "iPhone8,4"] {
            assert_ne!(ios_feedback(true, model.as_bytes()), IosFeedback::System);
            assert_eq!(ios_feedback(false, model.as_bytes()), IosFeedback::System);
        }
        for model in [
            "iPhone9,1",
            "iPhone9,2",
            "iPhone9,3",
            "iPhone9,4",
            "iPhone14,5",
            "iPad6,3",
            "arm64",
            "x86_64",
            "",
        ] {
            assert_eq!(ios_feedback(true, model.as_bytes()), IosFeedback::System);
        }
    }

    #[test]
    fn only_ios15_6s_plus_uses_light_toast_feedback() {
        for kind in [Success, Warning, Error] {
            let plus = ios_feedback(true, b"iPhone8,2");
            assert_eq!(sound_id(toast_feedback(plus, kind)), Some(1519));
            for device in [
                ios_feedback(true, b"iPhone8,1"),
                ios_feedback(true, b"iPhone8,4"),
                ios_feedback(false, b"iPhone8,2"),
                ios_feedback(true, b"iPhone9,2"),
            ] {
                assert_eq!(toast_feedback(device, kind), Haptic::Notification(kind));
            }
        }
    }

    #[test]
    fn legacy_feedback_matches_peek_and_pop() {
        assert_eq!(sound_id(Haptic::Selection), Some(1519));
        for style in [Light, Soft] {
            assert_eq!(sound_id(Haptic::Impact(style)), Some(1519));
        }
        for style in [Medium, Heavy, Rigid] {
            assert_eq!(sound_id(Haptic::Impact(style)), Some(1520));
        }
        for kind in [Success, Warning, Error] {
            assert_eq!(sound_id(Haptic::Notification(kind)), Some(1520));
        }
    }

    #[test]
    fn shared_slider_limits_both_thumbs_without_delayed_ticks() {
        use SliderHaptics::{Interval, Off};
        use nsh_ui::SliderValue::Range;
        let start = std::time::Instant::now();
        let at = |ms| start + std::time::Duration::from_millis(ms);
        let mut drag = SliderGesture::default();
        let interval = Interval(5.);
        assert!(drag.tick(interval, Range(1., 20.), start));
        assert!(!drag.tick(interval, Range(5., 20.), at(12)));
        assert!(!drag.tick(interval, Range(6., 20.), at(55)));
        assert!(drag.tick(interval, Range(6., 40.), at(65)));
        assert!(drag.tick(interval, Range(11., 40.), at(115)));
        assert!(!SliderGesture::default().tick(Off, Range(10., 20.), start));
    }

    #[test]
    fn slider_instances_are_independent_and_clones_share_reset() {
        let now = std::time::Instant::now();
        let a = slider();
        let end = a.clone();
        let b = slider();
        assert!(a.should_tick(1.0.into(), now));
        assert!(!end.should_tick(3.0.into(), now));
        assert!(b.should_tick(3.0.into(), now));
        end.reset();
        assert!(a.should_tick(3.0.into(), now));
        assert!(!b.should_tick(4.0.into(), now));
        assert!(!SliderFeedback::new(SliderHaptics::Off).should_tick(3.0.into(), now));
    }
}
