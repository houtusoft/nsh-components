//! 移动端冷启动外观同步（纯 Rust 封装，不要求宿主修改原生入口代码）：
//! - iOS：在 `UIApplication::main` 之前同步预应用 `UIWindow` 外观与底色，并按配置覆写/清理沙盒
//!   `Library/SplashBoard/Snapshots` 静态启动快照，消除“系统浅色 + 应用内强制深色”冷启动闪白；
//! - Android 12+（API 31+）：通过 JNI 调用官方 `UiModeManager.setApplicationNightMode`，
//!   由系统持久化单应用深浅模式，下一次冷启动窗口直接生效；
//! - 桌面端 / Web：安全空操作。

use nsh_core::{
    color::rgb,
    element::{AdaptiveColor, set_color_scheme},
    platform::Appearance,
};

/// 移动端启动过渡外观配置。
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaunchAppearanceOptions {
    /// 启动屏与首帧窗口在浅/深模式下的目标底色（默认 `#F2F2F7` / `#000000`）。
    pub background: AdaptiveColor,
    /// 是否在 iOS 上同步覆写沙盒 `Library/SplashBoard/Snapshots` 静态启动快照（默认 `true`）。
    /// 设为 `false` 时仅在首帧前预应用 `UIWindow` 外观与底色，不改动系统快照目录。
    pub sync_ios_launch_snapshots: bool,
}

impl Default for LaunchAppearanceOptions {
    fn default() -> Self {
        Self {
            background: AdaptiveColor::new(rgb(0xf2f2f7), rgb(0x000000)),
            sync_ios_launch_snapshots: true,
        }
    }
}

impl LaunchAppearanceOptions {
    /// 使用自定义浅/深底色创建启动外观配置。
    pub fn new(background: AdaptiveColor) -> Self {
        Self {
            background,
            ..Self::default()
        }
    }

    /// 设置是否在 iOS 上同步覆写沙盒 `Library/SplashBoard/Snapshots` 静态启动快照。
    pub fn sync_ios_launch_snapshots(mut self, enabled: bool) -> Self {
        self.sync_ios_launch_snapshots = enabled;
        self
    }
}

#[cfg(target_os = "ios")]
unsafe extern "C" {
    fn nsh_launch_install(light_rgba: u32, dark_rgba: u32, sync_snapshots: bool);
    fn nsh_launch_sync(mode: u8);
}

#[cfg(any(target_os = "ios", test))]
fn encode_appearance(appearance: Appearance) -> u8 {
    match appearance {
        Appearance::System => 0,
        Appearance::Light => 1,
        Appearance::Dark => 2,
    }
}

/// 在宿主 `#[native_module]` 初始化阶段调用一次（运行于 iOS `UIApplication::main` 之前）：
/// - iOS：读取上次通过 [`sync_launch_appearance`] / [`set_appearance`] 保存的外观偏好，
///   在首帧 `UIWindow` 显示时同步预应用外观、底色与状态栏，并监听前后台以同步启动快照；
/// - Android / 桌面 / Web：安全空操作，可无条件调用。
pub fn install_launch_appearance(options: LaunchAppearanceOptions) {
    #[cfg(target_os = "ios")]
    {
        let light_rgba = nsh_core::Color::from(options.background.light).0;
        let dark_rgba = nsh_core::Color::from(options.background.dark).0;
        // SAFETY: 静态编译自 `src/theme/launch.m` 的纯值参数 C 入口，仅在主线程注册通知观察者。
        unsafe {
            nsh_launch_install(light_rgba, dark_rgba, options.sync_ios_launch_snapshots);
        }
    }
    #[cfg(not(target_os = "ios"))]
    {
        let _ = options;
    }
}

/// 切换应用明暗模式，并同步持久化移动端冷启动外观偏好（`set_color_scheme` + [`sync_launch_appearance`]）。
pub fn set_appearance(appearance: Appearance) {
    set_color_scheme(appearance);
    sync_launch_appearance(appearance);
}

/// 仅同步移动端冷启动外观偏好（适合宿主自行调用 `set_color_scheme` 的场景）：
/// - iOS：写入 `NSUserDefaults` 并按配置覆写/清理沙盒 `SplashBoard/Snapshots`；
/// - Android 12+（API 31+）：调用 `UiModeManager.setApplicationNightMode` 持久化单应用夜间模式；
/// - 其他平台：安全空操作。
pub fn sync_launch_appearance(appearance: Appearance) {
    #[cfg(target_os = "ios")]
    {
        // SAFETY: 静态编译自 `src/theme/launch.m`，内部线程安全并在主队列同步快照。
        unsafe {
            nsh_launch_sync(encode_appearance(appearance));
        }
    }
    #[cfg(target_os = "android")]
    {
        sync_android(appearance);
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = appearance;
    }
}

#[cfg(target_os = "android")]
fn sync_android(appearance: Appearance) {
    use nsh::jni::objects::{JObject, JValue};

    let _ = nsh::with_env(|env| {
        let sdk = env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?;
        if sdk < 31 {
            return Ok(());
        }
        let ctx_ptr = ndk_context::android_context().context();
        if ctx_ptr.is_null() {
            return Ok(());
        }
        // SAFETY: `nsh-platform-android` 在首个 `NshView` 创建前已向 `ndk_context` 写入全局 `Context` 引用。
        let ctx = unsafe { JObject::from_raw(ctx_ptr.cast()) };
        let service_name = env.new_string("uimode")?;
        let manager = env
            .call_method(
                &ctx,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service_name)],
            )?
            .l()?;
        if manager.is_null() {
            return Ok(());
        }
        let mode: i32 = match appearance {
            Appearance::System => 0, // UiModeManager.MODE_NIGHT_AUTO
            Appearance::Light => 1,  // UiModeManager.MODE_NIGHT_NO
            Appearance::Dark => 2,   // UiModeManager.MODE_NIGHT_YES
        };
        env.call_method(
            &manager,
            "setApplicationNightMode",
            "(I)V",
            &[JValue::Int(mode)],
        )?;
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_options_and_builder() {
        let opts = LaunchAppearanceOptions::default();
        assert!(opts.sync_ios_launch_snapshots);
        assert_eq!(nsh_core::Color::from(opts.background.light).0, 0xf2f2_f7ff);
        assert_eq!(nsh_core::Color::from(opts.background.dark).0, 0x0000_00ff);

        let custom = LaunchAppearanceOptions::new(AdaptiveColor::new(rgb(0xffffff), rgb(0x111111)))
            .sync_ios_launch_snapshots(false);
        assert!(!custom.sync_ios_launch_snapshots);
        assert_eq!(
            nsh_core::Color::from(custom.background.light).0,
            0xffff_ffff
        );
        assert_eq!(nsh_core::Color::from(custom.background.dark).0, 0x1111_11ff);

        assert_eq!(encode_appearance(Appearance::System), 0);
        assert_eq!(encode_appearance(Appearance::Light), 1);
        assert_eq!(encode_appearance(Appearance::Dark), 2);
    }
}
