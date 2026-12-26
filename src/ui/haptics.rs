//! 组件内部触感。仅在 iOS 15 的旧机型上沿用 rn-ui-kit 的短反馈。
use nsh_core::Haptic;

#[cfg(any(target_os = "ios", test))]
fn needs_fallback(ios15: bool, machine: &[u8]) -> bool {
    // iPhone 6s、6s Plus 和初代 SE。iPhone 7 系列仍使用 UIKit。
    ios15 && matches!(machine, b"iPhone8,1" | b"iPhone8,2" | b"iPhone8,4")
}

#[cfg(target_os = "ios")]
pub(super) fn legacy_ios() -> bool {
    use std::{ffi::CStr, mem::MaybeUninit, sync::OnceLock};

    static LEGACY: OnceLock<bool> = OnceLock::new();
    *LEGACY.get_or_init(|| {
        let ios15 = objc2::available!(ios = 15.0) && !objc2::available!(ios = 16.0);
        if !ios15 || cfg!(target_abi = "sim") {
            return false;
        }
        let mut info = MaybeUninit::<libc::utsname>::uninit();
        // uname 成功后各字段为以 NUL 结尾的字符串；失败或未知型号保留系统行为。
        if unsafe { libc::uname(info.as_mut_ptr()) } != 0 {
            return false;
        }
        let info = unsafe { info.assume_init() };
        let machine = unsafe { CStr::from_ptr(info.machine.as_ptr()) };
        needs_fallback(ios15, machine.to_bytes())
    })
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

pub(super) fn play(feedback: Haptic) {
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
            assert!(needs_fallback(true, model.as_bytes()));
            assert!(!needs_fallback(false, model.as_bytes()));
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
            assert!(!needs_fallback(true, model.as_bytes()));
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
}
